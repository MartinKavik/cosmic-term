use cosmic::widget::menu::key_bind::{KeyBind, Modifier};
use cosmic::{iced::keyboard::Key, iced_core::keyboard::key::Named};
use std::collections::HashMap;

use crate::{Action, Config};

#[derive(Clone, Debug)]
pub enum CustomAction {
    Text(String),
}

#[derive(Clone, Debug)]
pub struct CustomKeybind {
    pub keybind: KeyBind,
    pub action: CustomAction,
}

pub fn parse_custom_keybind(key_str: &str, action_str: &str) -> Option<CustomKeybind> {
    // Parse keybind string like "shift+enter" or "ctrl+alt+c"
    let parts: Vec<&str> = key_str.split('+').collect();
    if parts.is_empty() {
        return None;
    }

    let mut modifiers = Vec::new();
    let key_name = parts.last()?;

    // Parse modifiers
    for part in &parts[..parts.len() - 1] {
        match part.to_lowercase().as_str() {
            "shift" => modifiers.push(Modifier::Shift),
            "ctrl" | "control" => modifiers.push(Modifier::Ctrl),
            "alt" => modifiers.push(Modifier::Alt),
            "super" | "meta" | "cmd" => modifiers.push(Modifier::Super),
            _ => {
                return None; // Unknown modifier
            }
        }
    }

    // Parse key
    let key = match key_name.to_lowercase().as_str() {
        "enter" | "return" => Key::Named(Named::Enter),
        "space" => Key::Named(Named::Space),
        "tab" => Key::Named(Named::Tab),
        "backspace" => Key::Named(Named::Backspace),
        "escape" | "esc" => Key::Named(Named::Escape),
        c if c.len() == 1 => Key::Character(c.to_uppercase().into()),
        _ => {
            return None; // Unknown key
        }
    };

    // Parse action
    let action = if action_str.starts_with("text:") {
        let text = action_str.strip_prefix("text:")?.to_string();
        // Handle escape sequences
        let text = text.replace("\\n", "\n").replace("\\t", "\t").replace("\\r", "\r");
        CustomAction::Text(text)
    } else {
        return None; // Unknown action type
    };

    let result = CustomKeybind {
        keybind: KeyBind { modifiers: modifiers.clone(), key: key.clone() },
        action,
    };
    Some(result)
}

pub fn load_custom_keybinds(config: &Config) -> Vec<CustomKeybind> {
    let mut custom_keybinds = Vec::new();
    
    for (key_str, action_str) in &config.custom_keybinds {
        if let Some(custom_keybind) = parse_custom_keybind(key_str, action_str) {
            custom_keybinds.push(custom_keybind);
        }
    }
    
    custom_keybinds
}

