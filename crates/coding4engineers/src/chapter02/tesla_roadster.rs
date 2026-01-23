// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_02/chapter_02.cs` (TeslaRoadster).
//
// This chapter is about basic class/instance state, default arguments, and methods.
// In Rust we typically model "default arguments" via `Default` and/or builder methods.

#[derive(Debug, Clone)]
pub struct TeslaRoadster {
    battery_level: f32, // 0..1
    charging_cycles: u32,
    name: String,
}

impl Default for TeslaRoadster {
    fn default() -> Self {
        Self::new("Poor anonymous car", 0)
    }
}

impl TeslaRoadster {
    pub fn new(name: impl Into<String>, percent_full: u32) -> Self {
        let percent_full = percent_full.min(100);
        Self {
            battery_level: percent_full as f32 / 100.0,
            charging_cycles: 0,
            name: name.into(),
        }
    }

    pub fn charge(&mut self) {
        self.battery_level = 1.0;
        self.charging_cycles = self.charging_cycles.saturating_add(1);
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn battery_level_percent(&self) -> u32 {
        percent_from_ratio(self.battery_level)
    }

    pub fn battery_health_percent(&self) -> u32 {
        let health = 1.0 - (self.charging_cycles as f32 / 10_000.0);
        percent_from_ratio(health)
    }
}

fn percent_from_ratio(r: f32) -> u32 {
    (r.clamp(0.0, 1.0) * 100.0).round() as u32
}
