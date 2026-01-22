# quasi-crystals (Rust)

Rust port of https://github.com/leap71/LEAP71_QuasiCrystals.

This crate provides building blocks for generating aperiodic tilings (Penrose patterns)
and 3D quasi-crystals on top of the existing `shapekernel` + `picogk` crates.

## Demo tasks

Viewer demos are wired into `picogk-demo`:

```bash
cd PicoGK
cargo run -p picogk-demo -- list

# Aperiodic tiling (Penrose)
cargo run -p picogk-demo -- penrose_pattern_showcase --keep-open

# Quasi-tiles + quasi-crystals
cargo run -p picogk-demo -- introduce_quasi_tiles --keep-open
cargo run -p picogk-demo -- crystal_from_face --keep-open
cargo run -p picogk-demo -- crystal_from_tile --keep-open
cargo run -p picogk-demo -- wireframe_from_crystal --keep-open
```

Notes:
- The task implementations are in `PicoGK/crates/demo/src/quasi_crystal_examples.rs` and kept CC0-licensed,
  matching the upstream examples' licensing intent.
- Remove `--keep-open` to auto-close the viewer. You can control the wait time via `SHAPE_KERNEL_VIEWER_WAIT_SECS`.

## Crate examples

If you prefer running examples directly from this crate (also CC0-licensed), use:

```bash
cd PicoGK
cargo run -p quasi-crystals --example penrose_pattern_showcase -- --keep-open
cargo run -p quasi-crystals --example introduce_quasi_tiles -- --keep-open
cargo run -p quasi-crystals --example crystal_from_face -- --keep-open
cargo run -p quasi-crystals --example crystal_from_tile -- --keep-open
cargo run -p quasi-crystals --example wireframe_from_crystal -- --keep-open
```
