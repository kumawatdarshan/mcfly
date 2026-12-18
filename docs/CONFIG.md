# McFly Configuration Guide

McFly reads its settings from a single TOML file, `config.toml`.

## Where the config file lives

McFly reads `config.toml` from the platform config directory:

| Platform | Path |
|---|---|
| Linux | `$XDG_CONFIG_HOME/mcfly/config.toml` (usually `~/.config/mcfly/config.toml`) |
| macOS | `~/Library/Application Support/McFly/config.toml` |
| Windows | `%APPDATA%\McFly\config\config.toml` |

The file is optional: without it, every setting keeps its built-in default.

## Precedence

```
built-in defaults  <  config.toml  <  command-line flags
```

Flags such as `--debug`, or `--results` / `--fuzzy` / `--delete_without_confirm`
on the `search` subcommand, override the config file for that invocation.
Per-command options (`add`, `dump`, `stats`, ...) are CLI-only and have no config
equivalent.

## Errors and fallbacks

- Unknown sections or keys, wrong types, or invalid enum values make the whole
  file fail to load: McFly prints an error and runs with defaults.
- A few individual values are validated later: an invalid `history.ignore_pattern`
  regex, an `interface.prompt` that is not exactly one character, or an unknown
  color name prints a warning and that one setting keeps its default.

## Full example

```toml
[general]
debug = false

[history]
limit = 10000
ignore_pattern = "^(kubectl|helm) |password"

[search]
results = 30
fuzzy = 0
results_sort = "rank"
results_filter = "global"
delete_without_confirm = false

[interface]
view = "top"
key_scheme = "emacs"
prompt = "$"
light_mode = false
disable_menu = false
disable_run_command = false

[keybinds]
edit    = { key = "tab" }
execute = { key = "enter" }
exit    = { key = "esc" }
sort    = { key = "f1" }
delete  = { key = "f2" }
filter  = { key = "f3" }
up      = { key = "up" }
down    = { key = "down" }

[colors.menubar]
bg = "blue"
fg = "white"

[colors.darkmode]
prompt = "white"
timing = "blue"
results_fg = "white"
results_bg = "black"
results_hl = "blue"
results_selection_fg = "black"
results_selection_bg = "dark_grey"
results_selection_hl = "dark_green"

[colors.lightmode]
prompt = "black"
timing = "dark_blue"
results_fg = "black"
results_bg = "white"
results_hl = "blue"
results_selection_fg = "white"
results_selection_bg = "dark_grey"
results_selection_hl = "grey"
```

## Reference

### `[general]`

| Key | Type | Default | Description |
|---|---|---|---|
| `debug` | bool | `false` | Debug output. Also enabled by `--debug`. |

### `[history]`

| Key | Type | Default | Description |
|---|---|---|---|
| `limit` | integer | unset | Only consider the latest N history records when searching. Useful with a very large database if McFly launches slowly. Omit for no limit. |
| `ignore_pattern` | string | unset | Regular expression of commands that are never recorded. Unanchored: add `^` to match from the start of the command. Empty string is ignored. |

### `[search]`

| Key | Type | Default | Description |
|---|---|---|---|
| `results` | integer (0-65535) | `30` | Maximum number of results shown. |
| `fuzzy` | integer | `0` | Fuzzy-find results. `0` is off; higher numbers weight shorter/earlier matches more. The 2-5 range works well. |
| `results_sort` | `"rank"` or `"last_run"` | `"rank"` | Initial result ordering. Toggle in the UI. |
| `results_filter` | `"global"` or `"current_directory"` | `"global"` | Initial directory filter. Toggle with the `filter` key in the UI, or override per invocation with `mcfly search --results-filter`. |
| `delete_without_confirm` | bool | `false` | Skip the confirmation when deleting an entry. |

### `[interface]`

| Key | Type | Default | Description |
|---|---|---|---|
| `view` | `"top"` or `"bottom"` | `"top"` | Where the results list is drawn. |
| `key_scheme` | `"emacs"` or `"vim"` | `"emacs"` | Key scheme. `[keybinds]` overrides apply on top of either scheme. |
| `prompt` | string | `"$"` | Prompt shown before the search input. Must be exactly one character. |
| `light_mode` | bool | `false` | Use the `[colors.lightmode]` palette instead of `[colors.darkmode]`. |
| `disable_menu` | bool | `false` | Hide the menu bar. |
| `disable_run_command` | bool | `false` | Never run the selected command; always hand it back for editing. |

### `[keybinds]`

Overrides for the active key scheme. Each action is a table:

