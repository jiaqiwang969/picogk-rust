// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_06/chapter_06.cs`.
//
// This chapter shows interfaces (C#) and how to model them in Rust:
// - C# interface  -> Rust trait
// - multiple inheritance (class + interfaces) -> struct + trait impls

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

pub trait PoweredObject {
    fn turn_on(&mut self);
    fn turn_off(&mut self);
}

pub trait Car {
    fn prepare_for_driving(&mut self);
    fn name(&self) -> &str;
}

#[derive(Debug, Default, Clone)]
pub struct Toaster {
    on: bool,
}

impl Toaster {
    pub fn is_on(&self) -> bool {
        self.on
    }
}

impl PoweredObject for Toaster {
    fn turn_on(&mut self) {
        self.on = true;
    }

    fn turn_off(&mut self) {
        self.on = false;
    }
}

#[derive(Debug, Clone)]
pub struct ElectricCar {
    base: CarBase,
    running: bool,
    battery_level: f32, // 0..1
    charging_cycles: u32,
}

impl Default for ElectricCar {
    fn default() -> Self {
        Self::new("Unnamed Electric Car", 0)
    }
}

impl ElectricCar {
    pub fn new(name: impl Into<String>, percent_full: u32) -> Self {
        let percent_full = percent_full.min(100);
        Self {
            base: CarBase::new(name),
            running: false,
            battery_level: percent_full as f32 / 100.0,
            charging_cycles: 0,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn charge(&mut self) {
        // Matches the C# example: charging turns the car off.
        self.turn_off();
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

impl PoweredObject for ElectricCar {
    fn turn_on(&mut self) {
        self.running = true;
    }

    fn turn_off(&mut self) {
        self.running = false;
    }
}

impl Car for ElectricCar {
    fn prepare_for_driving(&mut self) {
        // Matches the C# example: prepare == charge + turn on.
        self.charge();
        self.turn_on();
    }

    fn name(&self) -> &str {
        self.base.name()
    }
}

/// In the C# tutorial, `TeslaRoadster` derives from `ElectricCar` but adds no new behavior.
/// In Rust we model this as a thin wrapper (newtype).
#[derive(Debug, Clone)]
pub struct TeslaRoadster {
    inner: ElectricCar,
}

impl Default for TeslaRoadster {
    fn default() -> Self {
        Self::new("Unnamed Tesla Roadster", 0)
    }
}

impl TeslaRoadster {
    pub fn new(name: impl Into<String>, percent_full: u32) -> Self {
        Self {
            inner: ElectricCar::new(name, percent_full),
        }
    }

    pub fn battery_level_percent(&self) -> u32 {
        self.inner.battery_level_percent()
    }

    pub fn battery_health_percent(&self) -> u32 {
        self.inner.battery_health_percent()
    }

    pub fn is_running(&self) -> bool {
        self.inner.is_running()
    }
}

impl PoweredObject for TeslaRoadster {
    fn turn_on(&mut self) {
        self.inner.turn_on();
    }

    fn turn_off(&mut self) {
        self.inner.turn_off();
    }
}

impl Car for TeslaRoadster {
    fn prepare_for_driving(&mut self) {
        self.inner.prepare_for_driving();
    }

    fn name(&self) -> &str {
        self.inner.name()
    }
}
