# coding4engineers (Rust)

Rust ports of the *Coding for Engineers* tutorial examples.

Origins:
- Book / tutorial: https://picogk.org/coding-for-engineers/TOC.html
- Reference C# source code (local): `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers`
  (original repo: https://github.com/leap71/Coding4Engineers)

This crate ports the example code to Rust on top of this monorepo:
- `picogk` (FFI bindings to PicoGKRuntime)
- (later chapters) `shapekernel`, `lattice-library`, etc.

## Run examples

```bash
cd PicoGK

# Chapter 02: TeslaRoadster (basic state + Default; prints to stdout)
cargo run -p coding4engineers --example chapter_02_tesla_roadster

# Chapter 05: Inheritance (C#) -> trait + dyn dispatch (Rust)
cargo run -p coding4engineers --example chapter_05_inheritance

# Chapter 06: Interfaces (C#) -> trait composition (Rust)
cargo run -p coding4engineers --example chapter_06_interfaces

# Chapter 07: Composition / has-a relationships (Airplane/Wing/Engine)
cargo run -p coding4engineers --example chapter_07_composition

# Chapter 08: Random lattice + intersect with sphere (headless STL/VDB export)
cargo run -p coding4engineers --example chapter_08_random_lattice -- --no-viewer --voxel-size 0.5 --seed 1 --steps 100

# Chapter 10: Fixtures (headless STL export)
cargo run -p coding4engineers --example chapter_10_fixtures -- --no-viewer --voxel-size 0.5

# Chapter 11: Fixture Maker (headless STL export)
cargo run -p coding4engineers --example chapter_11_fixture_maker -- --no-viewer --voxel-size 0.5

# Chapter 12: Fixture Maker (tolerance + small-feature elimination; headless STL export)
cargo run -p coding4engineers --example chapter_12_fixture_maker -- --no-viewer --voxel-size 0.5

# Chapter 13: MakeBeams (lattice -> voxels -> pipe; headless STL export)
cargo run -p coding4engineers --example chapter_13_make_beams -- --no-viewer --voxel-size 0.5

# Chapter 14: PressureVessel (shell from fluid volume; headless STL export)
cargo run -p coding4engineers --example chapter_14_pressure_vessel -- --no-viewer --voxel-size 0.5

# Chapter 14: Manifold (ProjectZSlice + flange + trim; headless STL export)
cargo run -p coding4engineers --example chapter_14_manifold -- --no-viewer --voxel-size 0.5

# Chapter 14: LatticePainting (use voxel size as a "step"; headless STL export)
cargo run -p coding4engineers --example chapter_14_lattice_painting -- --no-viewer --voxel-size 0.5

# Chapter 15: BoxShape (hand-written mesh + polyline; headless STL export)
cargo run -p coding4engineers --example chapter_15_box_shape -- --no-viewer --voxel-size 0.5

# Chapter 15: BoxPyramid (add triangles manually; headless STL export)
cargo run -p coding4engineers --example chapter_15_box_pyramid -- --no-viewer --voxel-size 0.5

# Chapter 15: ShowTransformedBox (matrix transform; headless STL export)
cargo run -p coding4engineers --example chapter_15_show_transformed_box -- --no-viewer --voxel-size 0.5

# Chapter 15: ShowBoxesInCircles (world matrix / look-at; headless STL export)
cargo run -p coding4engineers --example chapter_15_boxes_in_circles -- --no-viewer --voxel-size 0.5

# Chapter 16: QuadSubdivision (gaussian modulation; headless STL export)
cargo run -p coding4engineers --example chapter_16_quad_subdivision_gauss -- --no-viewer --voxel-size 0.5

# Chapter 16: QuadSubdivision (simple grid; headless STL export)
cargo run -p coding4engineers --example chapter_16_quad_subdivision_simple -- --no-viewer --voxel-size 0.5

# Chapter 16: QuadSubdivision (image modulation; headless STL export)
cargo run -p coding4engineers --example chapter_16_quad_subdivision_image -- --no-viewer --voxel-size 0.5

# Chapter 17: ModulatedBox (surface modulation per face; headless STL export)
cargo run -p coding4engineers --example chapter_17_modulated_box -- --no-viewer --voxel-size 0.5

# Chapter 18: BaseCylinder (loft between contours + sine-wave UV modulation; headless STL export)
cargo run -p coding4engineers --example chapter_18_base_cylinder_sine_wave_uv -- --no-viewer --voxel-size 0.5

# Chapter 19: ImplicitSphere (custom SDF -> voxels; headless STL/VDB export)
cargo run -p coding4engineers --example chapter_19_implicit_sphere -- --no-viewer --voxel-size 0.5

# Chapter 19: GyroidLattice (lattice shell + gyroid intersect; headless STL/VDB export)
cargo run -p coding4engineers --example chapter_19_gyroid_lattice -- --no-viewer --voxel-size 0.5

# Optional Viewer preview (auto-close after a short delay)
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_08_random_lattice -- --voxel-size 0.5 --seed 1 --steps 100
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_10_fixtures -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_11_fixture_maker -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_12_fixture_maker -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_13_make_beams -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_14_pressure_vessel -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_14_manifold -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_14_lattice_painting -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_15_box_shape -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_15_box_pyramid -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_15_show_transformed_box -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_15_boxes_in_circles -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_16_quad_subdivision_gauss -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_16_quad_subdivision_simple -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_16_quad_subdivision_image -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_17_modulated_box -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_18_base_cylinder_sine_wave_uv -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_19_implicit_sphere -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_19_gyroid_lattice -- --voxel-size 0.5
```

Outputs are written under `PicoGK/output/coding4engineers/`.
