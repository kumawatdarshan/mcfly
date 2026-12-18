use crate::cli::{Cli, DumpFormat, SortOrder, SubCommand};
use crate::config::FileConfig;
use crate::keybind::Keybinds;
use crate::shell_history;
use crate::time::parse_timestamp;
use clap::Parser;
use crossterm::style::Color;
use directories_next::{ProjectDirs, UserDirs};
use regex::Regex;
use serde::Deserialize;
use std::env;
use std::path::PathBuf;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

#[derive(Debug)]
pub enum Mode {
    Add,
    Search,
    Train,
    Move,
    Init,
    Dump,
    Stats,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyScheme {
    Emacs,
    Vim,
}

#[derive(Debug)]
pub enum InitMode {
    Bash,
    Zsh,
    Fish,
    Powershell,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterfaceView {
    Top,
    Bottom,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultSort {
    Rank,
    LastRun,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultFilter {
    Global,
    CurrentDirectory,
}

#[derive(Debug, Clone, Copy)]
pub enum HistoryFormat {
    /// bash format - commands in plain text, one per line, with multi-line commands joined.
    /// HISTTIMEFORMAT is assumed to be empty.
    Bash,

    /// zsh format - commands in plain text, with multiline commands on multiple lines.
    /// `McFly` does not currently handle joining these lines; they're treated as separate commands.
    /// If --zsh-extended-history was given, `extended_history` will be true, and we'll strip the
    /// timestamp from the beginning of each command.
    Zsh { extended_history: bool },

    /// fish's pseudo-yaml, with commands stored as 'cmd' with multiple lines joined into one with
    /// '\n', and with timestamps stored as 'when'.  ('paths' is ignored.)
    /// (Some discussion of changing format: https://github.com/fish-shell/fish-shell/pull/6493)
    Fish,
}

/// Time range, it can be:
/// - `..`
/// - `since..before`
/// - `since..`
/// - `..before`
#[derive(Debug, Clone, Default)]
pub struct TimeRange {
    pub since: Option<i64>,
    pub before: Option<i64>,
}

#[derive(Debug)]
pub struct Colors {
    pub menubar_bg: Color,
    pub menubar_fg: Color,
    pub darkmode_colors: DarkModeColors,
    pub lightmode_colors: LightModeColors,
}

#[derive(Debug)]
pub struct DarkModeColors {
    pub prompt: Color,
    pub timing: Color,
    pub results_fg: Color,
    pub results_bg: Color,
    pub results_hl: Color,
    pub results_selection_fg: Color,
    pub results_selection_bg: Color,
    pub results_selection_hl: Color,
}

#[derive(Debug)]
pub struct LightModeColors {
    pub prompt: Color,
    pub timing: Color,
    pub results_fg: Color,
    pub results_bg: Color,
    pub results_hl: Color,
    pub results_selection_fg: Color,
    pub results_selection_bg: Color,
    pub results_selection_hl: Color,
}

#[derive(Debug)]
pub struct Settings {
    pub mode: Mode,
    pub debug: bool,
    pub fuzzy: i16,
    pub session_id: String,
    pub mcfly_history: PathBuf,
    pub output_selection: Option<String>,
    pub command: String,
    pub dir: String,
    pub results: u16,
    pub when_run: Option<i64>,
    pub exit_code: Option<i32>,
    pub old_dir: Option<String>,
    pub append_to_histfile: Option<String>,
    pub refresh_training_cache: bool,
    pub lightmode: bool,
    pub key_scheme: KeyScheme,
    pub keybinds: Keybinds,
    pub history_format: HistoryFormat,
    pub limit: Option<i64>,
    pub skip_environment_check: bool,
    pub init_mode: InitMode,
    pub delete_without_confirm: bool,
    pub interface_view: InterfaceView,
    pub result_sort: ResultSort,
    pub result_filter: ResultFilter,
    pub disable_menu: bool,
    pub prompt: String,
    pub disable_run_command: bool,
    pub time_range: TimeRange,
    pub sort_order: SortOrder,
    pub pattern: Option<Regex>,
    pub commands_to_ignore: Option<Regex>,
    pub dump_format: DumpFormat,
    pub colors: Colors,
    pub stats_min_cmd_length: i16,
    pub stats_cmds: i16,
    pub stats_dirs: i16,
    pub stats_global_commands_to_ignore: i16,
    pub stats_only_dir: Option<String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            mode: Mode::Add,
            output_selection: None,
            command: String::new(),
            session_id: String::new(),
            mcfly_history: PathBuf::new(),
            dir: String::new(),
            results: 30,
            when_run: None,
            exit_code: None,
            old_dir: None,
            refresh_training_cache: false,
            append_to_histfile: None,
            debug: false,
            fuzzy: 0,
            lightmode: false,
            key_scheme: KeyScheme::Emacs,
            keybinds: Keybinds::default(),
            history_format: HistoryFormat::Bash,
            limit: None,
            skip_environment_check: false,
            init_mode: InitMode::Bash,
            delete_without_confirm: false,
            interface_view: InterfaceView::Top,
            result_sort: ResultSort::Rank,
            result_filter: ResultFilter::Global,
            disable_menu: false,
            prompt: String::from("$"),
            disable_run_command: false,
            time_range: TimeRange::default(),
            sort_order: SortOrder::default(),
            pattern: None,
            commands_to_ignore: None,
            dump_format: DumpFormat::default(),
            colors: Colors {
                menubar_bg: Color::Blue,
                menubar_fg: Color::White,
                darkmode_colors: DarkModeColors {
                    prompt: Color::White,
                    timing: Color::Blue,
                    results_fg: Color::White,
                    results_bg: Color::Black,
                    results_hl: Color::Blue,
                    results_selection_fg: Color::Black,
                    results_selection_bg: Color::DarkGrey,
                    results_selection_hl: Color::DarkGreen,
                },
                lightmode_colors: LightModeColors {
                    prompt: Color::Black,
                    timing: Color::DarkBlue,
                    results_fg: Color::Black,
                    results_bg: Color::White,
                    results_hl: Color::Blue,
                    results_selection_fg: Color::White,
                    results_selection_bg: Color::DarkGrey,
                    results_selection_hl: Color::Grey,
                },
            },
            stats_min_cmd_length: 0,
            stats_cmds: 10,
            stats_dirs: 0,
            stats_global_commands_to_ignore: 10,
            stats_only_dir: None,
        }
    }
}

impl Settings {
    pub fn parse_args() -> Settings {
        let cli = Cli::parse();

        let mut settings = Settings {
            skip_environment_check: cli.is_init(),
            ..Default::default()
        };

        settings.load_config();

        settings.debug = cli.debug || settings.debug;

        settings.session_id = cli.session_id.unwrap_or_else(||
            env::var("MCFLY_SESSION_ID")
                .unwrap_or_else(|err| {
                    if !settings.skip_environment_check {
                        panic!(
                            "McFly error: Please ensure that MCFLY_SESSION_ID contains a random session ID ({err})"
                        )
                    } else {
                        String::new()
                    }
                }
            )
        );

        settings.mcfly_history = cli.mcfly_history.unwrap_or_else(|| {
            {
                env::var("MCFLY_HISTORY").unwrap_or_else(|err| {
                    if !settings.skip_environment_check {
                        panic!("McFly error: Please ensure that MCFLY_HISTORY is set ({err})")
                    } else {
                        String::new()
                    }
                })
            }
            .into()
        });

        {
            use crate::cli::HistoryFormat::{Bash, Fish, Zsh, ZshExtended};
            settings.history_format = match cli.history_format {
                Bash => HistoryFormat::Bash,
                Zsh => HistoryFormat::Zsh {
                    extended_history: false,
                },
                ZshExtended => HistoryFormat::Zsh {
                    extended_history: true,
                },
                Fish => HistoryFormat::Fish,
            };
        }

        match cli.command {
            SubCommand::Add {
                command,
                exit,
                append_to_histfile,
                when,
                directory,
                old_directory,
            } => {
                settings.mode = Mode::Add;

                settings.when_run = when.or_else(|| {
                    Some(
                        SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_else(|err| {
                                panic!("McFly error: Time went backwards ({err})")
                            })
                            .as_secs() as i64,
                    )
                });

                settings.append_to_histfile = append_to_histfile;

                settings.exit_code = exit;

                settings.dir = directory.unwrap_or_else(pwd);

                settings.old_dir = old_directory.or_else(|| env::var("OLDPWD").ok());

                if !command.is_empty() {
                    settings.command = command.join(" ");
                } else {
                    settings.command = shell_history::last_history_line(
                        &settings.mcfly_history,
                        settings.history_format,
                    )
                    .unwrap_or_default();
                }

                // CD shows PWD as the resulting directory, but we want it from the source directory.
                if settings.command.starts_with("cd ")
                    || settings.command.starts_with("pushd ")
                    || settings.command.starts_with("j ")
                {
                    settings.dir = settings.old_dir.clone().unwrap_or(settings.dir);
                }
            }

            SubCommand::Search {
                command,
                directory,
                results,
                fuzzy,
                delete_without_confirm,
                results_filter,
                output_selection,
            } => {
                settings.mode = Mode::Search;

                settings.dir = directory.unwrap_or_else(pwd);

                if let Some(results) = results {
                    settings.results = results;
                }

                if let Some(fuzzy) = fuzzy {
                    settings.fuzzy = fuzzy;
                }

                if let Some(filter) = results_filter {
                    use crate::cli::ResultsFilter::{CurrentDirectory, Global};
                    settings.result_filter = match filter {
                        Global => ResultFilter::Global,
                        CurrentDirectory => ResultFilter::CurrentDirectory,
                    };
                }

                settings.delete_without_confirm =
                    delete_without_confirm || settings.delete_without_confirm;

                settings.output_selection = output_selection;

                if !command.is_empty() {
                    settings.command = command.join(" ");
                } else {
                    settings.command = shell_history::last_history_line(
                        &settings.mcfly_history,
                        settings.history_format,
                    )
                    .unwrap_or_default()
                    .trim_start_matches("#mcfly: ")
                    .trim_start_matches("#mcfly:")
                    .to_string();
                    shell_history::delete_last_history_entry_if_search(
                        &settings.mcfly_history,
                        settings.history_format,
                        settings.debug,
                    );
                }
            }

            SubCommand::Train { refresh_cache } => {
                settings.mode = Mode::Train;

                settings.refresh_training_cache = refresh_cache;
            }

            SubCommand::Move {
                old_dir_path,
                new_dir_path,
            } => {
                settings.mode = Mode::Move;

                settings.old_dir = Some(old_dir_path);
                settings.dir = new_dir_path;
            }

            SubCommand::Init { shell } => {
                settings.mode = Mode::Init;

                use crate::cli::InitMode::{Bash, Fish, Powershell, Zsh};
                settings.init_mode = match shell {
                    Bash => InitMode::Bash,
                    Zsh => InitMode::Zsh,
                    Fish => InitMode::Fish,
                    Powershell => InitMode::Powershell,
                };
            }

            SubCommand::Dump {
                since,
                before,
                sort,
                regex,
                format,
            } => {
                settings.mode = Mode::Dump;

                settings.time_range.since = since.as_ref().map(|s| parse_timestamp(s));
                settings.time_range.before = before.as_ref().map(|s| parse_timestamp(s));
                settings.sort_order = sort;
                settings.pattern = regex;
                settings.dump_format = format;
            }

            SubCommand::Stats {
                min_cmd_length,
                cmds,
                dirs,
                global_commands_to_ignore,
                only_dir,
            } => {
                settings.mode = Mode::Stats;
                settings.stats_min_cmd_length = min_cmd_length;
                settings.stats_cmds = cmds;
                settings.stats_dirs = dirs;
                settings.stats_global_commands_to_ignore = global_commands_to_ignore;
                settings.stats_only_dir = only_dir;
            }
        }

        settings
    }

