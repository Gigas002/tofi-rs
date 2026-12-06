# Plan: the layered architecture

## Goal

Bring tofi-rs onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing anything a user sees: the same launcher pixel for
pixel at every size, scale and theme, the same keys doing the same things, the same
output on stdout, the same config, theme, flags and exit codes. Done when §0 lists no
pending item and `scripts/gates.sh`, with the `crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md)):

- `tofi-rs-gui-ui` draws from plain values: the look (fonts, colours, paddings, the
  text and cursor themes) and what to show (the prompt, the input or its placeholder,
  the cursor, the results on screen and the selected one). It owns the canvas over a
  buffer, the text layout and painting (Cairo, Pango) and the colours.
- `tofi-rs-wayland` owns the connection: the outputs, the layer surface, its scale and
  buffers, the keyboard (keymap, modifiers, repeat) and the clipboard, and gives the
  frontend keys as plain events. It knows nothing of entries or results.
- libtofi-rs keeps the domain: dmenu and drun entries, matching, the string table,
  Unicode, the input's editing and the key bindings (both pure), and the single-instance
  lock (a file lock, not Wayland).
- tofi's loop takes its ports: the platform (events in, a frame out) and the clock (key
  repeat). Its one screen, the launcher, holds the input, cursor, results, selection and
  paging; the view model gives the design system what to show, and the view paints it.

## Interface

Unchanged: [README.md](../README.md), the config and theme (`examples/`), stdout and the
exit codes. Logs keep their messages; their targets name the new crates.

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libtofi-rs | `dmenu/`, `drun/`, `matching/`, `string_table/`, `unicode/` | Entries and matching |
| libtofi-rs | `input/`, `lock/` | Editing the input, the key bindings; the single-instance lock |
| tofi-rs-gui-ui | `tokens/` | Colours, the look (fonts, paddings, text and cursor themes) |
| tofi-rs-gui-ui | `canvas/`, `atoms/` | The canvas over a buffer; the frame (background, border, outline) and its clip |
| tofi-rs-gui-ui | `molecules/` | The launcher painted: prompt, input, cursor, results (text layout with Pango) |
| tofi-rs-wayland | `lib` | Outputs, the layer surface, scale, buffers; keys and paste as events |
| tofi-rs | `ui/` | The loop over its ports |
| tofi-rs | `screens/launcher/` | State (input, cursor, results, selection, paging); `keys/`; `view_model/`; `view/` |
| tofi-rs | `app/` | Start-up (outputs, sizes, entries for the mode, history), the real ports, submitting |

**Crate rules**: [CRATES.md](CRATES.md) as agreed, except that the lock stays in
libtofi-rs.

**Screens**: one, the launcher.

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The renderer's move changes the launcher | tofi in a headless sway: a screenshot after each key of 9 scripted sessions (dmenu at scales 1 and 2, the example themes horizontal and centred, hidden input, `scale = false`, Unicode, drun), 105 frames with their stdout and exit codes, before and after | Nothing ships until identical |
| The loop's move changes what is shown or printed | The same 105 frames, stdouts and exit codes; the live tests | Same |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (85b7500).
- [x] 1.2 Workspace lints; public items documented; module folders; crate READMEs (5d042be).
- [x] 1.3 `tofi-rs-gui-ui`: the canvas, text and the launcher's painting on plain values (fa86dd9).
      Done when the drawn entries are identical.
- [x] 1.4 `tofi-rs-wayland`: the connection, surface, buffers, keyboard and clipboard,
      with keys as events. Done when the live screens and outputs are identical (ace5d01).
- [x] 1.5 tofi: the loop with its ports, `screens/launcher` as state + view model + view,
      the start-up. Done when the live screens and outputs are identical.
- [x] 1.6 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 85b7500: lockfile only; every direct dependency was on its latest major.
- 1.2 5d042be: workspace lints (`unsafe_code` denied, allowed where Cairo draws into the
  shared-memory buffer and where it is mapped, and in tests that set the environment);
  every public item documented; `error` in a folder with its tests; crate READMEs.
- 1.3 fa86dd9: `tofi-rs-gui-ui` (tokens: colour and look; canvas; atoms: frame and clip;
  molecules: the launcher drawn from a `Frame`), its own `renderer` feature so the minimal
  build still has no Cairo. libtofi's `Entry` keeps only the state. The entry drawn into
  memory for 22 looks (scales 1, 1.5, 1.75, 2; horizontal; cursor styles; text themes with
  backgrounds and padding; hidden input; placeholder; font features), 16 states each:
  704 frames and result counts identical before and after; the 105 live frames identical.
- 1.4 ace5d01: `tofi-rs-wayland` (state with the protocol handlers, output, surface, shm, scale,
  keyboard, evdev, clipboard); key presses and paste text are queued as `Event`s, applied by
  tofi's `app/launch` (the old key handling, now with 8 tests), which also holds the entry,
  the drun entries and the flags. libtofi-rs is headless (no Wayland, no Cairo). A live
  test for Ctrl+V pasting (wl-copy), passing before and after, failing with the paste
  disabled. Render goldens (704) and live goldens (105) identical.
- 1.5 4b0603d: `screens/launcher` (state with the filter and the choice; `keys/`; `view_model/`;
  `view/` with the `Painter` port), `ui` (the loop over the `Platform` port), `testing`
  (a scripted platform, a recording painter); `app` split into `entries/`, `look/`,
  `platform/`, `painter/`, `submit/`; `main` slim; start-up failures end with a message and
  exit code 1 instead of a panic; the query filter moved to `libtofi_rs::matching::filter`;
  `wayland` implies `renderer`. New tests: ui 6, screen 6, view 1, view model 1, entries 2,
  error 2. Render (704) and live (105) goldens identical.
- 1.6: `scripts/` from the template (gates.sh, check_crates.py, stress.sh, coverage.sh,
  measure.py); the crates job in CI; release binaries stripped; §0's Migration pending
  emptied; AGENTS.md's commands.
