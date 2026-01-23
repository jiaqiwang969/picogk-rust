use coding4engineers::chapter05::inheritance::{Car, TeslaRoadster};

#[test]
fn chapter_05_prepare_for_driving_charges() {
    let mut car = TeslaRoadster::new("Test", 0);
    assert_eq!(car.battery_level_percent(), 0);

    car.prepare_for_driving();
    assert_eq!(car.battery_level_percent(), 100);

    // Battery health decreases slowly (10000 charge cycles -> 0%).
    for _ in 0..99 {
        car.prepare_for_driving();
    }
    assert_eq!(car.battery_health_percent(), 99);
}

#[test]
fn chapter_05_dyn_dispatch_works() {
    let mut cars: Vec<Box<dyn Car>> = vec![
        Box::new(TeslaRoadster::default()),
        Box::new(TeslaRoadster::new("Fleet", 10)),
    ];

    for car in &mut cars {
        car.prepare_for_driving();
    }

    assert_eq!(cars[0].name(), "Unnamed Tesla Roadster");
    assert_eq!(cars[1].name(), "Fleet");
}