    /// Apply `config.toml` on top of the built-in defaults. Called before the
    /// command-line flags are applied, so flags always win over the file.
    fn load_config(&mut self) {
        let config_path = Settings::mcfly_config_path();
        if !config_path.exists() {
            return;
        }

        match FileConfig::from_path(&config_path) {
            Ok(file_config) => self.apply_config(file_config),
            Err(err) => eprintln!(
                "McFly error: unable to parse config file {} ({err})",
                config_path.display()
            ),
        }
    }

    fn apply_config(&mut self, file_config: FileConfig) {
        if let Some(debug) = file_config.general.debug {
            self.debug = debug;
        }

        if let Some(limit) = file_config.history.limit {
            self.limit = Some(limit);
        }

        if let Some(pattern) = file_config.history.ignore_pattern.as_deref()
            && !pattern.is_empty()
        {
            // A bad pattern shouldn't stop commands from being recorded, so warn and carry on.
            match Regex::new(pattern) {
                Ok(regex) => self.commands_to_ignore = Some(regex),
                Err(err) => eprintln!(
                    "McFly error: `history.ignore_pattern` is not a valid regular expression ({err})"
                ),
            }
        }

        if let Some(results) = file_config.search.results {
            self.results = results;
        }
        if let Some(fuzzy) = file_config.search.fuzzy {
            self.fuzzy = fuzzy;
        }
        if let Some(sort) = file_config.search.results_sort {
            self.result_sort = sort;
        }
        if let Some(filter) = file_config.search.results_filter {
            self.result_filter = filter;
        }
        if let Some(delete_without_confirm) = file_config.search.delete_without_confirm {
            self.delete_without_confirm = delete_without_confirm;
        }

        if let Some(view) = file_config.interface.view {
            self.interface_view = view;
        }
        if let Some(key_scheme) = file_config.interface.key_scheme {
            self.key_scheme = key_scheme;
        }
        if let Some(prompt) = file_config.interface.prompt {
            if prompt.chars().count() == 1 {
                self.prompt = prompt;
            } else {
                eprintln!("McFly error: `interface.prompt` must be exactly one character");
            }
        }
        if let Some(light_mode) = file_config.interface.light_mode {
            self.lightmode = light_mode;
        }
        if let Some(disable_menu) = file_config.interface.disable_menu {
            self.disable_menu = disable_menu;
        }
        if let Some(disable_run_command) = file_config.interface.disable_run_command {
            self.disable_run_command = disable_run_command;
        }

        let keybinds = file_config.keybinds;
        if let Some(edit) = keybinds.edit {
            self.keybinds.edit = edit;
        }
        if let Some(execute) = keybinds.execute {
            self.keybinds.execute = execute;
        }
        if let Some(exit) = keybinds.exit {
            self.keybinds.exit = exit;
        }
        if let Some(sort) = keybinds.sort {
            self.keybinds.sort = sort;
        }
        if let Some(delete) = keybinds.delete {
            self.keybinds.delete = delete;
        }
        if let Some(filter) = keybinds.filter {
            self.keybinds.filter = filter;
        }
        if let Some(up) = keybinds.up {
            self.keybinds.up = up;
        }
        if let Some(down) = keybinds.down {
            self.keybinds.down = down;
        }

        let colors = file_config.colors;
        apply_color(&colors.menubar.bg, &mut self.colors.menubar_bg);
        apply_color(&colors.menubar.fg, &mut self.colors.menubar_fg);
        apply_color(&colors.darkmode.prompt, &mut self.colors.darkmode_colors.prompt);
        apply_color(&colors.darkmode.timing, &mut self.colors.darkmode_colors.timing);
        apply_color(
            &colors.darkmode.results_fg,
            &mut self.colors.darkmode_colors.results_fg,
        );
        apply_color(
            &colors.darkmode.results_bg,
            &mut self.colors.darkmode_colors.results_bg,
        );
        apply_color(
            &colors.darkmode.results_hl,
            &mut self.colors.darkmode_colors.results_hl,
        );
        apply_color(
            &colors.darkmode.results_selection_fg,
            &mut self.colors.darkmode_colors.results_selection_fg,
        );
        apply_color(
            &colors.darkmode.results_selection_bg,
            &mut self.colors.darkmode_colors.results_selection_bg,
        );
        apply_color(
            &colors.darkmode.results_selection_hl,
            &mut self.colors.darkmode_colors.results_selection_hl,
        );
        apply_color(&colors.lightmode.prompt, &mut self.colors.lightmode_colors.prompt);
        apply_color(&colors.lightmode.timing, &mut self.colors.lightmode_colors.timing);
        apply_color(
            &colors.lightmode.results_fg,
            &mut self.colors.lightmode_colors.results_fg,
        );
        apply_color(
            &colors.lightmode.results_bg,
            &mut self.colors.lightmode_colors.results_bg,
        );
        apply_color(
            &colors.lightmode.results_hl,
            &mut self.colors.lightmode_colors.results_hl,
        );
        apply_color(
            &colors.lightmode.results_selection_fg,
            &mut self.colors.lightmode_colors.results_selection_fg,
        );
        apply_color(
            &colors.lightmode.results_selection_bg,
            &mut self.colors.lightmode_colors.results_selection_bg,
        );
        apply_color(
            &colors.lightmode.results_selection_hl,
            &mut self.colors.lightmode_colors.results_selection_hl,
        );
    }

