# 第 17 章：Surface Modulation（用“高度场”调制盒子六个面）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_17/chapter_17.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter17/modulated_box.rs`

这一章的核心是：把一个盒子的每个面参数化成 `(u,v)∈[0,1]²` 的网格，然后用一个 `height(u,v)` 函数（“表面调制/高度场”）沿面法向把网格点推起/压下，最后把所有面拼成一个封闭网格。

> 原教材会加载 `Assets/Fractal.tga` 做图像调制。本仓库为了自包含，沿用第 16 章的 Mandelbrot 灰度图生成器，并可选输出 `Fractal_generated.tga` 供检查。

## 1) 面网格（Grid）：双线性插值 + 法向偏移

每个面由四个角点定义（BL/BR/TL/TR）。对每个网格点：
- 先在四个角点之间做双线性插值，得到“未调制”的点 `p(u,v)`
- 再做 `p(u,v) += height(u,v) * normal`

这部分对应 `Grid::new(...)`。

## 2) Surface Modulation：把“高度场”抽象成一个接口

Rust 里用一个简单 trait 表达：
- `SurfaceModulation::height(uv) -> f32`

并实现了几个与教材一致的调制器：
- `ModulationNoop`：不调制
- `ModulationGauss`：中心 1.0 的高斯鼓包
- `ModulationRandom`：随机高度（为了测试稳定，默认固定 seed）
- `ModulationImage`：从 PicoGK 图片读取灰度（X 轴镜像与 C# 一致）
- `ModulationTrans`：对任意调制做 scale/offset/flip 变换

## 3) 拼接六个面：边界共享顶点索引（避免裂缝）

由于不同面的调制函数可能不同，直接独立生成每个面的顶点会导致共享边界不一致。

教材的做法是：
- 每个面先各自生成一个 `(u,v)` 网格顶点索引表
- 然后用 `Replace*Edge(...)` 把相邻面的边界索引替换成同一组索引（共享顶点）
- 最后再 `Construct()` 生成面片（quad → triangle）

Rust 移植保持相同思路与同样的“替换顺序”，对应 `build_chapter_17_modulated_box(...)`。

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL + 生成 tga（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_17_modulated_box -- --no-viewer --voxel-size 0.5

# 可选：调小/调大细分（默认 200）
cargo run -p coding4engineers --example chapter_17_modulated_box -- --no-viewer --subdiv-u 128 --subdiv-v 128

# 可选：启动 Viewer 预览（短暂自动关闭）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_17_modulated_box -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_17/ModulatedBox.stl`
- `PicoGK/output/coding4engineers/chapter_17/Fractal_generated.tga`

