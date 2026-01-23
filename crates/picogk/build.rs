// Build script for PicoGK Rust bindings
//
// This script handles linking to the PicoGK native library.
//
// This repo expects the native runtime to be built locally (see `crates/PicoGKRuntime/Dist`).
// On macOS and Windows we also copy the required runtime libraries next to Cargo-produced binaries so
// `cargo test` / `cargo run` (and direct `target/{profile}/*` execution) work without extra env vars.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn copy_if_newer(src: &Path, dst: &Path) -> std::io::Result<()> {
    let src_meta = fs::metadata(src)?;

    let needs_copy = match fs::metadata(dst) {
        Err(_) => true,
        Ok(dst_meta) => {
            if src_meta.len() != dst_meta.len() {
                return fs::copy(src, dst).map(|_| ());
            }
            match (src_meta.modified(), dst_meta.modified()) {
                (Ok(src_m), Ok(dst_m)) => src_m > dst_m,
                _ => false,
            }
        }
    };

    if needs_copy {
        fs::copy(src, dst).map(|_| ())?;
    }
    Ok(())
}

fn discover_picogk_runtime_dist(project_root: &Path, manifest_dir: &Path) -> Option<PathBuf> {
    // Monorepo layout: `crates/picogk` (this crate) and `crates/PicoGKRuntime/Dist`.
    // Also allow a standalone checkout where `PicoGKRuntime` sits next to this crate.
    let candidates = [
        project_root.join("PicoGKRuntime/Dist"),
        manifest_dir.join("../PicoGKRuntime/Dist"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

fn parse_semver3(s: &str) -> Option<(u32, u32, u32)> {
    let mut parts = s.split('.');
    let a = parts.next()?.parse().ok()?;
    let b = parts.next()?.parse().ok()?;
    let c = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((a, b, c))
}

fn discover_macos_lib_name(lib_dir: &Path) -> Option<String> {
    // PicoGKRuntime produces:
    // - `picogk.<MAJOR>.<MINOR>.<PATCH>.dylib` (+ `picogk.dylib` symlink)
    // - debug builds may use `picogkd.<...>.dylib`
    let entries = fs::read_dir(lib_dir).ok()?;
    let mut best: Option<(bool, (u32, u32, u32), String)> = None;

    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".dylib") {
            continue;
        }
        // Skip unversioned symlinks.
        if name == "picogk.dylib" || name == "picogkd.dylib" {
            continue;
        }

        let stem = name.trim_end_matches(".dylib");
        let (prefix, ver) = if let Some(rest) = stem.strip_prefix("picogk.") {
            ("picogk", rest)
        } else if let Some(rest) = stem.strip_prefix("picogkd.") {
            ("picogkd", rest)
        } else {
            continue;
        };

        let Some(ver) = parse_semver3(ver) else {
            continue;
        };
        // Prefer release (`picogk.*`) over debug (`picogkd.*`) when both exist.
        let is_release = prefix == "picogk";
        let candidate = (is_release, ver, stem.to_string());

        match &best {
            None => best = Some(candidate),
            Some(current) => {
                if candidate.0 != current.0 {
                    if candidate.0 {
                        best = Some(candidate);
                    }
                    continue;
                }
                if candidate.1 > current.1 {
                    best = Some(candidate);
                }
            }
        }
    }

    best.map(|(_, _, name)| name)
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let project_root = manifest_dir
        .parent()
        .expect("CARGO_MANIFEST_DIR should have a parent")
        .to_path_buf();

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();

    // docs.rs builds the docs on Linux without access to platform-specific native binaries.
    // Skip native linking in that environment so `cargo doc` can succeed there.
    println!("cargo:rerun-if-env-changed=PICOGK_NO_NATIVE");
    if env::var_os("PICOGK_NO_NATIVE").is_some() {
        println!("cargo:warning=PicoGK: PICOGK_NO_NATIVE=1, skipping native linking");
        return;
    }

    // Allow opting out via a Cargo feature too (useful for CI / pure-Rust unit tests).
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_NO_NATIVE");
    if env::var_os("CARGO_FEATURE_NO_NATIVE").is_some() {
        println!("cargo:warning=PicoGK: feature no-native enabled, skipping native linking");
        return;
    }

    println!("cargo:rerun-if-env-changed=DOCS_RS");
    if env::var_os("DOCS_RS").is_some() {
        println!("cargo:warning=PicoGK: DOCS_RS=1, skipping native linking");
        return;
    }

    // Determine platform and library path
    //
    // Override for all platforms:
    // - PICOGK_LIB_DIR: directory containing the native library
    // - PICOGK_LIB_NAME: base name without lib-prefix / extension (default: picogk.1.7)
    println!("cargo:rerun-if-env-changed=PICOGK_LIB_DIR");
    println!("cargo:rerun-if-env-changed=PICOGK_LIB_NAME");

    let lib_name_env = env::var("PICOGK_LIB_NAME").ok();
    let lib_dir_env = env::var("PICOGK_LIB_DIR").ok();
    let default_lib_name = "picogk.1.7".to_string();

    let (lib_name, lib_path) = if let Some(dir) = lib_dir_env {
        let p = PathBuf::from(dir);
        let dir = if p.is_absolute() {
            p
        } else {
            project_root.join(p)
        };
        (lib_name_env.unwrap_or(default_lib_name), Some(dir))
    } else if target_os == "macos" {
        // macOS: force using a locally built PicoGKRuntime (`crates/PicoGKRuntime/Dist`) unless
        // explicitly overridden via `PICOGK_LIB_DIR/PICOGK_LIB_NAME`.
        if target_arch != "aarch64" {
            println!(
                "cargo:warning=PicoGK: unsupported target {}-{} (set PICOGK_LIB_DIR/PICOGK_LIB_NAME to override)",
                target_os, target_arch
            );
            std::process::exit(1);
        }

        let dist = discover_picogk_runtime_dist(&project_root, &manifest_dir).unwrap_or_else(|| {
            eprintln!(
                "PicoGK: PicoGKRuntime/Dist not found. Build the runtime first:\n  cmake -S crates/PicoGKRuntime -B crates/PicoGKRuntime/build -DCMAKE_BUILD_TYPE=Release\n  cmake --build crates/PicoGKRuntime/build -j"
            );
            std::process::exit(1);
        });

        let name = lib_name_env
            .clone()
            .or_else(|| discover_macos_lib_name(&dist))
            .unwrap_or_else(|| {
                eprintln!(
                    "PicoGK: PicoGKRuntime/Dist found at {}, but no picogk.*.dylib detected (set PICOGK_LIB_NAME to override)",
                    dist.display()
                );
                std::process::exit(1);
            });

        (name, Some(dist))
    } else if target_os == "linux" {
        let name = lib_name_env
            .clone()
            .unwrap_or_else(|| default_lib_name.clone());
        // Linux: we don't ship a native binary by default, but allow a repo-local drop-in
        // at `native/linux-x64` / `native/linux-arm64` before falling back to system paths.
        fn linux_dir_has_lib(dir: &PathBuf, lib_name: &str) -> bool {
            let expected = format!("lib{lib_name}.so");
            let entries = match fs::read_dir(dir) {
                Ok(e) => e,
                Err(_) => return false,
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if name == expected {
                    return true;
                }
                if let Some(rest) = name.strip_prefix(&expected) {
                    if rest.starts_with('.') {
                        return true;
                    }
                }
            }
            false
        }

        let rel = match target_arch.as_str() {
            "x86_64" => Some(PathBuf::from("native/linux-x64")),
            "aarch64" => Some(PathBuf::from("native/linux-arm64")),
            _ => None,
        };

        let found = rel.and_then(|rel| {
            let candidate_project = project_root.join(&rel);
            if candidate_project.exists() && linux_dir_has_lib(&candidate_project, &name) {
                return Some(candidate_project);
            }
            let candidate_manifest = manifest_dir.join(&rel);
            if candidate_manifest.exists() && linux_dir_has_lib(&candidate_manifest, &name) {
                return Some(candidate_manifest);
            }
            None
        });

        if found.is_none() {
            println!("cargo:warning=PicoGK: Linux: PICOGK_LIB_DIR not set; relying on system linker search path for lib{name}.so");
        }
        (name, found)
    } else {
        // Default search: this repo keeps `native/` at the project root, but allow using
        // the crate standalone by also checking for `native/` next to `Cargo.toml`.
        // Windows: force using a locally built PicoGKRuntime (`crates/PicoGKRuntime/Dist`) unless
        // explicitly overridden via `PICOGK_LIB_DIR/PICOGK_LIB_NAME`.
        if target_os == "windows" && target_arch == "x86_64" {
            let dist = discover_picogk_runtime_dist(&project_root, &manifest_dir).unwrap_or_else(|| {
                eprintln!(
                    "PicoGK: PicoGKRuntime/Dist not found. Build the runtime first (or set PICOGK_LIB_DIR)."
                );
                std::process::exit(1);
            });
            (lib_name_env.unwrap_or(default_lib_name), Some(dist))
        } else {
            println!(
                "cargo:warning=PicoGK: unsupported target {}-{} (set PICOGK_LIB_DIR/PICOGK_LIB_NAME to override)",
                target_os, target_arch
            );
            std::process::exit(1);
        }
    };

    println!("cargo:rerun-if-changed=build.rs");
    if let Some(ref lib_path) = lib_path {
        println!("cargo:rerun-if-changed={}", lib_path.display());
    }

    // Helper: locate `target/{profile}` from `OUT_DIR` (`.../target/{profile}/build/.../out`).
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile_dir = out_dir
        .ancestors()
        .nth(3)
        .expect("OUT_DIR should have at least 3 parents")
        .to_path_buf();

    // Platform-specific setup.
    if target_os == "macos" {
        let lib_path = lib_path.as_ref().unwrap_or_else(|| {
            eprintln!(
                "PicoGK: no native library directory found on macOS (set PICOGK_LIB_DIR / PICOGK_LIB_NAME, or build PicoGKRuntime)"
            );
            std::process::exit(1);
        });
        // We do NOT patch the vendor dylib in-place. Modifying a signed dylib breaks its code
        // signature and can cause macOS to kill the process at runtime.
        //
        // Instead, we:
        // 1) Copy the dylibs into a build-local link directory (so we can provide the `lib*.dylib`
        //    name without touching the repo's `native/` folder).
        // 2) Copy the runtime dylibs next to Cargo-produced binaries (tests/examples) so the
        //    vendor install-name `@loader_path/...` resolves without requiring DYLD_LIBRARY_PATH.

        let link_dir = out_dir.join("picogk_native_link");
        if let Err(err) = fs::create_dir_all(&link_dir) {
            println!(
                "cargo:warning=PicoGK: failed to create link dir {}: {}",
                link_dir.display(),
                err
            );
        }

        let dylib_main = lib_path.join(format!("{lib_name}.dylib"));
        if !dylib_main.exists() {
            println!(
                "cargo:warning=PicoGK: missing dylib {} (set PICOGK_LIB_DIR/PICOGK_LIB_NAME?)",
                dylib_main.display()
            );
            std::process::exit(1);
        }
        // Ensure Cargo reruns this build script when the runtime dylib changes.
        println!("cargo:rerun-if-changed={}", dylib_main.display());

        // Copy main dylib + any sibling `*_*.dylib` runtime dylibs shipped alongside it
        // (e.g. `picogk.1.7_libzstd.1.dylib` in the vendor distribution).
        let mut dylibs_to_copy = vec![dylib_main.clone()];
        if let Ok(entries) = fs::read_dir(lib_path) {
            let prefix = format!("{lib_name}_");
            for entry in entries.flatten() {
                let path = entry.path();
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if !name.ends_with(".dylib") {
                    continue;
                }
                if name.starts_with(&prefix) {
                    println!("cargo:rerun-if-changed={}", path.display());
                    dylibs_to_copy.push(path);
                }
            }
        }

        for src in &dylibs_to_copy {
            let dst = link_dir.join(src.file_name().expect("dylib should have a file name"));
            // Best-effort copy; we avoid failing the build for transient filesystem issues.
            if let Err(err) = copy_if_newer(src, &dst) {
                println!(
                    "cargo:warning=PicoGK: failed to copy {} -> {}: {}",
                    src.display(),
                    dst.display(),
                    err
                );
            }
        }

        // For `-l{lib_name}`, the linker expects `lib{lib_name}.dylib`.
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let expected = link_dir.join(format!("lib{}.dylib", lib_name));
            if !expected.exists() {
                let target = PathBuf::from(format!("{}.dylib", lib_name));
                if let Err(err) = symlink(&target, &expected) {
                    println!(
                        "cargo:warning=PicoGK: failed to create symlink {} -> {}: {}",
                        expected.display(),
                        target.display(),
                        err
                    );
                }
            }
        }

        // Add library search path for linking.
        println!("cargo:rustc-link-search=native={}", link_dir.display());

        // Copy runtime dylibs next to Cargo-produced binaries.
        //
        // Note: `cargo test` places binaries under `deps/`, examples under `examples/`, and
        // `cargo build` binaries under `target/{profile}`. We copy into all three so binaries
        // are runnable without extra environment variables (when `@loader_path` is in rpath).
        for dir in [
            profile_dir.clone(),
            profile_dir.join("deps"),
            profile_dir.join("examples"),
        ] {
            if let Err(err) = fs::create_dir_all(&dir) {
                println!(
                    "cargo:warning=PicoGK: failed to create runtime dir {}: {}",
                    dir.display(),
                    err
                );
                continue;
            }
            for src in &dylibs_to_copy {
                let dst = dir.join(src.file_name().expect("dylib should have a file name"));
                if let Err(err) = copy_if_newer(src, &dst) {
                    println!(
                        "cargo:warning=PicoGK: failed to copy {} -> {}: {}",
                        src.display(),
                        dst.display(),
                        err
                    );
                }
            }
        }
    }

    if target_os == "windows" {
        let lib_path = lib_path.as_ref().expect("windows should have a lib_path");
        // Make `cargo test` / `cargo run --example ...` work out of the box by copying the
        // required DLLs next to Cargo-produced binaries. Windows searches the executable
        // directory first when resolving DLLs.
        for rel in ["deps", "examples"] {
            let dir = profile_dir.join(rel);
            if let Err(err) = fs::create_dir_all(&dir) {
                println!(
                    "cargo:warning=PicoGK: failed to create runtime dir {}: {}",
                    dir.display(),
                    err
                );
                continue;
            }

            let entries = match fs::read_dir(lib_path) {
                Ok(e) => e,
                Err(err) => {
                    println!(
                        "cargo:warning=PicoGK: failed to read native dir {}: {}",
                        lib_path.display(),
                        err
                    );
                    continue;
                }
            };

            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("dll"))
                {
                    let dst = dir.join(path.file_name().expect("dll should have a file name"));
                    if let Err(err) = copy_if_newer(&path, &dst) {
                        println!(
                            "cargo:warning=PicoGK: failed to copy {} -> {}: {}",
                            path.display(),
                            dst.display(),
                            err
                        );
                    }
                }
            }
        }
    }

    if target_os == "linux" {
        // Best-effort: if the user provides a `.so` via `PICOGK_LIB_DIR` (or a repo-local
        // `native/linux-*` drop-in), copy runtime libraries next to Cargo-produced binaries so
        // `cargo test` / `cargo run --example ...` can work without requiring `LD_LIBRARY_PATH`.
        if let Some(ref lib_path) = lib_path {
            for rel in ["deps", "examples"] {
                let dir = profile_dir.join(rel);
                if let Err(err) = fs::create_dir_all(&dir) {
                    println!(
                        "cargo:warning=PicoGK: failed to create runtime dir {}: {}",
                        dir.display(),
                        err
                    );
                    continue;
                }

                let entries = match fs::read_dir(lib_path) {
                    Ok(e) => e,
                    Err(err) => {
                        println!(
                            "cargo:warning=PicoGK: failed to read native dir {}: {}",
                            lib_path.display(),
                            err
                        );
                        continue;
                    }
                };

                for entry in entries.flatten() {
                    let path = entry.path();
                    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    // Match both `libfoo.so` and versioned `libfoo.so.1.2`.
                    let is_so = name.ends_with(".so") || name.contains(".so.");
                    if !is_so {
                        continue;
                    }
                    let dst = dir.join(path.file_name().expect(".so should have a file name"));
                    if !dst.exists() {
                        if let Err(err) = fs::copy(&path, &dst) {
                            println!(
                                "cargo:warning=PicoGK: failed to copy {} -> {}: {}",
                                path.display(),
                                dst.display(),
                                err
                            );
                        }
                    }
                }
            }
        }
    }

    if target_os != "macos" {
        // Add library search path for linking on other platforms when we have one.
        if let Some(ref lib_path) = lib_path {
            println!("cargo:rustc-link-search=native={}", lib_path.display());
        }
    }

    // Link to the library
    if target_os == "windows" {
        // Avoid requiring an import library (.lib). The DLL must be discoverable at runtime.
        println!("cargo:rustc-link-lib=raw-dylib={}", lib_name);
    } else {
        println!("cargo:rustc-link-lib=dylib={}", lib_name);
    }

    // Set rpath for macOS
    if target_os == "macos" {
        let lib_path = lib_path.as_ref().expect("macOS should have a lib_path");
        println!("cargo:rustc-link-arg=-Wl,-rpath,@loader_path");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_path.display());
    }

    // On Linux, prefer discovering runtime `.so`s next to the produced binaries.
    if target_os == "linux" {
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
    }

    if let Some(ref lib_path) = lib_path {
        println!(
            "cargo:warning=Linking to PicoGK library at: {}",
            lib_path.display()
        );
    } else {
        println!("cargo:warning=Linking to PicoGK library via system linker search paths");
    }
}
