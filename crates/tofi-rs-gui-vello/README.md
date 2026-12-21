# tofi-rs-gui-vello

The pure-Rust `vello_cpu` and Parley renderer for tofi-rs: an opt-in alternative to
`tofi-rs-gui-cairo` with no Cairo, Pango, or HarfBuzz system C libraries. Draws the
launcher from `tofi-rs-gui-ui`'s `Look` and `Frame` onto a double-buffered ARGB8888
canvas over caller-owned memory. Knows no domain types and no Wayland.

May depend on: `tofi-rs-gui-ui`; restricted libraries: `parley`, `vello_cpu`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `canvas` | Two ARGB8888 frames over the caller's memory, rasterized by `vello_cpu` in logical pixels |
| `atoms` | The frame: background, border, outline with rounded corners, and the clip inside |
| `molecules` | The launcher: prompt, input or placeholder, cursor, results, and selection highlight via Parley |
