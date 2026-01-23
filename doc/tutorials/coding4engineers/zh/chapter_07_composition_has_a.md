# 第 7 章：Composition（组合 / “has-a” 关系）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_07/chapter_07.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter07/composition.rs`

这一章用一个非常“教科书式”的例子解释 **组合关系（has-a）**：

- `Airplane` 有（has-a）：
  - 左翼 `Wing(Left)`
  - 右翼 `Wing(Right)`
  - 机身 `Fuselage`
  - 尾翼 `Tail`
- `Wing` 有（has-a）：
  - 引擎 `Engine`
  - 自己是哪一侧（`Left/Right`）

## Rust 的表达方式

Rust 里组合关系就是 struct 里放字段：

- `struct Airplane { wing_left: Wing, wing_right: Wing, fuselage: Fuselage, tail: Tail }`
- `struct Wing { side: WingSide, engine: Engine }`
- `enum WingSide { Left, Right }`

相比“继承”，组合更直接、数据结构更清晰；而“行为共享”则用 trait 表达（见第 5/6 章）。

## 运行（Rust）

```bash
cd PicoGK
cargo run -p coding4engineers --example chapter_07_composition
```

