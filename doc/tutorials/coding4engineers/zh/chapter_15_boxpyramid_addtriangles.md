# 第 15 章（节选）：BoxPyramid（手工加三角面：从“开口盒”到“金字塔顶”）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_15/chapter_15.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter15/box_pyramid.rs`

这一节是在上一节 “BoxShape（纯 quad 组合）” 的基础上，额外练习 **手工加三角形面片**：

## 核心步骤

1) 先做一个“没有顶面”的盒子
- 和 BoxShape 类似，但跳过顶面的 quad
- 这样盒子上方是开口的

2) 计算顶面四个点的中心点（Midpoint），并把它在 Z 方向抬高 5mm
- 这就是“金字塔尖”

3) 用 4 个三角形把开口封起来
- `(v4, v5, mid)`
- `(v5, v6, mid)`
- `(v6, v7, mid)`
- `(v7, v4, mid)`

对应 Rust API：
- `Mesh::add_vertex(mid)`
- `Mesh::add_triangle_indices(a, b, c)`

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_15_box_pyramid -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_15_box_pyramid -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_15/BoxPyramid.stl`

