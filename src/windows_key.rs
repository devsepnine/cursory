use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LWIN, VK_RWIN};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

// The clip worker can release the cursor before the UI receives its next tick.
// The callback must never wait on the worker or the UI.
static BLOCKING: AtomicBool = AtomicBool::new(false);

pub struct WindowsKeyLock(HHOOK);

impl WindowsKeyLock {
    pub fn install() -> windows::core::Result<Self> {
        // The app's event loop pumps messages on the installing thread.
        let hook =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(filter), GetModuleHandleW(None)?, 0)? };
        BLOCKING.store(true, Ordering::Release);
        Ok(Self(hook))
    }

    pub fn suspend() {
        BLOCKING.store(false, Ordering::Release);
    }
}

impl Drop for WindowsKeyLock {
    fn drop(&mut self) {
        Self::suspend();
        if let Err(error) = unsafe { UnhookWindowsHookEx(self.0) } {
            eprintln!("cannot remove Windows key hook: {error}");
        }
    }
}

fn should_block(enabled: bool, message: u32, key: u32) -> bool {
    // Always pass releases through so a key held before activation cannot stick.
    enabled
        && matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN)
        && (key == u32::from(VK_LWIN.0) || key == u32::from(VK_RWIN.0))
}

unsafe extern "system" fn filter(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // For HC_ACTION, Windows supplies a KBDLLHOOKSTRUCT valid for this call.
        let key = unsafe { (*(data.0 as *const KBDLLHOOKSTRUCT)).vkCode };
        if should_block(BLOCKING.load(Ordering::Acquire), message.0 as u32, key) {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, message, data) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{WM_KEYUP, WM_SYSKEYUP};

    #[test]
    fn filters_only_windows_key_presses_while_enabled() {
        for key in [VK_LWIN, VK_RWIN] {
            let key = u32::from(key.0);
            for message in [WM_KEYDOWN, WM_SYSKEYDOWN] {
                assert!(should_block(true, message, key));
                assert!(!should_block(false, message, key));
                assert!(!should_block(true, message, u32::from(b'L')));
            }
            assert!(!should_block(true, WM_KEYUP, key));
            assert!(!should_block(true, WM_SYSKEYUP, key));
        }
    }
}
