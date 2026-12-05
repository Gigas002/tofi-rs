# libtofi-rs

tofi-rs's library: what the launcher shows and how it matches, without a window. The
`tofi` binary builds on it; for now it also holds the Wayland connection and the drawing,
which move to their own crates (`docs/PLAN.md`).

May depend on: no workspace crate ([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `dmenu` | Entries from standard input |
| `drun` | Desktop entries: finding, parsing, caching, and their `Exec` lines |
| `matching` | Fuzzy, prefix and plain matching, and their scores |
| `string_table` | Entries with their search and history scores |
| `unicode` | Normalization and case folding |
| `input` | Editing the input, and which key does what |
| `lock` | The single-instance lock |
| `color` | `#RRGGBB[AA]` colours |
| `scale` | Fractional-scale arithmetic |
| `entry`, `renderer` | Drawing the launcher (feature `renderer`) |
| `wayland`, `shm` | The connection, the surface and its buffers (feature `wayland`) |
| `error` | `Error`: what the library can fail with |
