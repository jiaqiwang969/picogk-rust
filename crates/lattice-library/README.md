# Lattice Library (Rust)

This crate is a Rust port of `LEAP71_LatticeLibrary`, built on top of the Rust
`shapekernel` crate (`../shapekernel`) and the Rust `picogk` crate (`../PicoGK`).

## Quick start

```bash
cd lattice_library
cargo test
```

## Monorepo quick start

From the repo root:

```bash
cargo test --workspace
./run_shapekernel_rust.sh
```

## Run examples (headless STL export)

Examples write output STL files to `lattice_library/output/`.

```bash
cd lattice_library
cargo run --example regular_task
cargo run --example conformal_task
cargo run --example implicit_regular_task
cargo run --example implicit_radial_task
cargo run --example implicit_random_task
cargo run --example implicit_logic_split_task
cargo run --example implicit_modular_task
```

## No-native mode (tests only)

On machines without the PicoGK native library (e.g. Linux CI), you can still run a small subset
of pure-Rust unit tests:

```bash
cd lattice_library
cargo test --tests --features no-native
```

## License

Apache-2.0 (see `LICENSE`).
