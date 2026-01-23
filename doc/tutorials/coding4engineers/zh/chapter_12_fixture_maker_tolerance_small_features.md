# 第 12 章：Fixture Maker（公差与小特征处理）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_12/chapter_12.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter12/fixture_maker.rs`

本章在第 11 章“带安装孔夹具”的基础上，新增了两件很“工程化”的事情：

1) “对象可拆卸”的公差（Object tolerance）
- 夹具在做“扣掉对象体积”时，不是直接减掉原始对象，而是先对对象做一个 `Offset(+tolerance)` 再减掉。
- 目的：打印后对象不会卡死；留出装配/取出的余量。

2) 小特征消除（Small-feature elimination）
- 在夹具最终体素上做一次 `OverOffset(-small_feature_size)`（等价于“先收缩再膨胀”的形态学操作）。
- 目的：去掉打印中不可靠的细小毛刺/薄片/尖角，提升可制造性和强度鲁棒性。

对应到本仓库的 Rust API，大致映射为：
- `vox_object_removable.offset(object_tolerance_mm)`
- `fixture.bool_subtract(&vox_object_removable)`
- `fixture.over_offset(-small_feature_size_mm, 0.0)`

## 运行（Rust）

```bash
cd PicoGK

# Headless：只导出 STL（不会启动 Viewer）
cargo run -p coding4engineers --example chapter_12_fixture_maker -- --no-viewer --voxel-size 0.5

# 可选：启动 Viewer 预览（短暂停留后自动关闭）
SHAPE_KERNEL_VIEWER_WAIT_SECS=0.2 cargo run -p coding4engineers --example chapter_12_fixture_maker -- --voxel-size 0.5
```

输出位置：
- `PicoGK/output/coding4engineers/chapter_12/Fixture.stl`

