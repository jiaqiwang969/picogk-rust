# 第 10 章：Fixtures（夹具建模）- Rust 移植笔记

来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- 原始 C# 示例（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_10/chapter_10.cs`

本章要点（我们关注的工程化点）：
- 把“几何操作”包装成可复用的对象：`FixtureObject`（被夹持对象）+ `Fixture`（夹具）
- 引入 `ProgressReporter` 做解耦：同一套建模逻辑可以在“静默模式”和“可视化模式”之间切换
- 通过体素操作保证几何鲁棒性：offset / slice projection / boolean / trim

## Rust 版本在本仓库的位置

- 代码实现（库）：`crates/coding4engineers/src/chapter10/fixtures.rs`
- 可运行示例（example）：`crates/coding4engineers/examples/chapter_10_fixtures.rs`
- Smoke test：`crates/coding4engineers/tests/chapter_10_smoke_test.rs`

依赖关系（对应 `doc/PROJECT_OVERVIEW.md` 的层次）：
- `coding4engineers`（教程案例层）
  - 依赖 `picogk`（Rust bindings）
    - 通过 FFI 依赖 `PicoGKRuntime`（C++ / OpenVDB / Viewer）

## 与 C# 示例的对应关系

| C# 概念 | Rust 对应 |
|--------|-----------|
| `BasePlate` | `BasePlate`（当前为空占位，保留教学结构） |
| `FixtureObject` | `FixtureObject`（内部存一个对齐后的 `Voxels` + 参数） |
| `Fixture` | `Fixture`（内部生成 `vox_fixture` 并导出） |
| `ProgressReporter` 抽象类 | `ProgressReporter` trait |
| `ProgressReporterSilent/Active` | `ProgressReporterSilent/ProgressReporterActive`（Active 通过 `picogk::Library::viewer()` 访问 Viewer） |

注意：
- C# 示例从 `PicoGK/Examples/Testfiles/Teapot.stl` 加载模型。本仓库为保证 example 自包含，Rust 版本改为“生成一个闭合体（sphere voxels -> mesh）”作为输入对象，再做缩放/对齐。
- 关键几何操作保持一致：`offset`、`project_z_slice`、`bool_*`、`trim`。

## 如何运行

先确保本地编译了 `PicoGKRuntime`（并生成 `crates/PicoGKRuntime/Dist`）：

```bash
cd PicoGK
cmake -S crates/PicoGKRuntime -B crates/PicoGKRuntime/build -DCMAKE_BUILD_TYPE=Release
cmake --build crates/PicoGKRuntime/build -j
```

然后运行本章示例（默认带 Viewer；用 `--no-viewer` 可无窗口导出 STL）：

```bash
cd PicoGK

# 无窗口：只导出 STL
cargo run -p coding4engineers --example chapter_10_fixtures -- --no-viewer --voxel-size 0.5

# Viewer：自动关闭（可通过 env 控制等待秒数）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 \
  cargo run -p coding4engineers --example chapter_10_fixtures -- --voxel-size 0.5
```

输出目录：
- `PicoGK/output/coding4engineers/chapter_10/Fixture.stl`
- Viewer 日志：`PicoGK/output/coding4engineers/chapter_10/viewer/`

## 对 PicoGK Rust 实现的反向推动点（后续可能补齐/优化）

- `ProgressReporter` 这种“可视化/日志解耦”模式，在后续章节会反复出现：建议形成统一约定（trait + 两种实现），并沉淀到 tutorial crate 内复用。
- 本章大量使用 `Voxels` 的组合操作：如果后续章节出现缺失 API（例如某些 slice/trim/offset 的变体），优先补齐到 `picogk` crate，并加测试覆盖。

