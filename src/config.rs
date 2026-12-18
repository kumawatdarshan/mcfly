//! Typed schema for the user's `config.toml`.
//!
//! Every field is optional: the file only overrides whatever it sets, everything
//! else keeps the built-in default from [`crate::settings::Settings::default`].

use std::path::Path;

use serde::Deserialize;

use crate::keybind::Keybind;
use crate::settings::{InterfaceView, KeyScheme, ResultFilter, ResultSort};

/// Contents of `config.toml`.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FileConfig {
    pub general: GeneralConfig,
    pub history: HistoryConfig,
    pub search: SearchConfig,
    pub interface: InterfaceConfig,
    pub keybinds: KeybindsConfig,
    pub colors: ColorsConfig,
}

/// Bindings for the Emacs key scheme. The Vim scheme keeps fixed bindings.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KeybindsConfig {
    pub edit: Option<Keybind>,
    pub execute: Option<Keybind>,
    pub exit: Option<Keybind>,
    pub sort: Option<Keybind>,
    pub delete: Option<Keybind>,
    pub filter: Option<Keybind>,
    pub up: Option<Keybind>,
    pub down: Option<Keybind>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GeneralConfig {
    pub debug: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HistoryConfig {
    /// How many of the most recent history records to consider when searching.
    pub limit: Option<i64>,
    /// Commands matching this regular expression are never recorded.
    pub ignore_pattern: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SearchConfig {
    pub results: Option<u16>,
    pub fuzzy: Option<i16>,
    pub results_sort: Option<ResultSort>,
    pub results_filter: Option<ResultFilter>,
    pub delete_without_confirm: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InterfaceConfig {
    pub view: Option<InterfaceView>,
    pub key_scheme: Option<KeyScheme>,
    pub prompt: Option<String>,
    pub light_mode: Option<bool>,
    pub disable_menu: Option<bool>,
    pub disable_run_command: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ColorsConfig {
    pub menubar: MenubarColors,
    pub darkmode: ModeColors,
    pub lightmode: ModeColors,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MenubarColors {
    pub bg: Option<String>,
    pub fg: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModeColors {
    pub prompt: Option<String>,
    pub timing: Option<String>,
    pub results_fg: Option<String>,
    pub results_bg: Option<String>,
    pub results_hl: Option<String>,
    pub results_selection_fg: Option<String>,
    pub results_selection_bg: Option<String>,
    pub results_selection_hl: Option<String>,
}

impl FileConfig {
    /// Parse the TOML contents of a config file.
    pub fn parse(contents: &str) -> Result<Self, config::ConfigError> {
        config::Config::builder()
            .add_source(config::File::from_str(contents, config::FileFormat::Toml))
            .build()?
            .try_deserialize()
    }

    /// Load and parse a config file from disk.
    pub fn from_path(path: &Path) -> Result<Self, config::ConfigError> {
        config::Config::builder()
            .add_source(config::File::from(path))
            .build()?
            .try_deserialize()
    }
}

#[cfg(test)]
mod tests {
    use super::FileConfig;
    use crate::settings::{InterfaceView, KeyScheme, ResultFilter, ResultSort};

    #[test]
    fn parses_a_full_config() {
        let config = FileConfig::parse(
            r#"
            [general]
            debug = true

            [history]
            limit = 10000
            ignore_pattern = "^secret"

            [search]
            results = 50
            fuzzy = 2
            results_sort = "last_run"
            results_filter = "current_directory"
            delete_without_confirm = true

            [interface]
            view = "bottom"
            key_scheme = "vim"
            prompt = "❯"
            light_mode = true
            disable_menu = true
            disable_run_command = true

            [colors.menubar]
            bg = "red"

            [colors.darkmode]
            results_bg = "black"
            "#,
        )
        .unwrap();

        assert_eq!(config.general.debug, Some(true));
        assert_eq!(config.history.limit, Some(10000));
        assert_eq!(config.history.ignore_pattern.as_deref(), Some("^secret"));
        assert_eq!(config.search.results, Some(50));
        assert_eq!(config.search.fuzzy, Some(2));
        assert_eq!(config.search.results_sort, Some(ResultSort::LastRun));
        assert_eq!(
            config.search.results_filter,
            Some(ResultFilter::CurrentDirectory)
        );
        assert_eq!(config.search.delete_without_confirm, Some(true));
        assert_eq!(config.interface.view, Some(InterfaceView::Bottom));
        assert!(matches!(config.interface.key_scheme, Some(KeyScheme::Vim)));
        assert_eq!(config.interface.prompt.as_deref(), Some("❯"));
        assert_eq!(config.interface.light_mode, Some(true));
        assert_eq!(config.interface.disable_menu, Some(true));
        assert_eq!(config.interface.disable_run_command, Some(true));
        assert_eq!(config.colors.menubar.bg.as_deref(), Some("red"));
        assert_eq!(config.colors.darkmode.results_bg.as_deref(), Some("black"));
        assert_eq!(config.colors.lightmode.prompt, None);
    }

    #[test]
    fn empty_config_leaves_everything_unset() {
        let config = FileConfig::parse("").unwrap();

        assert_eq!(config.general.debug, None);
        assert_eq!(config.search.results, None);
        assert_eq!(config.interface.prompt, None);
        assert_eq!(config.colors.menubar.bg, None);
    }

    #[test]
    fn parses_keybinds() {
        let config = FileConfig::parse(
            r#"
            [keybinds]
            edit = { key = "tab" }
            execute = { key = "enter", modifiers = ["ctrl", "shift"] }
            "#,
        )
        .unwrap();

        let edit = config.keybinds.edit.unwrap();
        assert_eq!(edit.code, crossterm::event::KeyCode::Tab);
        assert_eq!(edit.modifiers, crossterm::event::KeyModifiers::NONE);

        let execute = config.keybinds.execute.unwrap();
        assert_eq!(execute.code, crossterm::event::KeyCode::Enter);
        assert_eq!(
            execute.modifiers,
            crossterm::event::KeyModifiers::CONTROL | crossterm::event::KeyModifiers::SHIFT
        );

        assert!(config.keybinds.filter.is_none());
    }

    #[test]
    fn rejects_unknown_keybind_keys() {
        let err = FileConfig::parse("[keybinds]\nedit = { key = \"nope\" }").unwrap_err();

        assert!(err.to_string().contains("nope"), "{err}");
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let err = FileConfig::parse("[search]\nresult = 50").unwrap_err();

        assert!(err.to_string().contains("result"), "{err}");
    }

    #[test]
    fn invalid_enum_values_are_rejected() {
        let err = FileConfig::parse("[interface]\nkey_scheme = \"nano\"").unwrap_err();

        assert!(err.to_string().contains("nano"), "{err}");
    }
}
