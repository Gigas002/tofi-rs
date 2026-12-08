# The crates

Every crate of tofi-rs, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first. The
template's `scripts/check_crates.py` (the `crates` gate) checks every manifest against the
table and the diagram below. The layers and why they exist are in
[ARCHITECTURE.md](ARCHITECTURE.md) §1 and §14; how they map onto this repository, its §0.

The crates sit at the repository root, each in the folder of its name, not in
`crates/`.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        tofi_rs[tofi-rs]
    end
    subgraph l1 [Renderers: one toolkit each]
        tofi_rs_gui_cairo[tofi-rs-gui-cairo]
        tofi_rs_gui_vello[tofi-rs-gui-vello]
    end
    subgraph l2 [Design system: tokens and contract]
        tofi_rs_gui_ui[tofi-rs-gui-ui]
    end
    subgraph l3 [Platform: the Wayland connection]
        tofi_rs_wayland[tofi-rs-wayland]
    end
    subgraph l4 [Domain and use cases]
        libtofi_rs[libtofi-rs]
    end

    tofi_rs --> libtofi_rs
    tofi_rs --> tofi_rs_wayland
    tofi_rs --> tofi_rs_gui_ui
    tofi_rs --> tofi_rs_gui_cairo
    tofi_rs --> tofi_rs_gui_vello
    tofi_rs_gui_cairo --> tofi_rs_gui_ui
    tofi_rs_gui_vello --> tofi_rs_gui_ui
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `libtofi-rs` |  |  |  |
| `tofi-rs-wayland` |  |  | `wayland-client`, `wayland-protocols`, `wayland-protocols-wlr`, `xkbcommon` |
| `tofi-rs-gui-ui` |  |  |  |
| `tofi-rs-gui-cairo` | `tofi-rs-gui-ui` |  | `cairo-rs`, `pango`, `pangocairo` |
| `tofi-rs-gui-vello` | `tofi-rs-gui-ui` |  | `parley`, `vello_cpu` |
| `tofi-rs` | `libtofi-rs`, `tofi-rs-gui-ui`, `tofi-rs-gui-cairo`, `tofi-rs-gui-vello`, `tofi-rs-wayland` | `wayland-client`, `xkbcommon` | `clap`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  display protocol, a command line, a file format or a backend. Each may appear only in the
  crates that list it; every other library is free to use by the rules of ARCHITECTURE.md
  §10. The restricted libraries:
  <!-- restricted:begin -->
  `cairo-rs`, `clap`, `crossterm`, `dirs`, `pango`, `pangocairo`, `parley`, `ratatui`, `serde_json`, `toml`, `tracing-subscriber`, `vello_cpu`, `wayland-client`, `wayland-protocols`, `wayland-protocols-wlr`, `xkbcommon`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Crate | Layer | Owns | Never |
| ----- | ----- | ---- | ----- |
| `libtofi-rs` | Domain and use cases | Entries from dmenu input and desktop files (drun), matching, the string table, Unicode handling, editing the input, the single-instance lock; headless | Wayland, drawing |
| `tofi-rs-wayland` | Platform (Wayland) | The Wayland connection: layer-shell surface, shared-memory buffers, scaling, keyboard input as plain events | matching, the look |
| `tofi-rs-gui-ui` | Design system (tokens & contract) | The look (`tokens`: colours, fonts, spacing, resolved themes), backend-neutral `Frame`, `Clip`, frame clip geometry, match-highlight lookup, and `Error`; zero rendering dependencies | domain types, Wayland, rendering libraries |
| `tofi-rs-gui-cairo` | Renderer (Cairo + Pango) | Double-buffered Cairo canvas, frame painting and clipping, and Pango text layout/painting for the launcher | domain types, the Wayland connection |
| `tofi-rs-gui-vello` | Renderer (`vello_cpu` + Parley) | Pure-Rust double-buffered `vello_cpu` canvas, frame painting and clipping, and Parley text layout/painting for the launcher | domain types, the Wayland connection |
| `tofi-rs` | Frontend | The binary: cli, config, settings, logger, history, the loop, the launcher's screen (state, view model, view) | matching rules, protocol code |

**Headless first**: everything tofi-rs does runs without a UI, so every frontend and the
tests share it and behave the same; a frontend only reads input and draws.