    // Use ~/.mcfly only if it already exists, otherwise create 'mcfly' folder in XDG_CACHE_DIR
    #[must_use]
    pub fn mcfly_training_cache_path() -> PathBuf {
        let cache_dir = Settings::mcfly_xdg_dir().cache_dir().to_path_buf();

        Settings::mcfly_base_path(cache_dir).join(PathBuf::from("training-cache.v1.csv"))
    }

    // Use ~/.mcfly only if it already exists, otherwise create 'mcfly' folder in XDG_DATA_DIR
    #[must_use]
    pub fn mcfly_db_path() -> PathBuf {
        let data_dir = Settings::mcfly_xdg_dir().data_dir().to_path_buf();
        if data_dir.exists() {
            return Settings::mcfly_base_path(data_dir).join(PathBuf::from("history.db"));
        };

        let data_local_dir = Settings::mcfly_xdg_dir().data_local_dir().to_path_buf();
        Settings::mcfly_base_path(data_local_dir).join(PathBuf::from("history.db"))
    }

    // Use ~/.mcfly only if it already exists, otherwise create 'mcfly' folder in XDG_DATA_DIR
    #[must_use]
    pub fn mcfly_config_path() -> PathBuf {
        let data_dir = Settings::mcfly_xdg_dir().data_dir().to_path_buf();

        Settings::mcfly_base_path(data_dir).join(PathBuf::from("config.toml"))
    }

