# PicoGK Rust Monorepo - Project Overview

This repository is a Rust port of the LEAP71 PicoGK ecosystem, organized as a single Cargo
workspace. It contains:

- A vendored C++ runtime (OpenVDB + GLFW + Viewer) that gets built locally.
- A Rust FFI binding crate (`picogk`) that exposes the PicoGK API in Rust.
- Higher-level Rust ports (ShapeKernel, LatticeLibrary, QuasiCrystals).
- Two Rust application ports (HelixHeatX, RoverWheel).
- A tutorial/examples port crate (Coding for Engineers).

## Components, origins, and responsibilities

| Component | Path in this repo | Origin (upstream) | What it provides |
|----------|-------------------|-------------------|------------------|
| PicoGKRuntime (C++) | `crates/PicoGKRuntime/` | https://github.com/leap71/PicoGKRuntime | The native geometry runtime: sparse voxel storage and operations (OpenVDB), mesh/voxel conversions, boolean ops, filters/offsets, plus Viewer (GLFW/OpenGL). Build output is written to `crates/PicoGKRuntime/Dist/`. |
| picogk (Rust) | `crates/picogk/` | PicoGK public API (C#): https://github.com/leap71/PicoGK + PicoGKRuntime ABI | Safe-ish Rust API + FFI bindings to PicoGKRuntime: `Library`, `Voxels`, `Mesh`, `Lattice`, fields, IO (STL/VDB), Viewer wrappers. |
| shapekernel (Rust) | `crates/shapekernel/` | https://github.com/leap71/LEAP71_ShapeKernel | Parametric modeling on top of `picogk`: base shapes (cylinders/pipes/etc), frames, splines, modulations, implicit helpers, preview/export helpers. |
| lattice-library (Rust) | `crates/lattice-library/` | https://github.com/leap71/LEAP71_LatticeLibrary | Lattice generation algorithms (cell arrays, beam thickness fields, TPMS-like workflows) built on top of `shapekernel` + `picogk`. |
| quasi-crystals (Rust) | `crates/quasi-crystals/` | https://github.com/leap71/LEAP71_QuasiCrystals | Aperiodic tilings (Penrose) and quasi-crystal structures; provides algorithms and demo tasks (Viewer demos via `picogk-demo`). |
| coding4engineers (Rust) | `crates/coding4engineers/` | https://github.com/leap71/Coding4Engineers + https://picogk.org/coding-for-engineers/TOC.html | Chapter-by-chapter ports of the "Coding for Engineers" tutorial examples + local Chinese notes under `doc/tutorials/coding4engineers/zh/`. |
| helix-heatx (Rust app) | `crates/helix-heatx/` | https://github.com/leap71/LEAP71_HelixHeatX | Application port that generates a HelixHeatX geometry pipeline and exports STL (optional Viewer preview). |
| rover-wheel (Rust app) | `crates/rover-wheel/` | https://github.com/leap71/LEAP71_RoverWheel | Application port that generates rover wheel variants (preset + randomized) and exports STL (optional Viewer preview + screenshots). |
| picogk-demo (Rust) | `crates/demo/` | In-repo (aggregates ports/examples) | A single CLI that lists/runs ShapeKernel + LatticeLibrary + QuasiCrystals demo tasks, optionally with Viewer auto-close. |
| Viewer environment assets | `ViewerEnvironment/` | From PicoGK Viewer environment bundle | Default lights/environment zip used by Viewer demos. |

## How the pieces fit together (dependency graph)

At build/runtime:

```
PicoGKRuntime (C++, built locally)
  ^
  |  (FFI)
picogk (Rust bindings)
  ^
  +-------------------------+
  |                         |
shapekernel (Rust parametric modeling)    coding4engineers (tutorial ports)
  ^                         |
  +--------------------+    |
  |                    |    |
lattice-library     quasi-crystals        |
  ^                    ^                  |
  |                    |                  |
helix-heatx         picogk-demo           |
rover-wheel         (runs tasks)          |
```

Conceptually (layers):

- Runtime kernel: PicoGKRuntime (voxel-first geometry ops + Viewer).
- Rust API surface: `picogk` (ergonomic API, IO helpers, safety/locking).
- Geometry abstraction: `shapekernel` (engineer-friendly base shapes + coordinate frames).
- Algorithm libraries: `lattice-library`, `quasi-crystals` (domain algorithms).
- Applications: `helix-heatx`, `rover-wheel` (end-to-end parts that export STL).

## Local-build policy (no prebuilt native runtime)

- This repo expects you to build the native runtime from source:
  - Configure/build via CMake in `crates/PicoGKRuntime/`.
  - The runtime build copies headers and libraries into `crates/PicoGKRuntime/Dist/`.
- `crates/picogk/build.rs` prefers `crates/PicoGKRuntime/Dist` automatically and copies the
  runtime dylib next to Cargo-built binaries so examples/tests can run without extra env vars.

## Quick start (typical)

Build PicoGKRuntime (macOS/Windows):

```bash
cmake -S crates/PicoGKRuntime -B crates/PicoGKRuntime/build -DCMAKE_BUILD_TYPE=Release
cmake --build crates/PicoGKRuntime/build -j
```

Build/test everything:

```bash
cargo test --workspace
```

Run the two application ports (headless STL export):

```bash
cargo run -p helix-heatx -- --no-viewer --fast --voxel-size 2.0
cargo run -p rover-wheel -- --no-viewer --fast --variant 2 --voxel-size 5.0
```
