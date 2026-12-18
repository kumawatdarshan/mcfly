//! Configurable key bindings for the Emacs key scheme.
//!
//! Bindings are declared in `config.toml` as tables:
//!
//! ```toml
//! [keybinds]
//! edit = { key = "tab" }
//! execute = { key = "enter", modifiers = ["ctrl"] }
//! ```

use std::fmt;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use serde::Deserialize;

/// A single key binding: a key plus any modifier keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keybind {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

/// One modifier in a config file key binding.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Modifier {
    #[serde(alias = "control")]
    Ctrl,
    #[serde(alias = "option", alias = "meta")]
    Alt,
    Shift,
    #[serde(alias = "cmd", alias = "command", alias = "win")]
    Super,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeybindRepr {
    key: String,
    #[serde(default)]
    modifiers: Vec<Modifier>,
}

impl<'de> Deserialize<'de> for Keybind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let repr = KeybindRepr::deserialize(deserializer)?;
        Keybind::parse(&repr.key, &repr.modifiers).map_err(serde::de::Error::custom)
    }
}

impl Keybind {
    fn simple(code: KeyCode) -> Self {
        Keybind {
            code,
            modifiers: KeyModifiers::NONE,
        }
    }

    fn parse(key: &str, modifiers: &[Modifier]) -> Result<Self, String> {
        let code = parse_key_code(key)?;
        let mut flags = KeyModifiers::NONE;
        for modifier in modifiers {
            flags |= match modifier {
                Modifier::Ctrl => KeyModifiers::CONTROL,
                Modifier::Alt => KeyModifiers::ALT,
                Modifier::Shift => KeyModifiers::SHIFT,
                Modifier::Super => KeyModifiers::SUPER,
            };
        }
        Ok(Keybind {
            code,
            modifiers: flags,
        })
    }

    /// Whether `event` presses this binding.
    #[must_use]
    pub fn matches(&self, event: KeyEvent) -> bool {
        if event.kind != KeyEventKind::Press {
            return false;
        }

        let (event_code, event_modifiers) = normalize(event.code, event.modifiers);
        let (bind_code, bind_modifiers) = normalize(self.code, self.modifiers);

        let code_matches = match (event_code, bind_code) {
            (KeyCode::Char(a), KeyCode::Char(b)) => a.eq_ignore_ascii_case(&b),
            (a, b) => a == b,
        };
        if !code_matches {
            return false;
        }

        // For character keys the character's case already encodes Shift, and
        // terminals disagree about whether they report the modifier too.
        if matches!(event_code, KeyCode::Char(_)) {
            event_modifiers & !KeyModifiers::SHIFT == bind_modifiers & !KeyModifiers::SHIFT
        } else {
            event_modifiers == bind_modifiers
        }
    }
}

impl fmt::Display for Keybind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (flag, label) in [
            (KeyModifiers::CONTROL, "CTRL-"),
            (KeyModifiers::ALT, "ALT-"),
            (KeyModifiers::SHIFT, "SHIFT-"),
            (KeyModifiers::SUPER, "SUPER-"),
        ] {
            if self.modifiers.contains(flag) {
                f.write_str(label)?;
            }
        }
        f.write_str(&key_code_label(self.code))
    }
}

/// Fold the terminal-dependent spellings of a key into one canonical form.
fn normalize(code: KeyCode, modifiers: KeyModifiers) -> (KeyCode, KeyModifiers) {
    match code {
        KeyCode::Char('\r' | '\n') => (KeyCode::Enter, modifiers),
        KeyCode::BackTab => (KeyCode::Tab, modifiers | KeyModifiers::SHIFT),
        code => (code, modifiers),
    }
}

fn parse_key_code(key: &str) -> Result<KeyCode, String> {
    let lowered = key.to_lowercase();
    let code = match lowered.as_str() {
        "enter" | "return" => KeyCode::Enter,
        "tab" => KeyCode::Tab,
        "backtab" => KeyCode::BackTab,
        "esc" | "escape" => KeyCode::Esc,
        "backspace" => KeyCode::Backspace,
        "delete" | "del" => KeyCode::Delete,
        "insert" | "ins" => KeyCode::Insert,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "pageup" | "pgup" => KeyCode::PageUp,
        "pagedown" | "pgdn" => KeyCode::PageDown,
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "space" => KeyCode::Char(' '),
        _ => {
            if let Some(number) = lowered.strip_prefix('f')
                && let Ok(number) = number.parse::<u8>()
                && (1..=12).contains(&number)
            {
                KeyCode::F(number)
            } else {
                let mut chars = key.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => KeyCode::Char(c),
                    _ => return Err(format!("unknown key `{key}`")),
                }
            }
        }
    };
    Ok(code)
}

