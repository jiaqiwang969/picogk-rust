# 第 15 章（节选）：BoxShape（手写 Mesh + PolyLine 辅助线）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_15/chapter_15.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter15/box_shape.rs`

这一节主要练两件事：

## 1) 不靠体素，直接“手写”三角网格（Mesh）

思路：
1) 先定义 8 个角点（一个 10×10×15 的长方体）
2) `add_vertices` 得到顶点索引
3) 用 6 个 `add_quad` 拼出 6 个面（每个 quad 会拆成 2 个三角形）

对应 Rust API：
- `Mesh::new()`
- `Mesh::add_vertices([Vector3; 8]) -> Vec<i32>`
- `Mesh::add_quad(i0, i1, i2, i3, flipped)`

## 2) 用 PolyLine 画出“边/方向”辅助线

教材里用红色 PolyLine 画了一圈方形轮廓，并在每段后面加箭头，帮助理解“走向/绕序”。

Rust 里对应：
- `PolyLine::new(ColorFloat)`
- `polyline.add_vertex(p)`
- `polyline.add_arrow(size_mm, None)`（方向用上一段线段推导）

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_15_box_shape -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览（同时显示 Mesh + PolyLine）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_15_box_shape -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_15/BoxShape.stl`

