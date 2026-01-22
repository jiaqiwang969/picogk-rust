use nalgebra::Vector3;

use super::robinson_triangle::RobinsonTriangle;

/// Golden ratio-related constant used by the subdivision rules.
///
/// Matches upstream: `(sqrt(5) - 1) / 2` (≈ 0.618).
const PSI: f32 = 0.618_034_f32;

#[derive(Debug, Clone, Copy)]
pub struct SmallRhombicTile {
    tri_01: RobinsonTriangle,
    tri_02: RobinsonTriangle,
}

impl SmallRhombicTile {
    pub fn new(tri: RobinsonTriangle) -> Self {
        Self {
            tri_01: tri,
            tri_02: tri.flipped(),
        }
    }

    fn inflated(&self) -> Vec<SubDTile> {
        let mut out = Vec::with_capacity(4);

        // First triangle
        let d = self.tri_01.b + PSI * (self.tri_01.a - self.tri_01.b);
        out.push(SubDTile::Small(Self::new(RobinsonTriangle::new(
            d,
            self.tri_01.c,
            self.tri_01.a,
        ))));
        out.push(SubDTile::Large(LargeRhombicTile::new(
            RobinsonTriangle::new(self.tri_01.c, d, self.tri_01.b),
        )));

        // Second (flipped) triangle
        let d = self.tri_02.b + PSI * (self.tri_02.a - self.tri_02.b);
        out.push(SubDTile::Small(Self::new(RobinsonTriangle::new(
            d,
            self.tri_02.c,
            self.tri_02.a,
        ))));
        out.push(SubDTile::Large(LargeRhombicTile::new(
            RobinsonTriangle::new(self.tri_02.c, d, self.tri_02.b),
        )));

        out
    }

    fn vertices(&self) -> [Vector3<f32>; 4] {
        [self.tri_01.a, self.tri_01.b, self.tri_01.c, self.tri_02.b]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LargeRhombicTile {
    tri_01: RobinsonTriangle,
    tri_02: RobinsonTriangle,
}

impl LargeRhombicTile {
    pub fn new(tri: RobinsonTriangle) -> Self {
        Self {
            tri_01: tri,
            tri_02: tri.flipped(),
        }
    }

    fn inflated(&self) -> Vec<SubDTile> {
        let mut out = Vec::with_capacity(6);

        // First triangle
        let d = self.tri_01.a + PSI * (self.tri_01.b - self.tri_01.a);
        let e = self.tri_01.a + PSI * (self.tri_01.c - self.tri_01.a);

        out.push(SubDTile::Large(Self::new(RobinsonTriangle::new(
            e,
            d,
            self.tri_01.a,
        ))));
        out.push(SubDTile::Small(SmallRhombicTile::new(
            RobinsonTriangle::new(d, e, self.tri_01.b),
        )));
        out.push(SubDTile::Large(Self::new(RobinsonTriangle::new(
            self.tri_01.c,
            e,
            self.tri_01.b,
        ))));

        // Second (flipped) triangle
        let d = self.tri_02.a + PSI * (self.tri_02.b - self.tri_02.a);
        let e = self.tri_02.a + PSI * (self.tri_02.c - self.tri_02.a);

        out.push(SubDTile::Large(Self::new(RobinsonTriangle::new(
            e,
            d,
            self.tri_02.a,
        ))));
        out.push(SubDTile::Small(SmallRhombicTile::new(
            RobinsonTriangle::new(d, e, self.tri_02.b),
        )));
        out.push(SubDTile::Large(Self::new(RobinsonTriangle::new(
            self.tri_02.c,
            e,
            self.tri_02.b,
        ))));

        out
    }

    fn vertices(&self) -> [Vector3<f32>; 4] {
        [self.tri_01.a, self.tri_01.b, self.tri_01.c, self.tri_02.b]
    }
}

/// Finite set of tiles used by the Penrose subdivision rules.
#[derive(Debug, Clone, Copy)]
pub enum SubDTile {
    Small(SmallRhombicTile),
    Large(LargeRhombicTile),
}

impl SubDTile {
    pub fn inflated_sub_tiles(&self) -> Vec<SubDTile> {
        match self {
            SubDTile::Small(t) => t.inflated(),
            SubDTile::Large(t) => t.inflated(),
        }
    }

    pub fn tile_vertices(&self) -> [Vector3<f32>; 4] {
        match self {
            SubDTile::Small(t) => t.vertices(),
            SubDTile::Large(t) => t.vertices(),
        }
    }
}
