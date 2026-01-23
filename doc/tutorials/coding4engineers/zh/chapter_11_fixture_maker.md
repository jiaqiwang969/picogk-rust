# 第 11 章：Fixture Maker（带安装孔的夹具）- Rust 移植笔记

来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- 原始 C# 示例（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_11/chapter_11.cs`

本章相对第 10 章的“增量”
- 第 10 章把 Fixture 的对象结构搭起来，但 `BasePlate` 还是空的占位。
- 第 11 章开始把 `BasePlate` 做成“真实的制造约束”：
  - 给定底板尺寸（X/Y）
  - 给定孔距与孔径
  - 自动在 flange 区域打孔，让夹具可以固定在底板上

核心思想：把“夹具是否可安装”变成一个明确的几何约束（fit + drilling pattern），并把它封装进 `BasePlate`。

## Rust 版本在本仓库的位置

- 代码实现（库）：`crates/coding4engineers/src/chapter11/fixture_maker.rs`
- 可运行示例（example）：`crates/coding4engineers/examples/chapter_11_fixture_maker.rs`
- Smoke test：`crates/coding4engineers/tests/chapter_11_smoke_test.rs`

依赖关系：
- `coding4engineers`（教程案例层）
  - 依赖 `picogk`（Rust bindings）
    - 通过 FFI 依赖 `PicoGKRuntime`（C++ / OpenVDB / Viewer）

## 与 C# 示例的对应关系

| C# 概念 | Rust 对应 |
|--------|-----------|
| `FixtureMakerApp.Run()` | `chapter_11_fixture_maker` example |
| `Fixture.BasePlate` | `BasePlate` |
| `Fixture.Object` | `Object` |
| `Fixture` | `Fixture` |
| `BasePlate.bDoesFit` | `BasePlate::does_fit` |
| `BasePlate.voxCreateMountableFlange` | `BasePlate::create_mountable_flange` |
| `ProgressReporter*` | 复用第 10 章的 `ProgressReporter*`（位于 `crates/coding4engineers/src/chapter10/fixtures.rs`） |

注意：
- 原 C# 示例加载 `Teapot.stl`；Rust 版本为了 self-contained，仍然用 “sphere voxels -> mesh” 来替代输入物体。
- “打孔”实现方式一致：在 flange 的 bbox 范围内按孔距生成 lattice beams → voxelize → `BoolSubtract`。

## 如何运行

```bash
cd PicoGK

# 无窗口：只导出 STL
cargo run -p coding4engineers --example chapter_11_fixture_maker -- --no-viewer --voxel-size 0.5

# Viewer：自动关闭
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 \
  cargo run -p coding4engineers --example chapter_11_fixture_maker -- --voxel-size 0.5
```

输出目录：
- `PicoGK/output/coding4engineers/chapter_11/Fixture.stl`
- Viewer 日志：`PicoGK/output/coding4engineers/chapter_11/viewer/`

## 对我们工程实现的启发（后续可继续补强）

- 本章首次引入“制造约束”逻辑：`does_fit`（尺寸约束）+ `drilling pattern`（安装孔阵列）。
  后续章节很可能会把这类约束系统化；我们可以考虑在 Rust 侧形成可复用的小模块（但先跟着章节走，逐步抽象）。
- 本章用 `Voxels::bounding_box()`（FFI 的 properties 计算）替代 `as_mesh().bounding_box()`，避免不必要的 mesh 转换；
  这类“从体素直接取 bbox/volume”的 API 值得在后续章节继续优先使用。

