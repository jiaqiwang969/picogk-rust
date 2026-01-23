// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_05/chapter_05.cs`.
//
// C# uses an abstract base class (`Car`) and a derived class (`TeslaRoadster : Car`).
// In Rust, the typical equivalent is a trait (`Car`) + a concrete struct (`TeslaRoadster`),
// optionally used behind `Box<dyn Car>` for dynamic dispatch.

#[derive(Debug, Clone)]
pub struct CarBase {
    name: String,
}

impl CarBase {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

pub trait Car {
    fn prepare_for_driving(&mut self);
    fn name(&self) -> &str;
}

#[derive(Debug, Clone)]
pub struct TeslaRoadster {
    base: CarBase,
    battery_level: f32, // 0..1
    charging_cycles: u32,
}

impl Default for TeslaRoadster {
    fn default() -> Self {
        Self::new("Unnamed Tesla Roadster", 0)
    }
}

impl TeslaRoadster {
    pub fn new(name: impl Into<String>, percent_full: u32) -> Self {
        let percent_full = percent_full.min(100);
        Self {
            base: CarBase::new(name),
            battery_level: percent_full as f32 / 100.0,
            charging_cycles: 0,
        }
    }

    pub fn charge(&mut self) {
        self.battery_level = 1.0;
        self.charging_cycles = self.charging_cycles.saturating_add(1);
    }

    pub fn battery_level_percent(&self) -> u32 {
        (self.battery_level.clamp(0.0, 1.0) * 100.0).round() as u32
    }

    pub fn battery_health_percent(&self) -> u32 {
        let health = 1.0 - (self.charging_cycles as f32 / 10_000.0);
        (health.clamp(0.0, 1.0) * 100.0).round() as u32
    }
}

impl Car for TeslaRoadster {
    fn prepare_for_driving(&mut self) {
        // Matches the C# example: preparing == charging.
        self.charge();
    }

    fn name(&self) -> &str {
        self.base.name()
    }
}
