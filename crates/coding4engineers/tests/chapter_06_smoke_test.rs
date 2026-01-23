use coding4engineers::chapter06::interfaces::{
    Car, ElectricCar, PoweredObject, TeslaRoadster, Toaster,
};

#[test]
fn chapter_06_toaster_power_cycle() {
    let mut toaster = Toaster::default();
    assert!(!toaster.is_on());
    toaster.turn_on();
    assert!(toaster.is_on());
    toaster.turn_off();
    assert!(!toaster.is_on());
}

#[test]
fn chapter_06_electric_car_prepare_charges_and_turns_on() {
    let mut car = ElectricCar::new("Test", 0);
    assert_eq!(car.battery_level_percent(), 0);
    assert!(!car.is_running());

    car.prepare_for_driving();
    assert_eq!(car.battery_level_percent(), 100);
    assert!(car.is_running());
}

#[test]
fn chapter_06_tesla_roadster_delegates_traits() {
    let mut car = TeslaRoadster::new("Roadster", 10);
    assert_eq!(car.name(), "Roadster");
    assert_eq!(car.battery_level_percent(), 10);
    assert!(!car.is_running());

    car.turn_on();
    assert!(car.is_running());

    car.turn_off();
    assert!(!car.is_running());

    car.prepare_for_driving();
    assert_eq!(car.battery_level_percent(), 100);
    assert!(car.is_running());
}
