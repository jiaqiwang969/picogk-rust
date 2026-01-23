# 第 14 章（节选）：LatticePainting（用体素步长“画”一条曲线）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_14/chapter_14.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter14/lattice_painting.rs`

这一节的目标不是“建一个复杂零件”，而是建立两个直觉：

1) **Lattice 可以当作“笔刷/笔迹容器”**
- 你可以不断往 `Lattice` 里加球/梁，把它当成“画布上的点/线”。
- 最后再一次性体素化：`Voxels::from_lattice(&lat)`。

2) **体素尺寸就是你在空间里前进的“步长”**
- 教材用 `Library.fVoxelSizeMM` 每次在 X 方向前进一个体素尺寸，这样曲线在不同分辨率下依然“采样合理”。
- Rust 里对应 `Library::voxel_size_mm()`。

示例逻辑（简化）：
- `x += voxel_size_mm`
- `y = sin(f) * 20`
- `z = cos(f) * 50`
- 在 `(x,y,z)` 处加一个半径 5mm 的球

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_14_lattice_painting -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_14_lattice_painting -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_14/LatticePainting.stl`

