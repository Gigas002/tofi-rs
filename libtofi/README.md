# libtofi-rs

tofi-rs's library: what the launcher shows and how it matches, without a window. The
`tofi` binary builds on it; for now it also holds the Wayland connection, which moves to
its own crate (`docs/PLAN.md`). Drawing is `tofi-rs-gui-ui`'s.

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
| `scale` | Fractional-scale arithmetic |
| `entry` | The launcher's state: input, cursor, results, selection and paging |
| `wayland`, `shm` | The connection, the surface and its buffers (feature `wayland`) |
| `error` | `Error`: what the library can fail with |
