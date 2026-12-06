# tofi-rs

The `tofi` binary: a Wayland application launcher in dmenu, run and drun modes. How to use
it is in the [README](../README.md).

May depend on: `libtofi-rs`, `tofi-rs-gui-ui`, `tofi-rs-wayland`; restricted libraries:
`clap`, `toml`, `tracing-subscriber` ([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `config`, `theme` | `config.toml` and the theme file, and the mistakes in them |
| `settings` | What a run needs, resolved from the command line, the config and the theme |
| `logger` | Logging to stderr (feature `logging`) |
| `history` | What was picked before, to rank it first (feature `history`) |
| `completions` | Shell completions (feature `completions`) |
| `app` | The run: the surface, the entries for the mode, the loop, and submitting; `app/launch`: the launcher's state and what each key or paste does to it |
