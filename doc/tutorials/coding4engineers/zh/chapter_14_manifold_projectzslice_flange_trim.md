# 第 14 章（节选）：Manifold（ProjectZSlice + 法兰 + Trim）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_14/chapter_14.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter14/manifold.rs`

这一节把“流体体积 → 壳体/管路”的套路做得更完整，关键点有三个：

## 1) `ProjectZSlice`：用体素投影“补洞/补缝”

在用梁（Lattice）组合出流体体积并 `vox_offset` 之后，某些三角形/薄壁结构可能会出现不连续的缝隙。

教材里用：
- `ProjectZSlice(0, minZ)`

含义可以理解成：把指定 Z 范围内的切片向一个方向投影，从而“填满”潜在的孔洞，提升壳体的连通性和可制造性。

## 2) 用 BBox 生成法兰（Flange）

法兰是一个简单的“盒子体积”，高度 5mm：
- 从 trim box 的底部 `minZ` 往上 5mm

Rust 里用 `Mesh::from_bbox + Voxels::from_mesh + bool_add` 实现。

## 3) `Trim`：裁剪壳体以打开端口

最后用一个 `BBox3` 做裁剪（等价于与 bbox 立方体做交集）：
- 把壳体顶部/底部切掉
- 同时把管路端口“切开”

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_14_manifold -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_14_manifold -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_14/Manifold.stl`

