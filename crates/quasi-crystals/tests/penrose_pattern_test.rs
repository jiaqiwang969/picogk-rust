use std::collections::HashSet;

use nalgebra::Vector3;

use quasi_crystals::aperiodic_tiling::prelude::*;

#[test]
fn penrose_generation0_has_5_tiles() {
    let p = PenrosePattern::new(1, 20.0);
    assert_eq!(p.generations(), 1);
    assert_eq!(p.generation(0).unwrap().len(), 5);
}

#[test]
fn penrose_generation1_is_deduplicated_by_rounded_centres() {
    let p = PenrosePattern::new(2, 20.0);

    let tiles = p.generation(1).unwrap();
    assert!(!tiles.is_empty());
    // Gen0 has 5 large rhombi; each inflates to 6 tiles => 30 raw candidates.
    assert!(tiles.len() <= 30);

    let mut seen: HashSet<[i32; 3]> = HashSet::new();
    for tile in tiles {
        let v = tile.tile_vertices();
        let centre = (v[0] + v[1] + v[2] + v[3]) / 4.0;
        let key = round_key(centre, 2);
        assert!(seen.insert(key), "duplicate centre key: {:?}", key);
    }
}

fn round_key(v: Vector3<f32>, decimals: u32) -> [i32; 3] {
    let scale = 10.0_f32.powi(decimals as i32);
    [
        (v.x * scale).round() as i32,
        (v.y * scale).round() as i32,
        (v.z * scale).round() as i32,
    ]
}
