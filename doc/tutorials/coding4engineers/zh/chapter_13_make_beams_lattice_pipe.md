# 第 13 章：MakeBeams（从点阵梁生成“管道”）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_13/chapter_13.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter13/make_beams.rs`

本章非常适合建立 “Lattice → Voxels → Boolean → 裁剪” 的直觉。

## 1) 用 Lattice 描述“梁”

在 PicoGK 的思路里，很多“线框/杆件”类结构可以先用点阵（`Lattice`）描述：

- `Lattice::add_beam(p0, p1, r0, r1)`
  - 在空间中从 `p0` 到 `p1` 放一根“圆柱/圆锥形梁”（两端半径可不同）。

## 2) 从 Lattice 体素化得到实体

把梁体素化：

- `Voxels::from_lattice(&lat)`

此时得到的是“实心梁”体素。

## 3) 用 Offset + Boolean 差集得到“管”

教材里用的技巧是：

1) 对实心梁做外扩：`voxOutside = voxInside.voxOffset(2)`
2) 做差集：`voxPipe = voxOutside - voxInside`

这等价于做出一个厚度约为 2mm 的“空心管壳”。

在 Rust 里对应：

- `let vox_outside = vox_inside.vox_offset(2.0)?;`
- `vox_pipe.bool_subtract(&vox_inside);`

## 4) 用 Bounding Box 裁剪（Crop）

为了把结果限制在一个合理的范围内，教材用 `& cube` 做交集。

Rust 里我们用 `trim(BBox3)` 达到同样的效果（相当于和一个 bbox 立方体做交集）：

- `vox_pipe.trim(bbox)?;`

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_13_make_beams -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览（先显示 inside/outside，再切换为 pipe）
SHAPE_KERNEL_VIEWER_STAGE_WAIT_SECS=0.5 SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 \
  cargo run -p coding4engineers --example chapter_13_make_beams -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_13/Pipe.stl`

