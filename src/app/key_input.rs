use std::str::FromStr;

use crate::hotkey::{Captured, modifier_labels};
use global_hotkey::hotkey::{HotKey, Modifiers};

pub fn is_cancel_key(physical: iced::keyboard::key::Physical) -> bool {
    matches!(
        physical,
        iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Escape)
    )
}

pub fn from_iced(
    physical: iced::keyboard::key::Physical,
    modifiers: iced::keyboard::Modifiers,
) -> Option<Captured> {
    let iced_code = match physical {
        iced::keyboard::key::Physical::Code(c) => c,
        iced::keyboard::key::Physical::Unidentified(_) => return None,
    };
    if is_reserved_code(iced_code) {
        return None;
    }
    // The iced `Code` Debug name (e.g. "KeyA", "Numpad0") is fed to
    // global-hotkey's parser. This is an implicit cross-crate contract; if a
    // future version of either crate diverges, parsing fails silently. The
    // test module below pins representative mappings so drift is caught at
    // build time, and we log here so a runtime miss is at least diagnosable.
    let name = format!("{iced_code:?}");
    let parsed = match HotKey::from_str(&name) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("hotkey: unsupported key code {name:?} ({e})");
            return None;
        }
    };
    Some((iced_modifiers(modifiers), parsed.key))
}

fn iced_modifiers(modifiers: iced::keyboard::Modifiers) -> Modifiers {
    let mut mods = Modifiers::empty();
    if modifiers.control() {
        mods |= Modifiers::CONTROL;
    }
    if modifiers.alt() {
        mods |= Modifiers::ALT;
    }
    if modifiers.shift() {
        mods |= Modifiers::SHIFT;
    }
    if modifiers.logo() {
        mods |= Modifiers::META;
    }
    mods
}

fn is_reserved_code(code: iced::keyboard::key::Code) -> bool {
    use iced::keyboard::key::Code as C;
    matches!(
        code,
        C::Escape
            | C::ShiftLeft
            | C::ShiftRight
            | C::ControlLeft
            | C::ControlRight
            | C::AltLeft
            | C::AltRight
            | C::SuperLeft
            | C::SuperRight
            | C::Fn
            | C::FnLock
            | C::Hyper
            | C::Meta
    )
}

pub fn describe_modifiers(modifiers: iced::keyboard::Modifiers) -> String {
    modifier_labels(iced_modifiers(modifiers)).join("+")
}

#[cfg(test)]
mod tests {
    use super::*;
    use global_hotkey::hotkey::Code;
    use iced::keyboard::key::{Code as IcedCode, Physical};

    fn captured(code: IcedCode) -> Option<Captured> {
        from_iced(Physical::Code(code), iced::keyboard::Modifiers::empty())
    }

    /// Pins the implicit contract between iced's `Code` Debug names and
    /// global-hotkey's `HotKey::from_str` parser. If either crate renames a
    /// variant, this fails at build time instead of silently dropping the bind.
    #[test]
    fn representative_keys_map_through_debug_names() {
        let cases = [
            (IcedCode::KeyA, Code::KeyA),
            (IcedCode::KeyL, Code::KeyL),
            (IcedCode::Digit0, Code::Digit0),
            (IcedCode::F1, Code::F1),
            (IcedCode::F12, Code::F12),
            (IcedCode::Space, Code::Space),
            (IcedCode::Enter, Code::Enter),
            (IcedCode::ArrowUp, Code::ArrowUp),
            (IcedCode::Numpad0, Code::Numpad0),
            (IcedCode::NumpadAdd, Code::NumpadAdd),
            (IcedCode::Minus, Code::Minus),
            (IcedCode::BracketLeft, Code::BracketLeft),
        ];
        for (iced_code, expected) in cases {
            let got = captured(iced_code).map(|(_, c)| c);
            assert_eq!(got, Some(expected), "mapping failed for {iced_code:?}");
        }
    }

    #[test]
    fn reserved_keys_are_rejected() {
        assert!(captured(IcedCode::Escape).is_none());
        assert!(captured(IcedCode::ControlLeft).is_none());
        assert!(captured(IcedCode::AltRight).is_none());
    }

    #[test]
    fn unidentified_physical_is_rejected() {
        let p = Physical::Unidentified(iced::keyboard::key::NativeCode::Unidentified);
        assert!(from_iced(p, iced::keyboard::Modifiers::empty()).is_none());
    }
}
