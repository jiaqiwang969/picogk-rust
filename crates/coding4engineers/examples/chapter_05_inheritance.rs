// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_05/chapter_05.cs`.
//
// Demonstrates an "abstract base class" style API in Rust via a trait + dynamic dispatch.

fn main() {
    use coding4engineers::chapter05::inheritance::{Car, TeslaRoadster};

    // Static dispatch: we can call Tesla-specific API.
    let mut starman = TeslaRoadster::new("Starman", 42);
    println!(
        "Before: {} ({}%)",
        starman.name(),
        starman.battery_level_percent()
    );
    starman.prepare_for_driving();
    println!(
        "After prepare: {} ({}%)",
        starman.name(),
        starman.battery_level_percent()
    );

    // Dynamic dispatch: "abstract base class" style usage.
    let mut cars: Vec<Box<dyn Car>> = vec![
        Box::new(TeslaRoadster::default()),
        Box::new(TeslaRoadster::new("Fleet car", 10)),
    ];
    for car in &cars {
        println!("Fleet member: {}", car.name());
    }
    for car in &mut cars {
        car.prepare_for_driving();
    }
}
