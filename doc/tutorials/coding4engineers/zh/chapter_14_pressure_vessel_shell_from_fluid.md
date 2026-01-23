# 第 14 章（节选）：PressureVessel（从“流体体积”生成壳体）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_14/chapter_14.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter14/pressure_vessel.rs`

这一节的核心思想很工程化：**先定义“流体应该怎么流”（流体体积）**，再从流体体积推导出可制造的壳体/管道结构。

## 1) 用 Lattice 先做“体积骨架”

教材用两段梁（一个容器体积、一个管道体积）来代表流体占据的空间：

- vessel volume：一根较粗的梁
- pipe volume：一根较细的梁（并且示例里关闭了 round-cap）

Rust 对应（注意 `add_beam_with_cap(..., false)`）：
- `Lattice::add_beam(...)`
- `Lattice::add_beam_with_cap(..., round_cap=false)`

## 2) 合并得到流体体积（Union）

把两段 lattice 体素化，并做并集：

- `vox_fluid = vox_vessel_volume + vox_pipe_volume`

## 3) 从流体体积生成壳体（Offset - Original）

壳体 = 外扩后的流体体积 − 原始流体体积：

- `vox_shell = vox_fluid.vox_offset(t) - vox_fluid`

这会产生一个厚度约为 `t` 的空心管壳结构（非常常见的管路/压力容器建模套路）。

## 4) Trim / 裁剪

最后通过调整 bounding box 并 `trim`，把壳体切开（打开一侧）：

- `bbox.min.x = -50`
- `vox_vessel.trim(bbox)`

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_14_pressure_vessel -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_14_pressure_vessel -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_14/PressureVessel.stl`

