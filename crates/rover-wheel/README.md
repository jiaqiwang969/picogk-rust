# rover-wheel (Rust port)

Rust port of the upstream C# demo `LEAP71_RoverWheel`.

## Prerequisites
- Local native runtime built at `PicoGK/crates/PicoGKRuntime/Dist` (macOS: `picogk.*.dylib`).

## Run (headless)
Generate an STL without opening the Viewer:

```bash
cd /Users/jqwang/166-leap71/rust-移植/PicoGK
cargo run -p rover-wheel -- --no-viewer --fast --variant 2 --voxel-size 5.0
```

Output (default):
- `PicoGK/output/rover-wheel/RoverWheel_02.stl`

Random wheel:

```bash
cd /Users/jqwang/166-leap71/rust-移植/PicoGK
cargo run -p rover-wheel -- --no-viewer --fast --random --seed 0 --voxel-size 5.0
```

Output:
- `PicoGK/output/rover-wheel/RandomRoverWheel_0.stl`

## Run (Viewer)
Open the Viewer, preview the result, write STL, and take a screenshot:

```bash
cd /Users/jqwang/166-leap71/rust-移植/PicoGK
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p rover-wheel -- --fast --variant 2 --voxel-size 5.0
```

Outputs (default):
- `PicoGK/output/rover-wheel/RoverWheel_02.stl`
- `PicoGK/output/rover-wheel/RoverWheel_02_Final.tga`
- `PicoGK/output/rover-wheel/viewer/rover_wheel.log`

