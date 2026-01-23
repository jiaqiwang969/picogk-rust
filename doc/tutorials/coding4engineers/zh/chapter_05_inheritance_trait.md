# 第 5 章：抽象类/继承（C#）→ trait + 组合（Rust）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_05/chapter_05.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter05/inheritance.rs`

这一章在 C# 里用一个非常经典的面向对象结构：

- `abstract class Car`：提供公共数据（`Name`）+ 抽象方法 `PrepareForDriving()`
- `class TeslaRoadster : Car`：继承 Car 并实现 `PrepareForDriving()`（这里等价于 `Charge()`）

## 1) Rust 里不常用“继承”，通常用 trait + 组合

Rust 没有类继承，但我们可以用下面的方式表达同样的结构：

1) 用 trait 表达“抽象接口”：
- `trait Car { fn prepare_for_driving(&mut self); fn name(&self) -> &str; }`

2) 用一个小的 `CarBase { name: String }` 保存“基类数据”：
- 具体类型（例如 `TeslaRoadster`）里把它作为字段 `base: CarBase`

这就是“组合优于继承”的直观体现：结构更显式、更易重构。

## 2) 动态分发：Box<dyn Car> 类似 “Car 基类引用”

如果你希望像 C# 一样，把不同的车放进同一个容器，然后统一调用：

- C#：`List<Car>`
- Rust：`Vec<Box<dyn Car>>`

Rust 示例：`crates/coding4engineers/examples/chapter_05_inheritance.rs`

## 运行（Rust）

```bash
cd PicoGK
cargo run -p coding4engineers --example chapter_05_inheritance
```

