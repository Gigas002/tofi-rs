# tofi-rs-wayland

tofi-rs's platform: the Wayland connection. It binds the globals, creates the layer
surface and its shared-memory buffers at the output's scale, tracks the keyboard (keymap,
modifiers, repeat) and the clipboard, and queues key presses and pasted text as plain
`Event`s for the frontend. It knows nothing of entries, results or the look.

May depend on: no workspace crate; restricted libraries: `wayland-client`,
`wayland-protocols`, `wayland-protocols-wlr`, `xkbcommon`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `state` | `WaylandState`, `connect`, the protocol handlers, `Event` and `press` |
| `output` | The outputs: name, mode, scale, transform, logical size |
| `surface` | The layer surface, its size at the output's scale, and showing a frame |
| `shm` | The shared-memory pool: two frames, mapped |
| `scale` | Fractional-scale arithmetic (`wp_fractional_scale_v1`, scale × 120) |
| `keyboard` | The XKB keymap, modifiers and key repeat |
| `evdev` | The Linux key codes keys are reported with |
| `clipboard` | Paste (feature `clipboard`) |
| `error` | `Error`: what the connection can fail with |
