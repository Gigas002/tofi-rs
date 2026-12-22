# Changelog

## [Unreleased]

## [1.3.0] - 2026-12-22

### Changed

- The crates moved into `crates/`, each in the folder of its name.
- **Breaking**: `libtofi-rs` is now `tofi-rs-core` (Rust path `tofi_rs_core`);
  depend on `tofi-rs-core` instead.
- Tags no longer publish to crates.io for now: a release is on GitHub only.
- The keymap the compositor sends is read instead of mapped, and the drun tests pass
  the environment in instead of setting it: no `unsafe` left outside drawing into the
  shared-memory pool.
- The Wayland connection is built on smithay-client-toolkit, at its protocol versions
  (`wl_compositor` 6, `wl_seat` 10, `zwlr_layer_shell_v1` 4). Without a fractional
  scale, the buffer follows the integer scale the compositor prefers for the surface.
  Performance: no change expected, by reading the code (not measured): the same two
  buffers alternate as before.
- **Breaking** for code using `tofi-rs-wayland` directly: `Anchor` is
  smithay-client-toolkit's (`Anchor::TOP`…), `WaylandState`'s compositor, shm and layer
  shell are its states, and `ShmPool` has no type parameter.

### Fixed

- The pointer shows the default arrow over the launcher (through `wp_cursor_shape_v1`)
  unless `hide_cursor` is set; before, it kept the cursor it came with.
- A replaced clipboard offer is destroyed, and a drag over the launcher no longer
  replaces the clipboard offer that Ctrl+V pastes.
- The shared-memory pool and its buffers are destroyed when dropped.

## [1.2.0] - 2026-12-08

libtofi-rs API change: `EntryConfig` gains a public `hint_font` field, so code that builds it with a struct literal must set it or use `..EntryConfig::default()`.

### Added

- **Alternative pure-Rust `vello_cpu` + Parley renderer (`vello` Cargo feature).** Opt-in alternative to Cairo + Pango via `tofi-rs-gui-vello`. Build with `--features vello` to include both backends and pick at runtime with `--renderer cairo|vello` or `[base].renderer`, or build without Cairo, Pango, or HarfBuzz development libraries via `--no-default-features --features wayland,vello,history,logging`.
- **`libtofi_rs::drun::exec_args` and `libtofi_rs::drun::split_args`.** `exec_args` turns a desktop entry's `Exec` value into an argument vector following the Desktop Entry Specification (string unescaping, double-quote quoting, per-argument field-code expansion); `split_args` is the underlying quote-aware splitter.
- **`libtofi_rs::wayland::OutputInfo::logical_size` and `physical_size`.** The output's size in logical pixels (from `xdg-output` when available) and its rotated mode size.

### Fixed

- Enter chooses from what was typed before it, even when the keys and Enter arrive together
  (fast typing): "gi" then Enter could launch the first entry instead of gimp.
- **tofi says what went wrong instead of crashing.** Without a Wayland compositor, without
  the layer-shell protocol, when the window or the launcher can't be created, or when the
  single-instance lock can't be checked, tofi panicked (exit code 101). It now prints
  `tofi: ` and what failed (e.g. `tofi: cannot connect to Wayland: …`) and exits with 1.