    fn mcfly_xdg_dir() -> ProjectDirs {
        ProjectDirs::from("", "", "McFly").unwrap()
    }

    fn mcfly_base_path(base_dir: PathBuf) -> PathBuf {
        Settings::mcfly_dir_in_home().unwrap_or(base_dir)
    }

    fn mcfly_dir_in_home() -> Option<PathBuf> {
        let user_dirs_file = UserDirs::new()
            .unwrap()
            .home_dir()
            .join(PathBuf::from(".mcfly"));

        user_dirs_file.exists().then_some(user_dirs_file)
    }
}

#[cfg(not(windows))]
#[must_use]
pub fn pwd() -> String {
    env::var("PWD")
        .unwrap_or_else(|err| panic!("McFly error: Unable to determine current directory ({err})"))
}

#[cfg(windows)]
pub fn pwd() -> String {
    env::current_dir()
        .unwrap_or_else(|err| {
            panic!(
                "McFly error: Unable to determine current directory ({})",
                err
            )
        })
        .display()
        .to_string()
}

/// Overwrite `target` when the config file provides a color name.
fn apply_color(value: &Option<String>, target: &mut Color) {
    if let Some(raw) = value {
        match Color::try_from(raw.as_str()) {
            Ok(color) => *target = color,
            Err(()) => eprintln!("McFly error: unknown color `{raw}`"),
        }
    }
}

impl TimeRange {
    /// Determine the range is full (`..`)
    #[inline]
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.since.is_none() && self.before.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(contents: &str) -> FileConfig {
        FileConfig::parse(contents).unwrap()
    }

