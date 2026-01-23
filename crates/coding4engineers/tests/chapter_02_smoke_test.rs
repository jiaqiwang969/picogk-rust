use coding4engineers::chapter02::tesla_roadster::TeslaRoadster;

#[test]
fn chapter_02_tesla_roadster_basic_state_updates() {
    let mut car = TeslaRoadster::default();
    assert_eq!(car.name(), "Poor anonymous car");
    assert_eq!(car.battery_level_percent(), 0);
    assert_eq!(car.battery_health_percent(), 100);

    car.charge();
    assert_eq!(car.battery_level_percent(), 100);

    // Health decreases slowly (10000 charge cycles -> 0%).
    for _ in 0..99 {
        car.charge();
    }
    assert_eq!(car.battery_health_percent(), 99);
}