fn key_code_label(code: KeyCode) -> String {
    match code {
        KeyCode::Enter => String::from("⏎"),
        KeyCode::Tab => String::from("TAB"),
        KeyCode::BackTab => String::from("SHIFT-TAB"),
        KeyCode::Esc => String::from("ESC"),
        KeyCode::Backspace => String::from("⌫"),
        KeyCode::Delete => String::from("DEL"),
        KeyCode::Insert => String::from("INS"),
        KeyCode::Home => String::from("HOME"),
        KeyCode::End => String::from("END"),
        KeyCode::PageUp => String::from("PGUP"),
        KeyCode::PageDown => String::from("PGDN"),
        KeyCode::Up => String::from("↑"),
        KeyCode::Down => String::from("↓"),
        KeyCode::Left => String::from("←"),
        KeyCode::Right => String::from("→"),
        KeyCode::Char(' ') => String::from("SPACE"),
        KeyCode::Char(c) => c.to_uppercase().to_string(),
        KeyCode::F(number) => format!("F{number}"),
        other => format!("{other:?}").to_uppercase(),
    }
}

/// The configurable bindings used by the interface.
#[derive(Debug)]
pub struct Keybinds {
    pub edit: Keybind,
    pub execute: Keybind,
    pub exit: Keybind,
    pub sort: Keybind,
    pub delete: Keybind,
    pub filter: Keybind,
    pub up: Keybind,
    pub down: Keybind,
}

impl Default for Keybinds {
    fn default() -> Self {
        Keybinds {
            edit: Keybind::simple(KeyCode::Tab),
            execute: Keybind::simple(KeyCode::Enter),
            exit: Keybind::simple(KeyCode::Esc),
            sort: Keybind::simple(KeyCode::F(1)),
            delete: Keybind::simple(KeyCode::F(2)),
            filter: Keybind::simple(KeyCode::F(3)),
            up: Keybind::simple(KeyCode::Up),
            down: Keybind::simple(KeyCode::Down),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Keybind, Keybinds, Modifier};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn bind(key: &str, modifiers: &[Modifier]) -> Keybind {
        Keybind::parse(key, modifiers).unwrap()
    }

    fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn defaults_are_the_historical_keys() {
        let keybinds = Keybinds::default();

        assert!(keybinds.edit.matches(press(KeyCode::Tab, KeyModifiers::NONE)));
        assert!(keybinds.execute.matches(press(KeyCode::Enter, KeyModifiers::NONE)));
        assert!(keybinds.exit.matches(press(KeyCode::Esc, KeyModifiers::NONE)));
        assert!(keybinds.sort.matches(press(KeyCode::F(1), KeyModifiers::NONE)));
        assert!(keybinds.delete.matches(press(KeyCode::F(2), KeyModifiers::NONE)));
        assert!(keybinds.filter.matches(press(KeyCode::F(3), KeyModifiers::NONE)));
        assert!(keybinds.up.matches(press(KeyCode::Up, KeyModifiers::NONE)));
        assert!(keybinds.down.matches(press(KeyCode::Down, KeyModifiers::NONE)));
    }

    #[test]
    fn enter_matches_the_newline_characters() {
        let execute = bind("enter", &[]);

        assert!(execute.matches(press(KeyCode::Char('\r'), KeyModifiers::NONE)));
        assert!(execute.matches(press(KeyCode::Char('\n'), KeyModifiers::NONE)));
    }

    #[test]
    fn shift_tab_matches_backtab() {
        let edit = bind("tab", &[Modifier::Shift]);

        assert!(edit.matches(press(KeyCode::BackTab, KeyModifiers::NONE)));
        assert!(!edit.matches(press(KeyCode::Tab, KeyModifiers::NONE)));
    }

    #[test]
    fn modifiers_are_required() {
        let execute = bind("enter", &[Modifier::Ctrl]);

        assert!(execute.matches(press(KeyCode::Enter, KeyModifiers::CONTROL)));
        assert!(!execute.matches(press(KeyCode::Enter, KeyModifiers::NONE)));
    }

    #[test]
    fn char_matching_ignores_case_and_shift() {
        let edit = bind("e", &[Modifier::Ctrl]);

        assert!(edit.matches(press(KeyCode::Char('e'), KeyModifiers::CONTROL)));
        assert!(edit.matches(press(
            KeyCode::Char('E'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT
        )));
        assert!(!edit.matches(press(KeyCode::Char('e'), KeyModifiers::NONE)));
    }

    #[test]
    fn parses_named_and_single_char_keys() {
        assert!(bind("pageup", &[]).matches(press(KeyCode::PageUp, KeyModifiers::NONE)));
        assert!(bind("f12", &[]).matches(press(KeyCode::F(12), KeyModifiers::NONE)));
        assert!(bind("é", &[]).matches(press(KeyCode::Char('é'), KeyModifiers::NONE)));
    }

    #[test]
    fn rejects_unknown_keys() {
        assert!(Keybind::parse("nope", &[]).is_err());
        assert!(Keybind::parse("f13", &[]).is_err());
        assert!(Keybind::parse("ab", &[]).is_err());
    }

    #[test]
    fn displays_labels_for_the_menubar() {
        assert_eq!(bind("tab", &[]).to_string(), "TAB");
        assert_eq!(bind("enter", &[]).to_string(), "⏎");
        assert_eq!(
            bind("e", &[Modifier::Ctrl]).to_string(),
            "CTRL-E",
            "modifiers are prefixed"
        );
        assert_eq!(bind("f2", &[]).to_string(), "F2");
    }
}
