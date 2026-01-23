# 第 18 章：BaseCylinder（两条轮廓放样 + 表面正弦调制）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_18/chapter_18.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter18/base_cylinder.rs`

这一章把“圆柱”从一个简单几何体，提升为一套更工程化的构造逻辑：

1) 用两条 **闭合 2D 轮廓**（底部/顶部）定义形状（例：底部 Circle，顶部 Ellipse）  
2) 用 **LocalFrame** 把 2D 轮廓放到 3D 空间（得到 OrientedContour）  
3) 沿高度方向对两条轮廓做 **放样/插值**，生成侧壁网格（再补上顶/底封口）  
4) 用一个 `offset(u,v)` 的 **表面调制函数** 沿法向把点推起/压下（例：U/V 双向正弦波）

## 1) 2D 轮廓（NormalizedContour2d）

轮廓用 `t∈[0,1]` 表示闭合路径，`t=0` 与 `t=1` 重合：
- `Circle`：`pt = (cos(2πt)R, sin(2πt)R)`，法向为径向
- `Ellipse`：`pt = (a cos(2πt), b sin(2πt))`（可带旋转），法向由切线求垂直方向得到

Rust 对应：`Circle` / `Ellipse`（并用 Ramanujan 公式近似椭圆周长）。

## 2) OrientedContour：用 LocalFrame 把 2D 轮廓放进 3D

思路很直接：
- 2D 点 `(x,y)` → 3D：`pos + x*local_x + y*local_y`
- 2D 法向 `(nx,ny)` → 3D 方向：`nx*local_x + ny*local_y`

对应实现：`OrientedContour::pt_at_t(...)`。

## 3) BaseCylinder：两条轮廓放样成“侧壁”，再封顶/封底

核心流程（与教材一致）：
- 顶/底两条轮廓分别位于 `+H/2` 和 `-H/2`
- 根据 `Library::voxel_size_mm()` 自适应决定细分：
  - `subdiv_u ≈ max(length_bottom, length_top) / voxel + 2`
  - `subdiv_v ≈ height / voxel + 2`
- 为了让两条轮廓的“起点”在空间上对齐，会做一次 `t` 校准（寻找距离最小的起点偏移）
- 对每一层 `v`，生成一圈环形顶点；相邻两圈用 quad 相连；最后补上顶/底三角扇封口

## 4) 表面调制：SurfaceModulationSineWaveUV

调制函数 `offset(u,v)` 输入都是 0..1 的归一化坐标：
- U 方向重复 `repeat_u` 次
- V 方向重复 `repeat_v` 次
- 输出范围归一化到 0..1，再乘以调制高度（mm）沿法向偏移

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_18_base_cylinder_sine_wave_uv -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览（短暂自动关闭）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_18_base_cylinder_sine_wave_uv -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_18/BaseCylinderSineWaveUV.stl`

