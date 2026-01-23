# 第 16 章（节选）：QuadSubdivision（RunImage：用图像调制网格高度）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_16/chapter_16.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter16/quad_subdivision.rs`

教材原版 `RunImage()` 会读取 `Assets/Fractal.tga`，把图像灰度当作“高度场”，沿着 quad 的法向把网格点推起来。

本仓库的 Rust 版本为了 **自包含**，不依赖外部图片文件：
- 运行时生成一张确定性的灰度图（Mandelbrot），并可选写出 `Fractal_generated.tga` 方便检查
- 其余逻辑保持与教材一致（边缘不调制、内部点按图像值沿法向偏移）

## 1) 图像采样 → 网格偏移

对网格内部点（不包含边缘）：
- 计算 `(tx,ty)`（0..1 归一化坐标）
- 用 `(tx,ty)` 映射到图像像素坐标 `(ix,iy)`（并做边界 clamp）
- `grid[x,y] += normal * imgValue(ix,iy) * amplitude`

教材里 `tx` 会做一次翻转：`tx = 1 - tx`，Rust 移植保持一致。

## 2) 输出与验证

示例会导出：
- `QuadSubdivisionImage.stl`（调制后的网格）
- `Fractal_generated.tga`（生成的灰度图）

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL + 生成 tga（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_16_quad_subdivision_image -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_16_quad_subdivision_image -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_16/QuadSubdivisionImage.stl`
- `PicoGK/output/coding4engineers/chapter_16/Fractal_generated.tga`

