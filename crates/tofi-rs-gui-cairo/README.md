# tofi-rs-gui-cairo

The default Cairo and Pango renderer for tofi-rs: draws the launcher from
`tofi-rs-gui-ui`'s `Look` and `Frame` onto a double-buffered ARGB32 canvas over memory the
caller gives it. It knows no domain types and no Wayland.

May depend on: `tofi-rs-gui-ui`; restricted libraries: `cairo-rs`, `pango`, `pangocairo`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `canvas` | Two ARGB32 Cairo frames over the caller's memory, drawn in turn, in logical pixels |
| `atoms` | The frame: background, border and outline with rounded corners, and the clip inside |
| `molecules` | The launcher: prompt, input or placeholder, cursor, results, and selection highlight via Pango |