- **Config and theme mistakes are reported instead of silently ignored.** A file that isn't valid TOML (including a wrong type, like `size = "16"`) used to make tofi quietly use the defaults for *every* setting in it; it is still unusable, but now an error says so and where. Unknown keys (such as a misspelled name), a `--config` or theme file that doesn't exist, and invalid values (an unknown `anchor`, `mode`, `algorithm`, `cursor_style`, `[results].mode`, size or colour) are now logged; invalid values still fall back to their defaults. `"center"`, `"bar"`, `"normal"` and `"vertical"` are now accepted as values too.
- **The drun list follows a change of language or desktop.** App names are localised and `OnlyShowIn`/`NotShowIn` depend on `XDG_CURRENT_DESKTOP`, but the cache was only refreshed when the application directories changed, so after switching `LANG` or compositor tofi kept showing the old names and apps. The cache now records both and is rebuilt when either differs.
- **drun finds apps by their `Keywords` again**, as upstream tofi does: typing "browser" finds Firefox. The keywords were read and cached but never matched. A keyword match ranks below a name match.
- **Fuzzy matching no longer freezes tofi.** It tried every way to match the query against each line, which is exponential: eight repeated letters against one 60-character line took 48 s, and ordinary queries took up to half a millisecond per line, so seconds per keystroke for a few thousand lines. It now finds the same best score in linear time (microseconds per line). Lines over 100 characters keep upstream's quicker first-match scoring.
- **Moving the selection no longer re-filters the list.** Every redraw, including arrow keys and Tab, matched and sorted every entry again; now that only happens when the query changes.
- **`tofi --completions <shell>` works while tofi is open.** It took the single-instance lock first, so it failed with "Another tofi instance is already running".
- **A key held while tofi loses keyboard focus stops repeating.** Its release goes elsewhere, so it used to repeat until tofi exited.
- **Pasting text with non-ASCII characters is reliable** (`clipboard` feature). The text arrives in chunks, and a chunk ending inside a multi-byte character was discarded along with the rest of the paste.
- **Going back after the results wrapped around no longer empties the list.** In horizontal mode, where pages differ in size, moving back from a page reached by wrapping past the end could underflow the scroll position (a crash in debug builds).
- **No more caches at fixed paths in `/tmp`.** With neither `XDG_CACHE_HOME` nor `HOME` set, the run and drun caches went to `/tmp/tofi-compgen` and `/tmp/tofi-drun`, where another user could plant a drun cache whose commands tofi would then launch. Without a cache directory tofi now scans every time instead.
- **Logs go to stderr instead of stdout.** In `run` and `dmenu` mode stdout carries the selection, and a warning (shown at the default `warn` level) used to land in front of it, so `tofi --mode dmenu | …` passed log text to the script. Colour codes are now also only used when stderr is a terminal.
- **Percentage sizes are right on scaled outputs.** `width` and `height` given in `%` were taken of the output's physical pixels but applied as logical ones, so `width = "50%"` filled 75 % of a 1.5×-scaled screen. They are now taken of the logical size, read from `xdg-output` when the compositor offers it (needed for fractional scales), else the physical size over the integer scale.
- **`[window].scale = false` works.** It was read but ignored. As in upstream tofi, pixel values (window size, margins, font size, borders, padding) are then physical pixels and tofi draws 1:1 instead of at the output's scale.
- **`[font].hint = false` works.** It was read but ignored; it now turns glyph hinting off. With `true` (the default) hinting is left to fontconfig as before.
- **The text is drawn at the scale the window was sized for.** Without the fractional-scale protocol, the text used the first output's scale even when tofi opened on another output with a different scale.
- **No more false "compositor will STRETCH" warning** with an edge anchor (`top`, `bottom`, `left`, `right`). A set width or height is kept and the window is centred along that edge, so the warning was wrong, and it appeared on every run.
- **Quoted `Exec` arguments containing spaces are no longer split apart** ([#61](https://github.com/Gigas002/tofi-rs/issues/61)). E.g. `"--profile-directory=Profile 1"` in Chromium PWA entries is now passed as one argument, without the literal quotes. Field-code values (`%c`, `%k`, `%i`) containing spaces also stay a single argument, and the terminal command is split with the same quoting rules.

### Changed

- Release binaries are stripped of debug symbols (smaller).
- **The `wayland` feature no longer implies `cairo`** (and `renderer` is kept as an alias for `cairo`), so pure-Rust `vello` builds compile without Cairo, Pango, or HarfBuzz.
- **Renderer backends split out of `tofi-rs-gui-ui` into `tofi-rs-gui-cairo` and `tofi-rs-gui-vello`.** `tofi-rs-gui-ui` now holds only the shared tokens, `Frame`, `Clip`, clip geometry, match-highlight lookup, and `Error::Render` with zero rendering dependencies.
- **`libtofi_rs::matching::filter`**: filtering and ranking a list against the query, with
  drun keywords ranked below names, moved from the binary into the library.
- Dependencies updated within their versions; dependabot groups its updates into one
  weekly pull request.
- **`libtofi_rs::entry::EntryConfig` has a new field, `hint_font`.** Struct literals must set it or end in `..EntryConfig::default()` (default `true`).
- **Drawing moved out of libtofi-rs into the new `tofi-rs-gui-ui` crate.** `libtofi_rs::color`
  is now `tofi_rs_gui_ui::tokens::color`; `EntryConfig` and its themes are
  `tofi_rs_gui_ui::tokens::look::Look` and its themes; drawing is
  `tofi_rs_gui_ui::molecules::launcher::Launcher`, given a `Frame` to draw.
  `libtofi_rs::entry::Entry` keeps only the state (input, cursor, results, selection) and is
  safe to create; `libtofi_rs::renderer` and `Error::Renderer` are gone, and libtofi-rs no
  longer links Cairo or Pango. `wayland::surface::create_surface` takes the background as
  `[r, g, b, a]`.
- **The Wayland connection moved out of libtofi-rs into the new `tofi-rs-wayland` crate**,
  which libtofi-rs no longer links: `libtofi_rs::wayland` (and its `surface`, `clipboard`),
  `shm`, `scale` and `input::keyboard` are now `tofi_rs_wayland`'s, and libtofi-rs's
  `wayland`, `renderer` and `clipboard` features and `Error::Wayland` are gone. The
  connection no longer edits the entry: it queues key presses and pasted text as
  `tofi_rs_wayland::Event`s (`WaylandState::take_events`), and `handle_keypress` is
  `press`, which only queues the key.

### Deprecated

- **`libtofi_rs::drun::exec_command`.** It returns a flat string that can't be split correctly; use `exec_args` instead.

### Removed

- **`libtofi_rs::noop`.** Removed unused placeholder that did nothing.

## [1.1.0] - 2026-09-04

### Added

- **Dmenu mode restored.** Use `tofi --mode dmenu` or `[base].mode = "dmenu"` in config. Reads newline-separated items from stdin and prints the selection to stdout (same behavior as upstream tofi / dmenu).

### Fixed

- **`--output` / `[base].output` now actually selects the target monitor.** Previously the requested output name was parsed but never passed through to surface creation, so tofi always opened on the compositor's default output regardless of the setting.

## [1.0.0] - 2026-04-19

### Breaking changes

- **Stdin / dmenu-style mode removed.** Only `drun` and `run` modes are supported.
- **Config format changed** from a flat keyfile to two separate TOML files.
- **`tofi-drun` / `tofi-run` symlinks removed.** Use `tofi --mode drun` / `tofi --mode run`.
- **`--drun` / `--run` flags replaced by `--mode`.** `tofi --drun` → `tofi --mode drun`; `tofi --run` → `tofi --mode run`.
- **CLI surface drastically reduced.** All visual and window geometry flags (anchor, width, height, colors, padding, font, …) are removed from the CLI; they are now theme-file-only. The surviving flags are: `--config`, `--theme`, `--mode`, `--output`, `--terminal`, `--algorithm`, `--history`.
- **`--include` removed.** Config file inclusion is no longer supported; use a single `config.toml`.
- **`clipboard` paste support is now opt-in.** Build with `--features clipboard` to enable; it is excluded from the default build.

### Migrating from C tofi (or tofi-rs 0.10.x)

#### File locations

|                | Old                                 | New                                                                      |
| -------------- | ----------------------------------- | ------------------------------------------------------------------------ |
| Config file    | `~/.config/tofi/config`             | `~/.config/tofi/config.toml`                                             |
| Theme          | Inline in config file               | `~/.config/tofi/themes/<name>.toml` (set `[base].theme = "<name>.toml"`) |
| History (run)  | `$XDG_STATE_HOME/tofi-history`      | unchanged                                                                |
| History (drun) | `$XDG_STATE_HOME/tofi-drun-history` | unchanged                                                                |

The config file now contains only behavioral options; all visual options move to the theme file. See [`examples/`](examples/) for annotated reference files.

#### Color format

Colors must now use `#rrggbb` or `#rrggbbaa` hex notation. CSS named colors and bare hex (`FFFFFF`) are no longer accepted.

#### Behavioral options (config.toml)

These options live in `~/.config/tofi/config.toml`. Options that were CLI-only remain CLI-only.

| Old key              | New section  | New key     | Old default   | New default    | Notes                               |
| -------------------- | ------------ | ----------- | ------------- | -------------- | ----------------------------------- |
| `output`             | `[base]`     | `output`    | `""`          | `""`           |                                     |
| `terminal`           | `[base]`     | `terminal`  | `$TERMINAL`   | `""` (env var) |                                     |
| `matching-algorithm` | `[matching]` | `algorithm` | `normal`      | `normal`       | values: `normal`, `prefix`, `fuzzy` |
| `require-match`      | `[matching]` | `require`   | `true`        | `true`         |                                     |
| `ascii-input`        | `[matching]` | `ascii`     | `false`       | `false`        |                                     |
| `history`            | `[history]`  | `history`   | `true`        | `true`         |                                     |
| `history-file`       | `[history]`  | `path`      | _(XDG state)_ | _(XDG state)_  |                                     |

#### Visual options (theme.toml)

These options live in the theme file referenced by `[base].theme`.

**Font**

| Old key           | New section | New key      | Old default | New default |
| ----------------- | ----------- | ------------ | ----------- | ----------- |
| `font`            | `[font]`    | `name`       | `"Sans"`    | `"Sans"`    |
| `font-size`       | `[font]`    | `size`       | `24`        | `24`        |
| `font-features`   | `[font]`    | `features`   | `""`        | `""`        |
| `font-variations` | `[font]`    | `variations` | `""`        | `""`        |
| `hint-font`       | `[font]`    | `hint`       | `true`      | `true`      |

**Window geometry and decoration**

| Old key            | New section | New key            | Old default | New default |
| ------------------ | ----------- | ------------------ | ----------- | ----------- |
| `width`            | `[window]`  | `width`            | `1280`      | `1280`      |
| `height`           | `[window]`  | `height`           | `720`       | `720`       |
| `anchor`           | `[window]`  | `anchor`           | `center`    | `center`    |
| `margin-top`       | `[window]`  | `margin_top`       | `0`         | `0`         |
| `margin-bottom`    | `[window]`  | `margin_bottom`    | `0`         | `0`         |
| `margin-left`      | `[window]`  | `margin_left`      | `0`         | `0`         |
| `margin-right`     | `[window]`  | `margin_right`     | `0`         | `0`         |
| `background-color` | `[window]`  | `background_color` | `#1b1d1eff` | `#1b1d1eff` |
| `border-width`     | `[window]`  | `border_width`     | `12`        | `12`        |
| `border-color`     | `[window]`  | `border_color`     | `#f92672ff` | `#f92672ff` |
| `outline-width`    | `[window]`  | `outline_width`    | `4`         | `4`         |
| `outline-color`    | `[window]`  | `outline_color`    | `#080800ff` | `#080800ff` |
| `corner-radius`    | `[window]`  | `corner_radius`    | `0`         | `0`         |
| `padding-top`      | `[window]`  | `padding_top`      | `8`         | `8`         |
| `padding-bottom`   | `[window]`  | `padding_bottom`   | `8`         | `8`         |
| `padding-left`     | `[window]`  | `padding_left`     | `8`         | `8`         |
| `padding-right`    | `[window]`  | `padding_right`    | `8`         | `8`         |
| `clip-to-padding`  | `[window]`  | `clip_to_padding`  | `true`      | `true`      |
| `scale`            | `[window]`  | `scale`            | `true`      | `true`      |

**Text colors**

| Old key                 | New section | New key                 | Old default             | New default     |
| ----------------------- | ----------- | ----------------------- | ----------------------- | --------------- |
| `text-color`            | `[text]`    | `color`                 | `#ffffffff`             | `#ffffffff`     |
| `prompt-color`          | `[text]`    | `prompt_color`          | _(inherits text-color)_ | none (inherits) |
| `input-color`           | `[text]`    | `input-color`           | _(inherits text-color)_ | none (inherits) |
| `default-result-color`  | `[text]`    | `match_color`           | _(inherits text-color)_ | none (inherits) |
| `selection-color`       | `[text]`    | `selection_color`       | `#f92672ff`             | `#f92672ff`     |
| `selection-match-color` | `[text]`    | `selection_match_color` | `#00000000`             | `#00000000`     |

**Prompt**

| Old key          | New section | New key   | Old default | New default |
| ---------------- | ----------- | --------- | ----------- | ----------- |
| `prompt-text`    | `[prompt]`  | `text`    | `"run: "`   | `"run: "`   |
| `prompt-padding` | `[prompt]`  | `padding` | `0`         | `0`         |

**Results**

| Old key          | New section | New key   | Old default | New default  | Notes                                                      |
| ---------------- | ----------- | --------- | ----------- | ------------ | ---------------------------------------------------------- |
| `num-results`    | `[results]` | `count`   | `0`         | `0`          |                                                            |
| `result-spacing` | `[results]` | `spacing` | `0`         | `0`          |                                                            |
| `horizontal`     | `[results]` | `mode`    | `false`     | `"vertical"` | set `mode = "horizontal"` to replicate `horizontal = true` |

**Cursor (system pointer)**

| Old key       | New section | New key | Old default | New default |
| ------------- | ----------- | ------- | ----------- | ----------- |
| `hide-cursor` | `[cursor]`  | `hide`  | `false`     | `false`     |

**Input and text cursor**

| Old key                     | New section | New key                | Old default | New default |
| --------------------------- | ----------- | ---------------------- | ----------- | ----------- |
| `text-cursor`               | `[input]`   | `cursor`               | `false`     | `false`     |
| `text-cursor-style`         | `[input]`   | `cursor_style`         | `bar`       | `bar`       |
| `text-cursor-color`         | `[input]`   | `cursor_color`         | `#ffffffff` | `#ffffffff` |
| `text-cursor-background`    | `[input]`   | `cursor_background`    | `#000000ff` | `#000000ff` |
| `text-cursor-corner-radius` | `[input]`   | `cursor_corner_radius` | `0`         | `0`         |
| `text-cursor-thickness`     | `[input]`   | `cursor_thickness`     | `2`         | `2`         |
| `hide-input`                | `[input]`   | `hide`                 | `false`     | `false`     |
| `hidden-character`          | `[input]`   | `hidden_character`     | `"*"`       | `"*"`       |

#### Removed CLI flags

These command-line flags no longer exist. Scripts and shell aliases using them must be updated.

| Old flag(s)                               | Replacement / notes                     |
| ----------------------------------------- | --------------------------------------- |
| `--drun`                                  | `--mode drun`                           |
| `--run`                                   | `--mode run`                            |
| `--include <file>`                        | removed; use a single `config.toml`     |
| `--anchor`, `--width`, `--height`, …      | moved to theme file; no CLI override    |
| `--background-color`, `--border-color`, … | moved to theme file; no CLI override    |
| `--font`, `--font-size`, …                | moved to theme file; no CLI override    |
| `--padding-*`, `--margin-*`, …            | moved to theme file; no CLI override    |
| `--num-results`, `--result-spacing`, …    | moved to theme file; no CLI override    |
| `--require-match`, `--ascii-input`        | config file (`[matching]` section) only |
| `--history-file`                          | config file (`[history].path`) only     |
| `--print-index`                           | stdin mode removed                      |

#### Removed options

These options have no equivalent in 1.0.0 and are silently ignored if present.

| Old key                                     | Reason                                                                |
| ------------------------------------------- | --------------------------------------------------------------------- |
| `exclusive-zone`                            | Always `-1` (ignore exclusive zones).                                 |
| `auto-accept-single`                        | Removed; always requires explicit selection.                          |
| `print-index`                               | Stdin mode removed.                                                   |
| `drun-launch`                               | Always launches in drun mode; `drun-launch = false` behavior is gone. |
| `physical-keybindings`                      | Always enabled.                                                       |
| `late-keyboard-init`                        | Removed (performance knob not needed).                                |
| `multi-instance`                            | Always single-instance (lock file always active).                     |
| `min-input-width`                           | Removed.                                                              |
| `include`                                   | Config inclusion removed; use a single file.                          |
| `placeholder-text`                          | Placeholder text not supported.                                       |
| `placeholder-color`                         | Placeholder theming not supported.                                    |
| `placeholder-background`                    | Placeholder theming not supported.                                    |
| `placeholder-background-padding`            | Placeholder theming not supported.                                    |
| `placeholder-background-corner-radius`      | Placeholder theming not supported.                                    |
| `prompt-background`                         | Per-element backgrounds not supported.                                |
| `prompt-background-padding`                 | Per-element backgrounds not supported.                                |
| `prompt-background-corner-radius`           | Per-element backgrounds not supported.                                |
| `input-background`                          | Per-element backgrounds not supported.                                |
| `input-background-padding`                  | Per-element backgrounds not supported.                                |
| `input-background-corner-radius`            | Per-element backgrounds not supported.                                |
| `default-result-background`                 | Per-element backgrounds not supported.                                |
| `default-result-background-padding`         | Per-element backgrounds not supported.                                |
| `default-result-background-corner-radius`   | Per-element backgrounds not supported.                                |
| `alternate-result-color`                    | Alternate rows use `match_color`; no separate color.                  |
| `alternate-result-background`               | Per-element backgrounds not supported.                                |
| `alternate-result-background-padding`       | Per-element backgrounds not supported.                                |
| `alternate-result-background-corner-radius` | Per-element backgrounds not supported.                                |
| `selection-background`                      | Per-element backgrounds not supported.                                |
| `selection-background-padding`              | Per-element backgrounds not supported.                                |
| `selection-background-corner-radius`        | Per-element backgrounds not supported.                                |

## [0.10.0] - 2026-04-17

Targets behavioral parity with upstream [tofi `0.9.1`](https://github.com/philj56/tofi).

### Known differences from upstream

- Single binary only: use `tofi --drun` / `tofi --run` instead of `tofi-drun` / `tofi-run` symlinks.
- `tofi-run` uses direct PATH scanning rather than `compgen`. Results are equivalent.
- Pixel-identical rendering is not guaranteed across hardware/drivers (documented non-goal).
