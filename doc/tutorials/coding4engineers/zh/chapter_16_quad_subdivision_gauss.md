# 第 16 章（节选）：QuadSubdivision（四边形细分 + 高斯调制）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_16/chapter_16.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter16/quad_subdivision.rs`

这一节的核心是：把一个平面 quad 细分成网格点，然后把网格点沿法向做一个“高斯隆起”，最终把网格重新拼回一个三角网格（Mesh）。

## 1) Quad → Grid：双线性插值（Bilinear）

给四个角点 A/B/C/D，并给定细分数量 `(nSubDivX, nSubDivY)`：
- 先在上边和下边做线性插值：`top = lerp(A,B,tx)`，`bottom = lerp(D,C,tx)`
- 再在 `top/bottom` 之间按 `ty` 插值：`p = lerp(top,bottom,ty)`

这就得到一个规则网格 `grid[x,y]`。

## 2) Grid → “鼓包”：高斯分布调制

对网格内部点（不包含边缘）：
- 计算 `(tx,ty)` 在 `[0,1]` 的归一化坐标
- 计算 `gauss(tx,ty)`（中心在 0.5/0.5）
- `grid[x,y] += normal * gauss(tx,ty) * amplitude`

这样平面会在中心形成一个隆起。

## 3) Grid → Mesh：把网格点拼回面片

做法：
1) 先把每个网格点都 `add_vertex`，保存顶点索引 `index[x,y]`
2) 再对每个小格子（x,y 到 x+1,y+1）添加 quad（内部拆成两个三角形）

教材的 quad 索引顺序是：`AddQuad(n0, n3, n2, n1)`，Rust 移植保持一致。

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL
cargo run -p coding4engineers --example chapter_16_quad_subdivision_gauss -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览（会绘制 grid 线条 + 最终 mesh）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_16_quad_subdivision_gauss -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_16/QuadSubdivisionGauss.stl`

