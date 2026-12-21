# tofi-rs

The `tofi` binary: a Wayland application launcher in dmenu, run and drun modes. How to use
it is in the [README](../../README.md).

May depend on: `tofi-rs-core`, `tofi-rs-gui-ui`, `tofi-rs-gui-cairo`, `tofi-rs-gui-vello`,
`tofi-rs-wayland`; restricted libraries: `clap`, `toml`, `tracing-subscriber`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `config`, `theme` | `config.toml` and the theme file, and the mistakes in them |
| `settings` | What a run needs, resolved from the command line, the config and the theme |
| `logger` | Logging to stderr (feature `logging`) |
| `history` | What was picked before, to rank it first (feature `history`) |
| `completions` | Shell completions (feature `completions`) |
| `error` | `RunError`: what ends a run with a message and exit code 1 |
| `screens/launcher` | The launcher's state; `keys/`: what each key or paste does; `view_model/`: the frame to draw; `view/`: drawing it through the `Painter` port |
| `ui` | The loop over the `Platform` port and the painter |
| `app` | The run: settings, the lock, the window, the entries for the mode (`entries/`), the look (`look/`), the real ports (`platform/`, `painter/`), carrying out the choice (`submit/`) |
| `testing` | Fakes for the ports, for tests |
