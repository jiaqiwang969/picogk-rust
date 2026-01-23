# 第 16 章（节选）：QuadSubdivision（RunSimple：四边形细分 + 网格点标记）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_16/chapter_16.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter16/quad_subdivision.rs`

这一节是第 16 章的“入门版”：先把一个 quad 细分成规则网格，然后把每个网格点可视化出来（绿色十字），帮助理解网格采样的空间分布。

## 1) Quad → Grid：双线性插值

对每个网格点 `(i,j)`：
- `tx = i / (nX-1)`
- `ty = j / (nY-1)`
- `top    = lerp(A,B,tx)`
- `bottom = lerp(D,C,tx)`
- `p      = lerp(top,bottom,ty)`

这就是标准的 bilinear 插值。

## 2) Grid 点标记：PolyLine Cross

教材用 `PolyLine` 在每个点画一个十字：
- `poly.nAddVertex(grid[i,j])`
- `poly.AddCross()`

Rust 里对应：
- `poly.add_vertex(p)`
- `poly.add_cross(2.0)`

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出细分后的 quad 网格 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_16_quad_subdivision_simple -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览（灰色底面 + 绿色十字网格点）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_16_quad_subdivision_simple -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_16/QuadSubdivisionSimple.stl`

