# tofi-rs-gui-ui

tofi-rs's design system tokens and renderer contract: the launcher's look, frame payload,
clip geometry, match highlighting, and error types. It has zero rendering dependencies and
knows no domain types and no Wayland: renderer crates (`tofi-rs-gui-cairo`,
`tofi-rs-gui-vello`) depend on it to draw the plain values it defines.

May depend on: no workspace crate; no restricted libraries
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `tokens` | `Color` (`#RGB[A]`, `#RRGGBB[AA]`) and `Look`: fonts, colours, spacing, text and cursor themes, resolved themes |
| `layout` | Backend-neutral `Frame`, `Clip`, `ClipGeometry` / `clip_geometry`, and `find_match_position` |
| `error` | `Error`: what drawing or colour parsing can fail with |
