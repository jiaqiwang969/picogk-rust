use std::collections::HashSet;

use quasi_crystals::aperiodic_tiling::prelude::*;
use shapekernel::LocalFrame;

#[test]
fn first_and_second_generation_tile_counts_match_upstream_helpers() -> picogk::Result<()> {
    let first = QuasiCrystal::first_generation_tiles()?;
    assert_eq!(first.len(), 20);

    let second = QuasiCrystal::second_generation_tiles()?;
    assert_eq!(second.len(), 12);
    Ok(())
}

#[test]
fn quasi_crystal_gen1_is_deduplicated_by_rounded_centre() -> picogk::Result<()> {
    let initial = quasi_tile_01(LocalFrame::new(), 20.0);
    let qc = QuasiCrystal::new_from_tiles(2, vec![initial])?;

    assert_eq!(qc.generation_count(), 2);
    assert_eq!(qc.tile_generation(0)?.len(), 1);

    let gen1 = qc.tile_generation(1)?;
    assert!(!gen1.is_empty());

    let mut keys: HashSet<[i32; 3]> = HashSet::new();
    let scale = 10_000.0_f32;
    for t in gen1 {
        let c = t.rounded_centre();
        let key = [
            (c.x * scale).round() as i32,
            (c.y * scale).round() as i32,
            (c.z * scale).round() as i32,
        ];
        assert!(keys.insert(key), "duplicate rounded centre found: {key:?}");
    }

    Ok(())
}

#[cfg(not(feature = "no-native"))]
#[test]
fn wireframe_voxels_are_non_empty() -> picogk::Result<()> {
    let _lib = picogk::Library::init(0.5)?;

    let n_generations = 2usize;
    let initial_tile = quasi_tile_02(LocalFrame::new(), 50.0);
    let crystal = QuasiCrystal::new_from_tiles(n_generations, vec![initial_tile])?;

    let vox = crystal.vox_get_wireframe(n_generations - 1, 1.0)?;
    assert!(
        vox.volume_mm3() > 0.0,
        "expected positive volume for wireframe voxels"
    );

    Ok(())
}
