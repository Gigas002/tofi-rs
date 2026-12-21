# tofi-rs-core

tofi-rs's library: what the launcher shows and how it matches, without a window. The
`tofi` binary builds on it. The Wayland connection is `tofi-rs-wayland`'s, drawing
`tofi-rs-gui-ui`'s.

May depend on: no workspace crate ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `dmenu` | Entries from standard input |
| `drun` | Desktop entries: finding, parsing, caching, and their `Exec` lines |
| `matching` | Fuzzy, prefix and plain matching, and their scores |
| `string_table` | Entries with their search and history scores |
| `unicode` | Normalization and case folding |
| `input` | Editing the input, and which key does what |
| `lock` | The single-instance lock |
| `entry` | The launcher's state: input, cursor, results, selection and paging |
| `error` | `Error`: what the library can fail with |
