# 第 19 章：Implicits（自定义 SDF → Voxels；IntersectImplicit 叠加 Gyroid）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_19/chapter_19.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter19/implicits.rs`

这一章展示两件很“PicoGK 风格”的事情：

1) 你可以直接写一个 SDF（signed distance function），让 PicoGK 把它采样成体素（Voxels）。  
2) 你可以把一个隐函数（例如 Gyroid）当作“裁剪器”，对已有体素做 `IntersectImplicit` 之类的布尔/裁剪操作。

## 1) RunSphere：从自定义 ImplicitSphere 直接生成 Voxels

关键点：
- Rust 里用 `picogk::Implicit` trait 表达 `signed_distance(point) -> f32`
- 如果要 `Voxels::from_implicit(&imp)`，必须提供 `bounds()`（采样范围）

对应移植：
- `ImplicitSphere`：`d(p)=|p|-r`，bounds 为 `[-r,r]^3`
- `build_chapter_19_sphere_voxels(...)`

## 2) RunGyroid：点阵壳体 + Gyroid 交集，再并回去

教材原版流程（Rust 保持一致）：

1) 先用 `Lattice::add_beam(...)` 建一根“变半径梁”，转成 `Voxels`
2) 通过 `vox_offset(-0.3)` 得到更小的一份，再 `bool_subtract` 做出“壳体”
3) 对内部体素 `IntersectImplicit(Gyroid)`，得到填充结构
4) `bool_add` 并回壳体

这展示了一个很常见的工程建模套路：
- **先建外壳**（shell）
- **再对内部填充/裁剪出复杂换热/结构图案**

## 运行（Rust）

```bash
cd PicoGK

# Sphere (headless)
cargo run -p coding4engineers --example chapter_19_implicit_sphere -- --no-viewer --voxel-size 0.5

# Gyroid lattice (headless)
cargo run -p coding4engineers --example chapter_19_gyroid_lattice -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览（短暂自动关闭）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_19_implicit_sphere -- --voxel-size 0.5
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_19_gyroid_lattice -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_19/ImplicitSphere.stl`
- `PicoGK/output/coding4engineers/chapter_19/ImplicitSphere.vdb`
- `PicoGK/output/coding4engineers/chapter_19/GyroidLattice.stl`
- `PicoGK/output/coding4engineers/chapter_19/GyroidLattice.vdb`

