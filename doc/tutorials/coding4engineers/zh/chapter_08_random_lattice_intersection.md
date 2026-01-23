# 第 8 章：Random Lattice（随机梁路径）与球体求交

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_08/chapter_08.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter08/random_lattice.rs`

这一章用非常少的代码演示了 PicoGK 的“体素优先”工作流：

1) 用 `Lattice` 画出一条由很多梁段组成的 3D 路径（在 C# 里用 `Random.NextSingle()` 生成点）  
2) 把 `Lattice` 转成 `Voxels`（体素化）  
3) 再构造一个球体（同样用 `Lattice::add_sphere`），把它转成 `Voxels`  
4) 对两份体素做 `BoolIntersect`（求交），得到被球体裁剪后的“球内随机梁”

## Rust 移植的两个注意点

1) 为了测试稳定、示例可复现：Rust 版用一个简单 LCG 做“伪随机”，通过 `seed` 固定输出。  
2) 梁半径是 1mm，如果 `voxel_size` 过大可能会“采样丢失”，所以示例/测试默认用较小体素尺寸（例如 0.5mm）。

## 运行（Rust）

```bash
cd PicoGK

# Headless：导出 STL/VDB（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_08_random_lattice -- --no-viewer --voxel-size 0.5 --seed 1 --steps 100

# 可选：启动 Viewer 预览（短暂自动关闭）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.5 cargo run -p coding4engineers --example chapter_08_random_lattice -- --voxel-size 0.5 --seed 1 --steps 100
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_08/RandomLatticeIntersectSphere.stl`
- `PicoGK/output/coding4engineers/chapter_08/RandomLatticeIntersectSphere.vdb`

