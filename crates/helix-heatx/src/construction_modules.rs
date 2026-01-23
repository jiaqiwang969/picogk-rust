//! Small construction helpers ported from the upstream C# project.
use picogk::{Lattice, Voxels};
use shapekernel::modulations::SurfaceModulation;
use shapekernel::prelude::*;
use shapekernel::utils::vec_operations;

/// Simple thread reinforcement (adds material) based on a modulated pipe.
pub struct ThreadReinforcement {
    frame: LocalFrame,
    length_mm: f32,
    inner_radius_mm: f32,
    outer_radius_mm: f32,
}

impl ThreadReinforcement {
    pub fn new(
        frame: LocalFrame,
        length_mm: f32,
        inner_radius_mm: f32,
        outer_radius_mm: f32,
    ) -> Self {
        Self {
            frame,
            length_mm,
            inner_radius_mm,
            outer_radius_mm,
        }
    }

    pub fn vox_construct(&self) -> picogk::Result<Voxels> {
        let inner = self.inner_radius_mm;
        let outer = self.outer_radius_mm;

        let inner_mod = SurfaceModulation::new_func(move |_, _| inner);
        let outer_mod = SurfaceModulation::new_func(move |_, lr| {
            // Ported from upstream `ThreadReinforcement.fGetOuterRadius`.
            let mut r = outer;
            if lr > 0.75 {
                r = outer - (outer - inner + 1.0) * (lr - 0.75);
            }
            r
        });

        let mut pipe = BasePipe::new(self.frame, self.length_mm, inner, outer);
        pipe.set_radius(inner_mod, outer_mod);
        pipe.vox_construct()
    }
}

/// Dummy screw hole cutter used for post-processing cutouts.
pub struct ScrewHole {
    frame: LocalFrame,
    length_mm: f32,
    core_radius_mm: f32,
    head_length_mm: f32,
    head_radius_mm: f32,
}

impl ScrewHole {
    pub fn new(
        frame: LocalFrame,
        length_mm: f32,
        core_radius_mm: f32,
        head_length_mm: f32,
        head_radius_mm: f32,
    ) -> Self {
        Self {
            frame,
            length_mm,
            core_radius_mm,
            head_length_mm,
            head_radius_mm,
        }
    }

    pub fn vox_construct(&self) -> picogk::Result<Voxels> {
        let mut lattice = Lattice::new()?;
        let dir = self.frame.local_z();

        // Head
        let pt1 = self.frame.position();
        let pt0 = pt1 + dir * self.head_length_mm;

        // Thread (simplified: tapered tip).
        let pt2 = self.frame.position() - dir * self.length_mm;
        let pt3 = pt2 - dir * (2.0 * self.core_radius_mm);

        lattice.add_beam_with_cap(pt0, pt1, self.head_radius_mm, self.head_radius_mm, false);
        lattice.add_beam_with_cap(pt2, pt1, self.core_radius_mm, self.core_radius_mm, false);
        lattice.add_beam_with_cap(pt2, pt3, self.core_radius_mm, 0.1, true);

        Voxels::from_lattice(&lattice)
    }
}

/// Helical thread cutter used to simulate post-production thread cutting.
pub struct ThreadCutter {
    frame: LocalFrame,
    length_mm: f32,
    max_radius_mm: f32,
    core_radius_mm: f32,
    slope_mm_per_turn: f32,
    phi_step_rad: f32,
}

impl ThreadCutter {
    pub fn new(
        frame: LocalFrame,
        length_mm: f32,
        max_radius_mm: f32,
        core_radius_mm: f32,
        slope_mm_per_turn: f32,
    ) -> Self {
        Self {
            frame,
            length_mm,
            max_radius_mm,
            core_radius_mm,
            slope_mm_per_turn,
            phi_step_rad: 0.005,
        }
    }

    pub fn vox_construct(&self) -> picogk::Result<Voxels> {
        let core =
            BaseCylinder::new(self.frame, self.length_mm, self.core_radius_mm).vox_construct()?;
        let bounding =
            BaseCylinder::new(self.frame, self.length_mm, self.max_radius_mm).vox_construct()?;

        let turns = self.length_mm / self.slope_mm_per_turn;
        let beam1 = 0.5 * self.slope_mm_per_turn;
        let beam2 = 0.1;

        let mut lattice = Lattice::new()?;
        let max_phi = turns * 2.0 * std::f32::consts::PI;
        let mut phi = 0.0f32;
        while phi <= max_phi {
            let ds = phi / (2.0 * std::f32::consts::PI) * self.slope_mm_per_turn;
            let rel1 = vec_operations::cyl_point(self.core_radius_mm, phi, ds);
            let rel2 = vec_operations::cyl_point(self.max_radius_mm, phi, ds);
            let pt1 = vec_operations::translate_point_onto_frame(&self.frame, rel1);
            let pt2 = vec_operations::translate_point_onto_frame(&self.frame, rel2);

            lattice.add_beam_with_cap(pt1, pt2, beam1, beam2, false);
            phi += self.phi_step_rad;
        }

        let thread_lattice = Voxels::from_lattice(&lattice)?;
        let mut vox_thread = core;
        vox_thread.bool_add(&thread_lattice);
        vox_thread.bool_intersect(&bounding);
        Ok(vox_thread)
    }
}
