# 第 15 章（节选）：ShowBoxesInCircles（CreateWorld / 面向目标点的世界矩阵）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_15/chapter_15.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter15/boxes_in_circles.rs`

这一节的重点不是“造盒子”，而是练习 **空间姿态（orientation）** 的构造：

## 1) 在圆周上放置多个物体（position）

给定半径 `R`、数量 `N`，用角度步长 `dθ = 2π/N`：
- `x = R * sin(dθ * i)`
- `y = R * cos(dθ * i)`
- `z = 0`

这样就得到一个在 XY 平面上的圆阵列。

## 2) 让每个盒子“朝向”同一个目标点（forward / look-at）

教材用一个固定目标点：
- `lookAt = (0, 0, 100)`

每个盒子的朝向向量：
- `forward = normalize(lookAt - position)`

## 3) 由 forward + up 构造世界矩阵（world matrix）

C# 用的是：
- `Matrix4x4.CreateWorld(position, forward, up)`

Rust 里我们用向量叉乘手工构造一个正交基（right/up/forward），再拼成矩阵：
- `right = normalize(up × forward)`
- `up2   = normalize(forward × right)`

最终矩阵的本质是：把“物体局部坐标轴”映射到世界坐标轴，再加上平移。

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出单个 STL（把 30 个盒子合并到一个网格里）
cargo run -p coding4engineers --example chapter_15_boxes_in_circles -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_15_boxes_in_circles -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_15/BoxesInCircles.stl`

