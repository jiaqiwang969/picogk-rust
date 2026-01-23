// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_06/chapter_06.cs`.
//
// Demonstrates how C# interfaces map to Rust traits, including implementing multiple traits on
// the same type.

use coding4engineers::chapter06::interfaces::{
    Car, ElectricCar, PoweredObject, TeslaRoadster, Toaster,
};

fn main() {
    let mut toaster = Toaster::default();
    println!("Toaster on? {}", toaster.is_on());
    toaster.turn_on();
    println!("Toaster on? {}", toaster.is_on());

    let mut car = ElectricCar::new("Unnamed Electric Car", 25);
    println!(
        "Car: {} ({}%), running={}",
        car.name(),
        car.battery_level_percent(),
        car.is_running()
    );
    car.prepare_for_driving();
    println!(
        "After prepare: {} ({}%), running={}",
        car.name(),
        car.battery_level_percent(),
        car.is_running()
    );

    let mut roadster = TeslaRoadster::new("Roadster", 0);
    println!(
        "Roadster: {} ({}%), running={}",
        roadster.name(),
        roadster.battery_level_percent(),
        roadster.is_running()
    );
    roadster.prepare_for_driving();
    println!(
        "After prepare: {} ({}%), running={}",
        roadster.name(),
        roadster.battery_level_percent(),
        roadster.is_running()
    );
}
