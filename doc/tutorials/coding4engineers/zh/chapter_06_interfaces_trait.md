# 第 6 章：Interface（C#）→ trait（Rust）与“多接口实现”

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_06/chapter_06.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter06/interfaces.rs`

这一章在 C# 里引入了 `interface`（接口），并让一个类型同时实现多个接口：

- `IPoweredObject`：`TurnOn/TurnOff`
- `Car`：抽象基类，要求 `PrepareForDriving`
- `ElectricCar : Car, IPoweredObject`：同时具备“车”的行为和“可供电设备”的行为

## 1) Rust 对应：trait

Rust 里用 trait 表达接口：
- `trait PoweredObject { fn turn_on(&mut self); fn turn_off(&mut self); }`
- `trait Car { fn prepare_for_driving(&mut self); fn name(&self) -> &str; }`

一个 struct 可以同时 `impl` 多个 trait，这正好对应 C# 的“实现多个接口”。

## 2) 没有继承：用组合表达“基类字段”

C# 的 `Car` 基类里保存了 `m_strName`。

Rust 里我们用一个小的 `CarBase { name: String }` 来保存这类“基类字段”，并让具体类型把它作为成员字段（组合）。

## 3) TeslaRoadster 继承 ElectricCar（C#）在 Rust 的表达

C# 里 `TeslaRoadster : ElectricCar` 没有新增行为，只是一个更具体的类型。

Rust 里我们用 **newtype 包装**：
- `struct TeslaRoadster { inner: ElectricCar }`
- 再通过委托实现 `Car` / `PoweredObject`

这比“继承”更显式，也更容易在以后加字段/加行为。

## 运行（Rust）

```bash
cd PicoGK
cargo run -p coding4engineers --example chapter_06_interfaces
```

