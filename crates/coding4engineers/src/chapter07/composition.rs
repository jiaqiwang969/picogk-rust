// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_07/chapter_07.cs`.
//
// This chapter is about composition ("has-a") relationships:
// - Airplane has wings, a fuselage, a tail.
// - A wing has an engine and knows whether it is the left or right wing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WingSide {
    Left,
    Right,
}

#[derive(Debug, Default, Clone)]
pub struct Engine;

#[derive(Debug, Clone)]
pub struct Wing {
    side: WingSide,
    engine: Engine,
}

impl Wing {
    pub fn new(side: WingSide) -> Self {
        Self {
            side,
            engine: Engine,
        }
    }

    pub fn side(&self) -> WingSide {
        self.side
    }

    #[allow(dead_code)]
    pub fn engine(&self) -> &Engine {
        &self.engine
    }
}

#[derive(Debug, Default, Clone)]
pub struct Fuselage;

#[derive(Debug, Default, Clone)]
pub struct Tail;

#[derive(Debug, Clone)]
pub struct Airplane {
    wing_left: Wing,
    wing_right: Wing,
    fuselage: Fuselage,
    tail: Tail,
}

impl Default for Airplane {
    fn default() -> Self {
        Self::new()
    }
}

impl Airplane {
    pub fn new() -> Self {
        Self {
            wing_left: Wing::new(WingSide::Left),
            wing_right: Wing::new(WingSide::Right),
            fuselage: Fuselage,
            tail: Tail,
        }
    }

    pub fn wing_left(&self) -> &Wing {
        &self.wing_left
    }

    pub fn wing_right(&self) -> &Wing {
        &self.wing_right
    }

    #[allow(dead_code)]
    pub fn fuselage(&self) -> &Fuselage {
        &self.fuselage
    }

    #[allow(dead_code)]
    pub fn tail(&self) -> &Tail {
        &self.tail
    }
}
