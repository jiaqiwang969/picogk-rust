use coding4engineers::chapter07::composition::{Airplane, WingSide};

#[test]
fn chapter_07_airplane_has_left_and_right_wings() {
    let airplane = Airplane::new();
    assert_eq!(airplane.wing_left().side(), WingSide::Left);
    assert_eq!(airplane.wing_right().side(), WingSide::Right);
}