//TODO: load from config
pub fn key_binds() -> HashMap<KeyBind, Action> {
    let mut key_binds = HashMap::new();

    macro_rules! bind {
        ([$($modifier:ident),* $(,)?], $key:expr, $action:ident) => {{
            key_binds.insert(
                KeyBind {
                    modifiers: vec![$(Modifier::$modifier),*],
                    key: $key,
                },
                Action::$action,
            );
        }};
    }

    // Standard key bindings
    bind!([Ctrl, Shift], Key::Character("A".into()), SelectAll);
    bind!([Ctrl, Shift], Key::Character("C".into()), Copy);
    bind!([], Key::Named(Named::Copy), Copy);
    bind!([Ctrl], Key::Character("c".into()), CopyOrSigint);
    bind!([Ctrl, Shift], Key::Character("F".into()), Find);
    bind!([Ctrl, Shift], Key::Character("N".into()), WindowNew);
    bind!([Ctrl, Shift], Key::Character("Q".into()), WindowClose);
    bind!([Ctrl, Shift], Key::Character("T".into()), TabNew);
    bind!([Ctrl, Shift], Key::Character("V".into()), Paste);
    bind!([], Key::Named(Named::Paste), Paste);
    bind!([Shift], Key::Named(Named::Insert), PastePrimary);
    bind!([Ctrl, Shift], Key::Character("W".into()), TabClose);
    bind!([Ctrl], Key::Character(",".into()), Settings);
    bind!([], Key::Named(Named::F11), ToggleFullscreen);

    // Ctrl+Alt+D splits horizontally, Ctrl+Alt+R splits vertically, Ctrl+Shift+X maximizes split
    //TODO: Adjust bindings as desired by UX
    bind!([Ctrl, Alt], Key::Character("d".into()), PaneSplitHorizontal);
    bind!([Ctrl, Alt], Key::Character("r".into()), PaneSplitVertical);
    bind!(
        [Ctrl, Shift],
        Key::Character("X".into()),
        PaneToggleMaximized
    );

    // Ctrl+Tab and Ctrl+Shift+Tab cycle through tabs
    // Ctrl+Tab is not a special key for terminals and is free to use
    bind!([Ctrl], Key::Named(Named::Tab), TabNext);
    bind!([Ctrl, Shift], Key::Named(Named::Tab), TabPrev);

    // Ctrl+Shift+# activates tabs by index
    bind!([Ctrl, Shift], Key::Character("1".into()), TabActivate0);
    bind!([Ctrl, Shift], Key::Character("2".into()), TabActivate1);
    bind!([Ctrl, Shift], Key::Character("3".into()), TabActivate2);
    bind!([Ctrl, Shift], Key::Character("4".into()), TabActivate3);
    bind!([Ctrl, Shift], Key::Character("5".into()), TabActivate4);
    bind!([Ctrl, Shift], Key::Character("6".into()), TabActivate5);
    bind!([Ctrl, Shift], Key::Character("7".into()), TabActivate6);
    bind!([Ctrl, Shift], Key::Character("8".into()), TabActivate7);
    bind!([Ctrl, Shift], Key::Character("9".into()), TabActivate8);

    // Ctrl+0, Ctrl+-, and Ctrl+= are not special keys for terminals and are free to use
    bind!([Ctrl], Key::Character("0".into()), ZoomReset);
    bind!([Ctrl], Key::Character("-".into()), ZoomOut);
    bind!([Ctrl], Key::Character("=".into()), ZoomIn);
    bind!([Ctrl], Key::Character("+".into()), ZoomIn);

    // Ctrl+Arrows and Ctrl+HJKL move between splits
    bind!([Ctrl, Shift], Key::Named(Named::ArrowLeft), PaneFocusLeft);
    bind!([Ctrl, Shift], Key::Character("H".into()), PaneFocusLeft);
    bind!([Ctrl, Shift], Key::Named(Named::ArrowDown), PaneFocusDown);
    bind!([Ctrl, Shift], Key::Character("J".into()), PaneFocusDown);
    bind!([Ctrl, Shift], Key::Named(Named::ArrowUp), PaneFocusUp);
    bind!([Ctrl, Shift], Key::Character("K".into()), PaneFocusUp);
    bind!([Ctrl, Shift], Key::Named(Named::ArrowRight), PaneFocusRight);
    bind!([Ctrl, Shift], Key::Character("L".into()), PaneFocusRight);

    // CTRL+Alt+L clears the scrollback.
    bind!([Ctrl, Alt], Key::Character("L".into()), ClearScrollback);

    key_binds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_shift_enter() {
        let result = parse_custom_keybind("shift+enter", "text:\\\n");
        println!("Parse result: {:?}", result);
        assert!(result.is_some());
        let keybind = result.unwrap();
        assert_eq!(keybind.keybind.modifiers.len(), 1);
        assert!(keybind.keybind.modifiers.contains(&Modifier::Shift));
        assert_eq!(keybind.keybind.key, Key::Named(Named::Enter));
        if let CustomAction::Text(text) = &keybind.action {
            assert_eq!(text, "\\\n");
        } else {
            panic!("Wrong action type");
        }
    }

    #[test]
    fn test_load_from_config() {
        let mut config = crate::Config::default();
        config.custom_keybinds.insert("shift+enter".to_string(), "text:\\\n".to_string());
        let keybinds = load_custom_keybinds(&config);
        println!("Loaded {} keybinds: {:?}", keybinds.len(), keybinds);
        assert_eq!(keybinds.len(), 1);
        let shift_enter = &keybinds[0];
        assert_eq!(shift_enter.keybind.modifiers, vec![Modifier::Shift]);
        assert_eq!(shift_enter.keybind.key, Key::Named(Named::Enter));
        if let CustomAction::Text(text) = &shift_enter.action {
            assert_eq!(text, "\\\n");
        } else {
            panic!("Wrong action type");
        }
    }

    #[test] 
    fn test_keybind_matching() {
        use cosmic::iced::keyboard::Modifiers;
        
        let mut config = crate::Config::default();
        config.custom_keybinds.insert("shift+enter".to_string(), "text:\\\n".to_string());
        let keybinds = load_custom_keybinds(&config);
        let shift_enter_keybind = &keybinds[0];
        
        // Test with Shift+Enter (what should match)
        let shift_modifiers = Modifiers::SHIFT;
        let enter_key = Key::Named(Named::Enter);
        
        let matches = shift_enter_keybind.keybind.matches(shift_modifiers, &enter_key);
        println!("Shift+Enter matches: {}", matches);
        println!("Expected modifiers: {:?}", shift_enter_keybind.keybind.modifiers);
        println!("Actual modifiers: shift={}, ctrl={}, alt={}, logo={}", 
                 shift_modifiers.shift(), shift_modifiers.control(), shift_modifiers.alt(), shift_modifiers.logo());
        
        assert!(matches, "Shift+Enter should match the keybind");
        
        // Test with regular Enter (what should NOT match)
        let no_modifiers = Modifiers::empty();
        let no_match = shift_enter_keybind.keybind.matches(no_modifiers, &enter_key);
        println!("Regular Enter matches: {}", no_match);
        
        assert!(!no_match, "Regular Enter should NOT match the keybind");
    }
}
