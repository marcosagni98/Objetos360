# rast3d

[![Version](https://img.shields.io/github/v/release/marcosagni98/rast3d?label=version&color=brightgreen)](https://github.com/marcosagni98/rast3d/releases)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![CI](https://github.com/marcosagni98/rast3d/actions/workflows/ci.yml/badge.svg)](https://github.com/marcosagni98/rast3d/actions/workflows/ci.yml)
[![Release](https://github.com/marcosagni98/rast3d/actions/workflows/release.yml/badge.svg)](https://github.com/marcosagni98/rast3d/actions/workflows/release.yml)
[![Rust](https://img.shields.io/badge/rust-edition%202024-orange)](https://www.rust-lang.org/)
[![Dependencies](https://img.shields.io/badge/dependencies-0-blue)](#features)

Zero-dependency 3D CPU rasterizer written in Rust. Renders interactive 360-degree turntable animations of Wavefront OBJ/MTL models directly in the terminal and exports static frames to PNG, SVG, and Wavefront OBJ/MTL.

## Features

- **Zero external dependencies**: Built exclusively with the Rust standard library (`std`), including the 3D software rasterizer, OBJ/MTL parser/exporter, and PNG encoder.
- **Multiple rendering styles**:
  - `ascii` — Shaded ASCII characters with optional ANSI truecolor and monospace SVG export.
  - `solid` — Clean shaded RGB surfaces in the terminal (`--solid`) and RGBA PNG export.
  - `weights` — Neural weight-matrix tile view (`00..99`) with customizable color palettes (`--weights`).
- **Built-in and custom 3D models**: Ships with five embedded Wavefront OBJ/MTL models (including procedural part animations such as rotating windmill sails and fluttering pennants) and supports loading any external `.obj` + `.mtl` file.
- **Static exports**: Export snapshots at any rotation angle and resolution to PNG (`--export-png`), SVG (`--export-svg` / `--svg`), or Wavefront OBJ/MTL (`--export-obj`), with optional transparent backgrounds (`--transparent`).

## Installation

### Precompiled Binaries

Download the latest precompiled binary for Windows, Linux, or macOS from the [Releases](https://github.com/marcosagni98/rast3d/releases) page. No Rust installation is required.

### Building from Source

Requires the Rust toolchain (Edition 2024, `cargo` and `rustc`) and a terminal with ANSI/UTF-8 support (24-bit truecolor recommended).

```bash
cargo build --release
```

The compiled binary will be located at `target/release/rast3d` (`target\release\rast3d.exe` on Windows).

## Usage

Run the default interactive 360-degree animation:

```bash
cargo run --release
```

List all registered models, render styles, palettes, and CLI options:

```bash
cargo run --release -- --list
```

### Examples

Render a specific built-in model with a render style and palette:

```bash
# Rotating La Mancha windmill in solid RGB mode
cargo run --release -- --model molino --solid

# Don Quijote in neural weight-matrix mode with the cobalt palette
cargo run --release -- --model quijote --weights --palette cobalt

# Monochrome ASCII mode at 30 FPS
cargo run --release -- --model cervantes --ascii --fps 30
```

Load an external Wavefront `.obj` mesh (companion `.mtl` is loaded automatically if referenced):

```bash
cargo run --release -- --obj path/to/model.obj --solid
```

Export static snapshots:

```bash
# Export a 640x640 transparent PNG at 35 degrees
cargo run --release -- --model cervantes --snapshot 35 --size 640x640 --transparent --export-png cervantes.png

# Export an ASCII art SVG
cargo run --release -- --model cervantes --style ascii --snapshot 25 --size 110x46 --export-svg cervantes_ascii.svg

# Export an SVG in weight-matrix style
cargo run --release -- --model duo --weights --palette thermal --snapshot 25 --export-svg duo_weights.svg

# Export a built-in model to Wavefront OBJ + MTL
cargo run --release -- --model molino --export-obj exported_molino.obj
```

## Built-in Models

| ID | Aliases | Description | Animated Part |
| --- | --- | --- | --- |
| `cervantes` | `busto`, `bust` | Miguel de Cervantes bust | None |
| `molino` | `windmill`, `molinos` | La Mancha windmill | Rotating sails |
| `quijote` | `donquijote`, `don_quijote`, `caballero` | Don Quijote de La Mancha | Fluttering pennant |
| `sancho` | `sanchopanza`, `sancho_panza`, `escudero` | Sancho Panza | None |
| `duo` | `juntos`, `cabalgata`, `quijote_sancho`, `rucio`, `burro` | Don Quijote and Sancho Panza | Fluttering pennant |

## CLI Reference

| Flag | Description |
| --- | --- |
| `-m, --model <id\|file.obj>` | Select a built-in model or `.obj` file (default: `cervantes`) |
| `--obj <file.obj>` | Load an external Wavefront OBJ/MTL mesh |
| `-l, --list` | Print available models, styles, palettes, and flags |
| `-s, --style <mode>` | Render mode: `ascii` (default), `solid`, or `weights` |
| `--solid` / `--weights` | Shorthand for `--style solid` / `--style weights` |
| `-p, --palette <id>` | Color palette for `weights` mode: `thermal` (default), `cobalt` |
| `--color` / `--no-color` (`--ascii`) | Enable or disable ANSI color output |
| `--fps <1..120>` | Target interactive framerate (default: `24`) |
| `--speed <rad/s>` | Turntable rotation speed (default: `0.85`) |
| `--part-speed <f32>` | Secondary part animation speed (default: `1.15`) |
| `--scale <0.4..2.2>` | Override projection scale |
| `--tilt <deg>` | Override X-axis camera tilt in degrees |
| `--snapshot <deg>` | Render a single frame at the given Y-axis angle in degrees |
| `--size <WxH>` | Snapshot resolution in cells or pixels (16..2048) |
| `--export-png <file.png>` | Export snapshot as RGBA PNG |
| `--export-svg <file.svg>` | Export snapshot as SVG |
| `--svg` | Write SVG snapshot to stdout |
| `--transparent` | Use a transparent background for PNG/SVG exports |
| `--export-obj <file.obj>` | Export the selected model to Wavefront OBJ + MTL |

## Project Structure

```text
assets/          Embedded Wavefront .obj and .mtl 3D models
examples/        Sample ASCII, Solid RGB, and Weight-Matrix renders
src/
  main.rs        CLI argument parsing, interactive loop, and export pipeline
  math.rs        3D vector math and rotation primitives
  mesh.rs        Indexed triangle mesh and material representation
  model.rs       AsciiModel trait definition
  models.rs      Built-in model catalog and per-part procedural animations
  obj.rs         Wavefront OBJ/MTL loader and exporter
  png.rs         Zero-dependency RGBA PNG encoder
  platform.rs    Cross-platform terminal raw mode, sizing, and Ctrl+C handling
  palettes/      Color palettes (thermal, cobalt) and 256-entry LUT
  render/        CPU rasterizer and presenters (ascii, solid, weights)
```

## Testing & Linting

Run unit tests:

```bash
cargo test
```

Run the full quality gate (formatting, Clippy, tests, and Rustdoc):

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1
```

## Contributing

Contributions, bug reports, and feature requests are welcome via [GitHub Issues](https://github.com/marcosagni98/rast3d/issues) and Pull Requests.

1. Fork the repository and create a branch from `main` (`feat/...`, `fix/...`, `refactor/...`, or `docs/...`). Direct pushes to `main` are disabled.
2. Keep the project **zero-dependency** (`std` only) and follow the existing Rust Edition 2024 code style (English identifiers and `///` Rustdoc summaries).
3. Add or update unit tests covering your changes.
4. Run the local quality gate before opening a Pull Request:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test --locked
   RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
   ```

   On Windows, you can run all checks in one step with `powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1`.
5. Use [Conventional Commits](https://www.conventionalcommits.org/) (e.g., `feat(render): ...`, `fix(obj): ...`, `docs(readme): ...`) and open a Pull Request targeting `main`.

## License

Licensed under the [MIT License](LICENSE).

## Gallery

### ASCII Renders (SVG)

| Cervantes (TrueColor ASCII) | Cervantes (Monochrome ASCII) |
| :---: | :---: |
| ![Cervantes ASCII](examples/cervantes_ascii.svg) | ![Cervantes Monochrome ASCII](examples/cervantes_ascii_mono.svg) |

| Molino de La Mancha (ASCII) | Don Quijote (ASCII) |
| :---: | :---: |
| ![Molino ASCII](examples/molino_ascii.svg) | ![Quijote ASCII](examples/quijote_ascii.svg) |

### Solid RGB Renders (PNG)

| Cervantes | Molino de La Mancha | Don Quijote |
| :---: | :---: | :---: |
| ![Cervantes Solid](examples/cervantes_solid.png) | ![Molino Solid](examples/molino_solid.png) | ![Quijote Solid](examples/quijote_solid.png) |

| Sancho Panza | Don Quijote & Sancho (Duo) |
| :---: | :---: |
| ![Sancho Solid](examples/sancho_solid.png) | ![Duo Solid](examples/duo_solid.png) |

### Weight-Matrix Renders (SVG)

| Cervantes (Thermal) | Molino (Cobalt) | Don Quijote & Sancho (Thermal) |
| :---: | :---: | :---: |
| ![Cervantes Thermal Weights](examples/cervantes_weights_thermal.svg) | ![Molino Cobalt Weights](examples/molino_weights_cobalt.svg) | ![Duo Thermal Weights](examples/duo_weights_thermal.svg) |
