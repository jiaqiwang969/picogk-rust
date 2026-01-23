# 第 15 章（节选）：ShowTransformedBox（用矩阵缩放“基元盒子”）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_15/chapter_15.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter15/transformed_box.rs`

本节的重点是：把一个“规范化的基元形状”（坐标在 `[-1, +1]` 的单位盒子）通过 **变换矩阵** 映射到工程尺寸。

## 关键思路：单位盒子 + 缩放矩阵

教材里的 `BaseBox` 做法：
1) 先定义 8 个顶点（范围是 -1 到 +1）
2) 对每个顶点做矩阵变换 `Transform(vertex, matTransform)`
3) 再把变换后的点拼成 Mesh

其中，尺寸控制来自：
- `matTransform = CreateScale(size / 2)`

为什么是 `/ 2`？
- 因为 `[-1, +1]` 的跨度是 2，所以要得到目标尺寸 `size`，缩放系数应为 `size/2`。

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_15_show_transformed_box -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_15_show_transformed_box -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_15/TransformedBox.stl`

