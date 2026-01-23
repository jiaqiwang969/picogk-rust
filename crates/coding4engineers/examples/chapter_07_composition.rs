// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_07/chapter_07.cs`.
//
// Demonstrates basic composition ("has-a") relationships in Rust structs.

use coding4engineers::chapter07::composition::{Airplane, WingSide};

fn main() {
    let airplane = Airplane::new();

    println!("Left wing side: {:?}", airplane.wing_left().side());
    println!("Right wing side: {:?}", airplane.wing_right().side());

    assert_eq!(airplane.wing_left().side(), WingSide::Left);
    assert_eq!(airplane.wing_right().side(), WingSide::Right);
}
