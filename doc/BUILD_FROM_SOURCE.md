# PicoGK 从源代码编译（PicoGKRuntime）

本仓库的 Rust crate `picogk` 通过 FFI 链接 C++ 运行时 **PicoGKRuntime**（OpenVDB + GLFW + Viewer）。
我们已经把 runtime 源码放在 `crates/PicoGKRuntime/`，并约定把构建产物集中到 `crates/PicoGKRuntime/Dist/`，
供 `crates/picogk` 的 `build.rs` 自动发现并链接。

## 目录结构

```
PicoGK/
├── crates/
│   ├── PicoGKRuntime/        # C++ runtime 源码（OpenVDB + GLFW）
│   │   ├── build/            # CMake build 目录（可随时删掉重建）
│   │   └── Dist/             # 供 Rust 链接的产物（由 CMake POST_BUILD 自动复制生成）
│   └── picogk/               # Rust bindings（build.rs 负责链接 + 运行时 dylib 拷贝）
└── .cargo/config.toml        # macOS rpath（可直接运行 target/{profile}/*）
```

## macOS（Apple Silicon）构建

先安装 OpenVDB 相关依赖（如果你本机已经装过，按需跳过）：

```bash
brew install cmake tbb c-blosc boost
```

然后编译 PicoGKRuntime（Release）：

```bash
cd PicoGK
cmake -S crates/PicoGKRuntime -B crates/PicoGKRuntime/build -DCMAKE_BUILD_TYPE=Release
cmake --build crates/PicoGKRuntime/build -j
```

检查 `Dist/` 产物：

```bash
ls crates/PicoGKRuntime/Dist | rg 'picogk.*\\.dylib'
```

## Windows（x64）构建（简要）

PicoGKRuntime 的 CMake 工程在 Windows 下会使用 `Install_Dependencies/` 里的 vcpkg 安装依赖。
建议使用 Visual Studio 的 x64 工具链（Release）：

```powershell
cmake -S crates/PicoGKRuntime -B crates/PicoGKRuntime/build -A x64
cmake --build crates/PicoGKRuntime/build --config Release
```

然后检查 `crates/PicoGKRuntime/Dist/` 下是否生成了 `picogk.*.dll`。

## Linux（x64/arm64）

本仓库不提供预编译 `.so`。你可以：

1) 在 Linux 上编译 PicoGKRuntime，然后用环境变量覆盖：

```bash
PICOGK_LIB_DIR=crates/PicoGKRuntime/Dist cargo test -p picogk
```

2) 或者把 `libpicogk*.so` 放到：
- `crates/picogk/native/linux-x64/`
- `crates/picogk/native/linux-arm64/`

## Rust 侧链接/运行（所有平台）

默认行为：
- macOS / Windows：`crates/picogk/build.rs` 会优先使用 `crates/PicoGKRuntime/Dist`
- build.rs 会把运行时动态库复制到 `target/{profile}`（以及 `deps/`、`examples/`），方便 `cargo test` / `cargo run`

可用环境变量（强制覆盖）：
- `PICOGK_LIB_DIR`: 原生库目录
- `PICOGK_LIB_NAME`: 库名（不带 `lib` 前缀/扩展名；macOS 下可用来指定 `picogk.1.7.1`）

验证：

```bash
cd PicoGK
cargo test --workspace
cargo run -p picogk --example basic
```

## 常见问题

- CMake 报缺依赖（Blosc/TBB/Boost 等）
  - macOS: 按提示 `brew install <package>`
- Rust 运行时报找不到动态库
  - 先确认 `crates/PicoGKRuntime/Dist` 下存在目标平台的动态库文件
  - 重新 `cargo build`，让 `build.rs` 复制运行时动态库到 `target/{profile}`
