use std::collections::HashSet;

use picogk::{Lattice, Library, Voxels};

use shapekernel::LocalFrame;

use super::icosehedral_face::IcosehedralFace;
use super::quasi_tile::{QuasiTile, QuasiTilePreviewFace};
use super::quasi_tile_inflation::inflated_face;
use super::quasi_tile_types::{quasi_tile_01, quasi_tile_04};

/// Quasi-crystal grown by repeated quasi-tile inflation.
///
/// Ported from `LEAP71_QuasiCrystals/QuasiCrystal/QuasiCrystal.cs`.
#[derive(Debug, Clone)]
pub struct QuasiCrystal {
    tile_generations: Vec<Vec<QuasiTile>>,
}

impl QuasiCrystal {
    /// Create a quasi-crystal with an initial set of tiles from which new generations are grown.
    ///
    /// Each generation (except generation 0) is de-duplicated by `QuasiTile::rounded_centre()`.
    pub fn new_from_tiles(
        n_generations: usize,
        initial_tiles: Vec<QuasiTile>,
    ) -> picogk::Result<Self> {
        if n_generations == 0 {
            return Err(picogk::Error::OperationFailed(
                "n_generations must be at least 1".to_string(),
            ));
        }

        let mut tile_generations: Vec<Vec<QuasiTile>> = Vec::with_capacity(n_generations);
        tile_generations.push(initial_tiles);

        // Grow generations (i >= 1).
        for i in 1..n_generations {
            let mut inflated: Vec<QuasiTile> = Vec::new();
            for tile in &tile_generations[i - 1] {
                for face in tile.faces() {
                    inflated.extend(inflated_face(face)?);
                }
            }

            tile_generations.push(Self::deduplicate_tiles(inflated));
        }

        Ok(Self { tile_generations })
    }

    /// Create a quasi-crystal with an initial icosahedral face from which new generations are grown.
    ///
    /// Each generation (except generation 0) is de-duplicated by `QuasiTile::rounded_centre()`.
    pub fn new_from_face(
        n_generations: usize,
        initial_face: IcosehedralFace,
    ) -> picogk::Result<Self> {
        if n_generations == 0 {
            return Err(picogk::Error::OperationFailed(
                "n_generations must be at least 1".to_string(),
            ));
        }

        let mut tile_generations: Vec<Vec<QuasiTile>> = Vec::with_capacity(n_generations);
        tile_generations.push(inflated_face(&initial_face)?);

        // Grow generations (i >= 1).
        for i in 1..n_generations {
            let mut inflated: Vec<QuasiTile> = Vec::new();
            for tile in &tile_generations[i - 1] {
                for face in tile.faces() {
                    inflated.extend(inflated_face(face)?);
                }
            }

            tile_generations.push(Self::deduplicate_tiles(inflated));
        }

        Ok(Self { tile_generations })
    }

    pub fn generation_count(&self) -> usize {
        self.tile_generations.len()
    }

    /// Returns the tiles of a given generation.
    pub fn tile_generation(&self, gen: usize) -> picogk::Result<&[QuasiTile]> {
        self.tile_generations
            .get(gen)
            .map(|v| v.as_slice())
            .ok_or_else(|| {
                picogk::Error::OperationFailed(format!(
                    "Generation not found (requested {gen}, have {})",
                    self.tile_generations.len()
                ))
            })
    }

    /// Visualize the quasi-tiles of a given generation.
    pub fn preview_generation(
        &self,
        gen: usize,
        preview_face: QuasiTilePreviewFace,
    ) -> picogk::Result<()> {
        let tiles = self.tile_generation(gen)?;
        Library::log(format!("Number of Tiles = {}.", tiles.len()))?;
        for tile in tiles {
            tile.preview(preview_face)?;
        }
        Ok(())
    }

    /// Construct a lattice wireframe from the quasi tiles of a given generation.
    pub fn vox_get_wireframe(&self, gen: usize, beam_r: f32) -> picogk::Result<Voxels> {
        let tiles = self.tile_generation(gen)?;
        let mut lattice = Lattice::new()?;

        for tile in tiles {
            for face in tile.faces() {
                lattice.add_beam(face.pt1, face.pt2, beam_r, beam_r);
                lattice.add_beam(face.pt2, face.pt3, beam_r, beam_r);
                lattice.add_beam(face.pt3, face.pt4, beam_r, beam_r);
                lattice.add_beam(face.pt4, face.pt1, beam_r, beam_r);
            }
        }

        Voxels::from_lattice(&lattice)
    }