    #[test]
    fn apply_config_overrides_defaults() {
        let mut settings = Settings::default();
        settings.apply_config(config(
            r#"
            [history]
            limit = 10000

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
            fg = "black"

            [colors.darkmode]
            prompt = "dark_green"
            "#,
        ));

        assert_eq!(settings.limit, Some(10000));
        assert_eq!(settings.results, 50);
        assert_eq!(settings.fuzzy, 2);
        assert_eq!(settings.result_sort, ResultSort::LastRun);
        assert_eq!(settings.result_filter, ResultFilter::CurrentDirectory);
        assert!(settings.delete_without_confirm);
        assert!(matches!(settings.interface_view, InterfaceView::Bottom));
        assert!(matches!(settings.key_scheme, KeyScheme::Vim));
        assert_eq!(settings.prompt, "❯");
        assert!(settings.lightmode);
        assert!(settings.disable_menu);
        assert!(settings.disable_run_command);
        assert_eq!(settings.colors.menubar_bg, Color::Red);
        assert_eq!(settings.colors.menubar_fg, Color::Black);
        assert_eq!(settings.colors.darkmode_colors.prompt, Color::DarkGreen);
    }

    #[test]
    fn apply_config_keeps_defaults_for_unset_values() {
        let mut settings = Settings::default();
        settings.apply_config(config(""));

        assert_eq!(settings.limit, None);
        assert_eq!(settings.results, 30);
        assert_eq!(settings.prompt, "$");
        assert_eq!(settings.colors.menubar_bg, Color::Blue);
        assert!(matches!(settings.result_sort, ResultSort::Rank));
    }

    #[test]
    fn apply_config_overrides_keybinds() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let mut settings = Settings::default();
        settings.apply_config(config(
            r#"
            [keybinds]
            edit = { key = "e", modifiers = ["ctrl"] }
            execute = { key = "enter", modifiers = ["alt"] }
            "#,
        ));

        assert!(
            settings
                .keybinds
                .edit
                .matches(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL))
        );
        assert!(
            settings
                .keybinds
                .execute
                .matches(KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT))
        );
        // Bindings that are not in the file keep their defaults.
        assert!(
            settings
                .keybinds
                .exit
                .matches(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        );
    }

    #[test]
    fn invalid_prompt_falls_back_to_default() {
        let mut settings = Settings::default();
        settings.apply_config(config("[interface]\nprompt = \"ab\""));

        assert_eq!(settings.prompt, "$");
    }

    #[test]
    fn invalid_ignore_pattern_does_not_panic() {
        let mut settings = Settings::default();
        settings.apply_config(config("[history]\nignore_pattern = \"(\""));

        assert!(settings.commands_to_ignore.is_none());
    }
}