```toml
[keybinds]
execute = { key = "enter", modifiers = ["ctrl"] }
```

`modifiers` is optional and stackable. Accepted modifiers: `ctrl`, `alt`,
`shift`, `super` (aliases: `control`, `option`, `meta`, `cmd`, `command`, `win`).

`key` is a single character (`"e"`, `"é"`) or one of:
`enter`, `return`, `tab`, `backtab`, `esc`, `escape`, `backspace`, `delete`,
`del`, `insert`, `ins`, `home`, `end`, `pageup`, `pgup`, `pagedown`, `pgdn`,
`up`, `down`, `left`, `right`, `space`, `f1`-`f12`.

| Action | Default | Description |
|---|---|---|
| `edit` | `tab` | Accept the selection for editing instead of running it. |
| `execute` | `enter` | Accept the selection (runs it unless `disable_run_command`). |
| `exit` | `esc` | Exit the search interface. |
| `sort` | `f1` | Toggle rank / last-run sorting. |
| `delete` | `f2` | Delete the selected history entry. |
| `filter` | `f3` | Toggle all-directories / this-directory filtering. |
| `up` | `up` | Move the selection up. |
| `down` | `down` | Move the selection down. |

Notes:

- Only the actions listed in `[keybinds]` override the scheme; anything
  omitted keeps the scheme's built-in keys. The defaults in the table are
  the Emacs scheme's keys.
- Matching is exact on modifiers, with terminal quirks normalized: `enter`
  also matches the `\r` / `\n` characters, `shift+tab` is the same as
  `backtab`, and character matching ignores case and the `shift` modifier.
- Configured bindings take precedence over the active scheme, so binding an
  action to e.g. `ctrl+e` shadows end-of-line, and a plain character binding
  shadows typing that character in the Vim insert mode.
- `ctrl+c`, `ctrl+g`, `ctrl+z` and `ctrl+r` always remain emergency exits,
  even if a `[keybinds]` entry uses them.
- The Vim scheme keeps its fixed keys (movement, modes, etc.) for everything
  not overridden.

### `[colors.menubar]`, `[colors.darkmode]`, `[colors.lightmode]`

Color names follow the crossterm palette, case-insensitive:
`black`, `dark_grey`, `red`, `dark_red`, `green`, `dark_green`, `yellow`,
`dark_yellow`, `blue`, `dark_blue`, `magenta`, `dark_magenta`, `cyan`,
`dark_cyan`, `white`, `grey`, `reset`.

| Section | Keys |
|---|---|
| `menubar` | `bg`, `fg` |
| `darkmode` | `prompt`, `timing`, `results_fg`, `results_bg`, `results_hl`, `results_selection_fg`, `results_selection_bg`, `results_selection_hl` |
| `lightmode` | same as `darkmode` |

## Migrating from environment variables

Preference environment variables are no longer read. Move them into
`config.toml`:

| Old environment variable | New config key |
|---|---|
| `MCFLY_LIGHT` | `interface.light_mode` |
| `MCFLY_KEY_SCHEME` | `interface.key_scheme` |
| `MCFLY_FUZZY` | `search.fuzzy` |
| `MCFLY_RESULTS` | `search.results` |
| `MCFLY_DELETE_WITHOUT_CONFIRM` | `search.delete_without_confirm` |
| `MCFLY_INTERFACE_VIEW` | `interface.view` |
| `MCFLY_DISABLE_MENU` | `interface.disable_menu` |
| `MCFLY_DISABLE_RUN_COMMAND` | `interface.disable_run_command` |
| `MCFLY_RESULTS_SORT` | `search.results_sort` |
| `MCFLY_RESULTS_FILTER` | `search.results_filter` |
| `MCFLY_PROMPT` | `interface.prompt` |
| `MCFLY_IGNORE_PATTERN` | `history.ignore_pattern` |
| `MCFLY_HISTORY_LIMIT` | `history.limit` |
| `MCFLY_DEBUG` | `general.debug` |

## Environment variables McFly still reads

These are runtime wiring set by the shell integration, not settings:

- `MCFLY_HISTORY` - the temporary history file for the current session.
- `MCFLY_SESSION_ID` - random per-session ID.
- `MCFLY_HISTFILE` / `HISTFILE` - the user's real shell history file.
- `PWD` / `OLDPWD` - current and previous directory.
- `MCFLY_BASH_SEARCH_KEYBINDING`, `MCFLY_BASH_ACCEPT_LINE_KEYBINDING`,
  `MCFLY_BASH_USE_TIOCSTI` - used by the bash integration script.
