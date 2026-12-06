# tofi-rs-gui-ui

tofi-rs's design system: the launcher's look and how it is drawn, with Cairo and Pango, on
a canvas over memory it is given. It knows no domain types and no Wayland: it draws the
plain values it is told.

May depend on: no workspace crate; restricted libraries: `cairo-rs`, `pango`, `pangocairo`
([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `tokens` | `Color` (`#RGB[A]`, `#RRGGBB[AA]`) and the `Look`: fonts, colours, spacing, text and cursor themes |
| `canvas` | Two ARGB32 frames over the caller's memory, drawn in turn, in logical pixels |
| `atoms` | The frame: background, border and outline with rounded corners, and the clip inside |
| `molecules` | The launcher: prompt, input or placeholder, cursor, results, the selection |
| `error` | `Error`: what drawing can fail with |

Feature `renderer` (default): everything drawn. Without it only `tokens` and `error`
build, with no Cairo or Pango.
