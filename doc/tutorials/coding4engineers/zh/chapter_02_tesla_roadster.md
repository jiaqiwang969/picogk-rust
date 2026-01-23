# 第 2 章：TeslaRoadster（类/实例状态 + “默认参数”的 Rust 写法）

参考来源：
- 教材目录：https://picogk.org/coding-for-engineers/TOC.html
- C# 源码（本地）：`/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_02/chapter_02.cs`（CC0）
- Rust 移植实现：`crates/coding4engineers/src/chapter02/tesla_roadster.rs`

这一章主要练习三件事：

1) **对象的内部状态**（电量、电池循环次数、名字）  
2) **方法改变状态**（`Charge()` 会把电量充满并增加循环次数）  
3) **默认参数**（C# 构造函数可以给参数默认值）

## 1) C# 的“默认参数”在 Rust 怎么表达？

C# 可以写：
- `TeslaRoadster(string name="...", uint percentFull=0)`

Rust 没有同样的“函数默认参数”语法，一般会用两种等价方式：

1) `Default`（本例采用）：  
   - `TeslaRoadster::default()` 表达“使用默认配置”
2) 额外的构造函数/Builder：  
   - `TeslaRoadster::new(name, percent)`  
   - 或 `TeslaRoadsterBuilder { ... }.build()`

在本仓库移植里：
- `TeslaRoadster::default()` 对应 C# 的“全默认”
- `TeslaRoadster::new(name, percent_full)` 对应 C# 传入具体参数

## 2) 电池健康度（BatteryHealthPercent）

教材里用一个简化公式：
- `health = 1 - cycles/10000`
- 再映射成百分比

Rust 版本同样实现这个逻辑，并对结果做了 0..1 的 clamp，避免出现负数。

## 运行（Rust）

```bash
cd PicoGK
cargo run -p coding4engineers --example chapter_02_tesla_roadster
```

