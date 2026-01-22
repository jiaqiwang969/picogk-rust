# ShapeKernel (Rust)

Rust port of [LEAP71 ShapeKernel](https://github.com/leap71/LEAP71_ShapeKernel) - a parametric shape modeling library built on top of [PicoGK](https://github.com/jiaqiwang969/picogk-rust).

## Features

- **Base Shapes**: Cylinder, Sphere, Box, Pipe, Cone, Ring, Lens, etc.
- **Splines**: Control point splines, tangential splines, cylindrical splines
- **Frames**: Coordinate frame system along paths
- **Modulations**: Surface and line modulations for parametric control
- **Implicits**: Gyroid, genus surfaces, super-ellipsoids
- **Lattice Structures**: Lattice pipes and manifolds

## Quick Start

```bash
cargo test
```

## Run Examples

Examples write output STL files to `shapekernel/output/`.

```bash
cargo run --example base_box_showcase
cargo run --example base_pipe_showcase
cargo run --example lattice_pipe_showcase
```

## Run Demo

The integrated demo runner supports both ShapeKernel and LatticeLibrary tasks:

```bash
cargo run --bin shapekernel-demo -- list
cargo run --bin shapekernel-demo -- base_cylinder_showcase
cargo run --bin shapekernel-demo -- --voxel-size 0.3 base_sphere_showcase
```

## No-native Mode (Tests Only)

On machines without the PicoGK native library (e.g. Linux CI):

```bash
cargo test --tests --features no-native
```

## Viewer Previews

```bash
cargo run --example viewer_preview_showcase -- --keep-open
```

## Project Structure

```
shapekernel/
├── src/
│   ├── lib.rs              # Main library
│   ├── base_shape.rs       # Base shape traits
│   ├── base_shapes/        # Shape implementations
│   ├── splines/            # Spline implementations
│   ├── frames/             # Coordinate frames
│   ├── modulations/        # Modulation functions
│   ├── implicits.rs        # Implicit surfaces
│   └── bin/demo.rs         # Demo runner
├── examples/               # Example programs
└── tests/                  # Integration tests
```

## Dependencies

- [picogk](https://github.com/jiaqiwang969/picogk-rust) - Geometry kernel
- [nalgebra](https://nalgebra.org/) - Linear algebra

## License

Apache-2.0