    /// Returns a hard-coded initial set of tiles that can serve as starting condition to tile growth.
    pub fn first_generation_tiles() -> picogk::Result<Vec<QuasiTile>> {
        let face_side = 20.0_f32;

        // first row
        let tile_000 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_001 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_002 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_003 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_004 = quasi_tile_01(LocalFrame::new(), face_side);

        tile_001.attach_to_other_quasi_tile(0, &tile_000, 1, false)?;
        tile_002.attach_to_other_quasi_tile(0, &tile_001, 1, false)?;
        tile_003.attach_to_other_quasi_tile(0, &tile_002, 1, false)?;
        tile_004.attach_to_other_quasi_tile(1, &tile_000, 0, false)?;

        // second row
        let mut tile_005 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_006 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_007 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_008 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_009 = quasi_tile_01(LocalFrame::new(), face_side);

        tile_005.attach_to_other_quasi_tile(0, &tile_000, 2, false)?;
        tile_006.attach_to_other_quasi_tile(0, &tile_001, 2, false)?;
        tile_007.attach_to_other_quasi_tile(0, &tile_002, 2, false)?;
        tile_008.attach_to_other_quasi_tile(0, &tile_003, 2, false)?;
        tile_009.attach_to_other_quasi_tile(0, &tile_004, 2, false)?;

        // third row
        let mut tile_010 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_011 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_012 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_013 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_014 = quasi_tile_01(LocalFrame::new(), face_side);

        tile_010.attach_to_other_quasi_tile(0, &tile_005, 1, false)?;
        tile_011.attach_to_other_quasi_tile(0, &tile_006, 1, false)?;
        tile_012.attach_to_other_quasi_tile(0, &tile_007, 1, false)?;
        tile_013.attach_to_other_quasi_tile(0, &tile_008, 1, false)?;
        tile_014.attach_to_other_quasi_tile(0, &tile_009, 1, false)?;

        // fourth row
        let mut tile_015 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_016 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_017 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_018 = quasi_tile_01(LocalFrame::new(), face_side);
        let mut tile_019 = quasi_tile_01(LocalFrame::new(), face_side);

        tile_015.attach_to_other_quasi_tile(0, &tile_010, 2, false)?;
        tile_016.attach_to_other_quasi_tile(0, &tile_011, 2, false)?;
        tile_017.attach_to_other_quasi_tile(0, &tile_012, 2, false)?;
        tile_018.attach_to_other_quasi_tile(0, &tile_013, 2, false)?;
        tile_019.attach_to_other_quasi_tile(0, &tile_014, 2, false)?;

        Ok(vec![
            tile_000, tile_001, tile_002, tile_003, tile_004, tile_005, tile_006, tile_007,
            tile_008, tile_009, tile_010, tile_011, tile_012, tile_013, tile_014, tile_015,
            tile_016, tile_017, tile_018, tile_019,
        ])
    }

    /// Returns a hard-coded secondary set of tiles.
    pub fn second_generation_tiles() -> picogk::Result<Vec<QuasiTile>> {
        let face_side = 20.0_f32;
        let first = Self::first_generation_tiles()?;

        let mut tile_100 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_101 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_102 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_103 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_104 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_105 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_106 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_107 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_108 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_109 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_110 = quasi_tile_04(LocalFrame::new(), face_side);
        let mut tile_111 = quasi_tile_04(LocalFrame::new(), face_side);

        tile_100.attach_to_other_quasi_tile(1, &first[0], 4, false)?;
        tile_101.attach_to_other_quasi_tile(1, &first[0], 5, false)?;
        tile_102.attach_to_other_quasi_tile(1, &first[1], 5, false)?;
        tile_103.attach_to_other_quasi_tile(1, &first[2], 5, false)?;
        tile_104.attach_to_other_quasi_tile(1, &first[3], 5, false)?;
        tile_105.attach_to_other_quasi_tile(1, &first[4], 5, false)?;
        tile_106.attach_to_other_quasi_tile(1, &first[15], 5, false)?;
        tile_107.attach_to_other_quasi_tile(1, &first[16], 5, false)?;
        tile_108.attach_to_other_quasi_tile(1, &first[17], 5, false)?;
        tile_109.attach_to_other_quasi_tile(1, &first[18], 5, false)?;
        tile_110.attach_to_other_quasi_tile(1, &first[19], 5, false)?;
        tile_111.attach_to_other_quasi_tile(1, &first[19], 3, false)?;

        Ok(vec![
            tile_100, tile_101, tile_102, tile_103, tile_104, tile_105, tile_106, tile_107,
            tile_108, tile_109, tile_110, tile_111,
        ])
    }

    fn deduplicate_tiles(sub_tiles: Vec<QuasiTile>) -> Vec<QuasiTile> {
        let mut seen: HashSet<[i32; 3]> = HashSet::new();
        let mut out: Vec<QuasiTile> = Vec::new();

        let scale = 10_000.0_f32;
        for tile in sub_tiles {
            let c = tile.rounded_centre();
            let key = [
                (c.x * scale).round() as i32,
                (c.y * scale).round() as i32,
                (c.z * scale).round() as i32,
            ];
            if seen.insert(key) {
                out.push(tile);
            }
        }

        out
    }
}
