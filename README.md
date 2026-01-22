# PicoGK Rust

Rust implementation of [PicoGK](https://picogk.org) - A compact geometry kernel for Computational Engineering by [LEAP 71](https://leap71.com/).

## Overview

This monorepo contains the complete Rust port of the PicoGK ecosystem:

```
picogk-rust/
├── crates/
│   ├── picogk/           # Core geometry kernel
│   ├── shapekernel/      # Parametric shape modeling
│   ├── lattice-library/  # Lattice structure generation
│   └── demo/             # Demo runner
├── native/               # Pre-compiled native libraries
└── doc/                  # Documentation
```

## Crates

| Crate | Description |
|-------|-------------|
| **picogk** | Core geometry kernel - voxels, meshes, implicit surfaces, lattices |
| **shapekernel** | Parametric shapes - cylinders, pipes, splines, frames |
| **lattice-library** | Lattice structures - TPMS, cell arrays, beam networks |
| **demo** | Demo runner for all crates |

## Dependencies

```
lattice-library
    └── shapekernel
            └── picogk
                    └── C++ Native (OpenVDB)
```

## Quick Start

```bash
# Build all crates
cargo build --workspace

# Run tests
cargo test --workspace

# Run demo
cargo run -p picogk-demo -- list
cargo run -p picogk-demo -- base_cylinder_showcase
```

## Examples

Each crate has its own examples:

```bash
# PicoGK examples
cargo run -p picogk --example basic
cargo run -p picogk --example gyroid

# ShapeKernel examples
cargo run -p shapekernel --example base_pipe_showcase
cargo run -p shapekernel --example lattice_pipe_showcase

# LatticeLibrary examples
cargo run -p lattice-library --example regular_lattice
```

## Platform Support

| Platform | Architecture | Status |
|----------|--------------|--------|
| macOS | ARM64 (Apple Silicon) | ✅ Supported |
| Windows | x64 | ✅ Supported |
| Linux | x64 / ARM64 | ⚠️ Requires user-provided `.so` |

### Linux Setup

Place your `libpicogk.1.7.so` in `crates/picogk/native/linux-x64/` or set `PICOGK_LIB_DIR`.

## Documentation

| Document | Description |
|----------|-------------|
| [RUST_API_DESIGN.md](doc/RUST_API_DESIGN.md) | API design principles |
| [MIGRATION_GUIDE.md](doc/MIGRATION_GUIDE.md) | C# to Rust migration |
| [BUILD_FROM_SOURCE.md](doc/BUILD_FROM_SOURCE.md) | Building native libs |

## License

Apache-2.0

## Credits

- Original PicoGK by [LEAP 71](https://leap71.com/)
- [PicoGK.org](https://picogk.org)
