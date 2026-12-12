use std::str::FromStr;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

pub type Captured = (Modifiers, Code);

pub struct HotkeyService {
    manager: GlobalHotKeyManager,
    current: Option<HotKey>,
    description: String,
}

impl HotkeyService {
    pub fn try_new(initial: Option<&str>) -> Option<Self> {
        let manager = GlobalHotKeyManager::new().ok()?;
        let mut svc = Self {
            manager,
            current: None,
            description: String::new(),
        };
        let (mods, code) = initial
            .and_then(|s| HotKey::from_str(s).ok())
            .map(|h| (h.mods, h.key))
            .unwrap_or((Modifiers::CONTROL | Modifiers::ALT, Code::KeyL));
        let _ = svc.rebind(mods, code);
        Some(svc)
    }

    pub fn uses_windows_key(&self) -> bool {
        self.current.is_some_and(|key| uses_windows_key(key.mods))
    }

    pub fn serialize(&self) -> Option<String> {
        self.current.map(|h| h.into_string())
    }

    pub fn reset_default(&mut self) -> Result<(), String> {
        self.rebind(Modifiers::CONTROL | Modifiers::ALT, Code::KeyL)
    }

    pub fn rebind(&mut self, mods: Modifiers, code: Code) -> Result<(), String> {
        let new_hotkey = HotKey::new(Some(mods), code);
        if Some(new_hotkey) == self.current {
            return Ok(());
        }
        self.manager
            .register(new_hotkey)
            .map_err(|e| format_register_error(&e, mods, code))?;
        if let Some(old) = self.current.take() {
            let _ = self.manager.unregister(old);
        }
        self.description = describe(mods, code);
        self.current = Some(new_hotkey);
        Ok(())
    }

    pub fn describe(&self) -> &str {
        &self.description
    }

    pub fn poll_toggle(&self) -> bool {
        let target = self.current.as_ref().map(|h| h.id());
        let mut fired = false;
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if Some(event.id) == target && event.state == HotKeyState::Pressed {
                fired = true;
            }
        }
        fired
    }

    pub fn drain(&self) {
        while GlobalHotKeyEvent::receiver().try_recv().is_ok() {}
    }
}

fn format_register_error(err: &global_hotkey::Error, mods: Modifiers, code: Code) -> String {
    use global_hotkey::Error as E;
    let combo = describe(mods, code);
    match err {
        E::AlreadyRegistered(_) => format!("{combo} is already bound to this app"),
        E::FailedToRegister(_) | E::OsError(_) => {
            format!("{combo} is unavailable — another app or the OS may be using it")
        }
        E::FailedToUnRegister(_) => format!("failed to release previous hotkey: {err}"),
        _ => format!("failed to bind {combo}: {err}"),
    }
}

pub fn describe_captured((mods, code): Captured) -> String {
    describe(mods, code)
}

pub fn uses_windows_key(mods: Modifiers) -> bool {
    mods.intersects(Modifiers::META | Modifiers::SUPER)
}

pub(crate) fn modifier_labels(mods: Modifiers) -> Vec<&'static str> {
    let mut parts = Vec::new();
    if mods.contains(Modifiers::CONTROL) {
        parts.push("Ctrl");
    }
    if mods.contains(Modifiers::ALT) {
        parts.push("Alt");
    }
    if mods.contains(Modifiers::SHIFT) {
        parts.push("Shift");
    }
    if uses_windows_key(mods) {
        parts.push("Win");
    }
    parts
}

fn describe(mods: Modifiers, code: Code) -> String {
    let mods_str = modifier_labels(mods).join("+");
    let key = code_label(code);
    if mods_str.is_empty() {
        key
    } else {
        format!("{mods_str}+{key}")
    }
}

fn code_label(code: Code) -> String {
    let raw = format!("{code:?}");
    if let Some(rest) = raw.strip_prefix("Key") {
        return rest.to_string();
    }
    if let Some(rest) = raw.strip_prefix("Digit") {
        return rest.to_string();
    }
    if let Some(rest) = raw.strip_prefix("Numpad") {
        return format!("Num{rest}");
    }
    raw
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_recorded_and_registered_windows_shortcuts() {
        let recorded = Modifiers::META | Modifiers::SHIFT;
        assert!(uses_windows_key(recorded));
        assert!(uses_windows_key(HotKey::new(Some(recorded), Code::KeyA).mods));
        assert!(!uses_windows_key(Modifiers::CONTROL | Modifiers::ALT));
    }
}
