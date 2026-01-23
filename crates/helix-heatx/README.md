# helix-heatx (Rust port)

Rust port of the upstream C# demo `LEAP71_HelixHeatX`.

## Prerequisites
- Local native runtime built at `PicoGK/crates/PicoGKRuntime/Dist` (macOS: `picogk.*.dylib`).

## Run (headless)
Generate an STL without opening the Viewer:

```bash
cd /Users/jqwang/166-leap71/rust-移植/PicoGK
cargo run -p helix-heatx -- --no-viewer --fast --voxel-size 2.0
```

Output (default):
- `PicoGK/output/helix-heatx/HelixHeatX.stl`

## Run (Viewer)
Open the Viewer, preview the result, write STL, and take screenshots:

```bash
cd /Users/jqwang/166-leap71/rust-移植/PicoGK
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p helix-heatx -- --fast --voxel-size 2.0
```

Outputs (default):
- `PicoGK/output/helix-heatx/HelixHeatX.stl`
- `PicoGK/output/helix-heatx/viewer/helix_heatx.log`
- `PicoGK/output/helix-heatx/Screenshot_*.tga`

