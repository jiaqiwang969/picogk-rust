// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_02/chapter_02.cs` (TeslaRoadster demo).

use coding4engineers::chapter02::tesla_roadster::TeslaRoadster;

fn main() {
    let mut car = TeslaRoadster::default();
    println!("Name: {}", car.name());
    println!("Battery level: {}%", car.battery_level_percent());
    println!("Battery health: {}%", car.battery_health_percent());

    car.charge();
    println!("After charge:");
    println!("Battery level: {}%", car.battery_level_percent());
    println!("Battery health: {}%", car.battery_health_percent());

    let sport = TeslaRoadster::new("Starman", 42);
    println!(
        "Custom: {} ({}%)",
        sport.name(),
        sport.battery_level_percent()
    );
}
