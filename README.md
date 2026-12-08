# tofi-rs

A Rust fork of [tofi](https://github.com/philj56/tofi).

## Building

**System dependencies** (development headers required at compile time):

| Library                    | Debian/Ubuntu package | Arch package   |
| -------------------------- | --------------------- | -------------- |
| Wayland client             | `libwayland-dev`      | `wayland`      |
| Cairo (`cairo` feature)    | `libcairo2-dev`       | `cairo`        |
| Pango (`cairo` feature)    | `libpango1.0-dev`     | `pango`        |
| HarfBuzz (`cairo` feature) | `libharfbuzz-dev`     | `harfbuzz`     |
| Fontconfig (`vello` feature) | `libfontconfig-dev` | `fontconfig`   |
| xkbcommon                  | `libxkbcommon-dev`    | `libxkbcommon` |
| pkg-config                 | `pkg-config`          | `pkgconf`      |

### Optional features

- **Clipboard paste (`clipboard`)**: opt-in; add `--features clipboard` to enable Ctrl+V paste support.
- **Alternative pure-Rust renderer (`vello`)**: uses `vello_cpu` + Parley instead of Cairo + Pango.
  - Build with both backends and switch at runtime via `--renderer vello` or `[base].renderer = "vello"` (defaults to `cairo`):
    ```sh
    cargo build --release --features vello
    tofi --renderer vello
    ```
  - Build without Cairo, Pango, or HarfBuzz system libraries at all:
    ```sh
    cargo build --release --no-default-features --features wayland,vello,history,logging
    ```

**Note on binary name:** the installed binary is named `tofi`, the same as the upstream C program. Installing both will cause a PATH conflict — ensure only one is on your `PATH` at a time, or install one under a distinct prefix.

## Migrating from C tofi

See [CHANGELOG.md](CHANGELOG.md) for known differences and migration notes per release.

If something behaves differently from upstream, please [open an issue](https://github.com/Gigas002/tofi-rs/issues) with the compositor name, scale factor, and a minimal config to reproduce.

## Configuration

tofi reads its settings from two separate TOML files:

| File                                | Purpose                                          |
| ----------------------------------- | ------------------------------------------------ |
| `~/.config/tofi/config.toml`        | Behavioral settings (matching, history, output)  |
| `~/.config/tofi/themes/<name>.toml` | Visual settings (colors, fonts, window geometry) |

The theme file is referenced by the `[base].theme` key in the config, or overridden on the command line with `--theme <path>`.

Mistakes in either file (unknown keys, invalid values, invalid TOML) are logged to stderr, like all of tofi's messages; stdout only ever carries the selection. Run `tofi --log-level debug` to see more. Annotated examples are in [`examples/`](examples/).
