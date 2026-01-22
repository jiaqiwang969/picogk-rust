use nalgebra::Vector3;
use picogk::Vector3Ext;

use shapekernel::utils::vec_operations;
use shapekernel::LocalFrame;

/// Connector types used to enforce aperiodic matching rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcosehedralFaceType {
    Arrow,
    Triangle,
    Line,
}

/// Defines how the rhombic face is positioned on the given frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcosehedralFaceDef {
    Centre,
    ShortAxis,
    LongAxis,
}

/// Rhombic face (named after its appearance in regular icosahedrons).
///
/// Ported from `LEAP71_QuasiCrystals/QuasiCrystal/IcosahedralFace.cs`
/// (note: upstream type name is spelled `IcosehedralFace`).
#[derive(Debug, Clone, Copy)]
pub struct IcosehedralFace {
    pub pt1: Vector3<f32>,
    pub pt2: Vector3<f32>,
    pub pt3: Vector3<f32>,
    pub pt4: Vector3<f32>,
    pub long_axis: Vector3<f32>,
    pub short_axis: Vector3<f32>,
    pub centre: Vector3<f32>,
    pub connector: IcosehedralFaceType,
}

impl IcosehedralFace {
    /// Create a new face.
    pub fn new(
        frame: LocalFrame,
        def: IcosehedralFaceDef,
        connector: IcosehedralFaceType,
        side_mm: f32,
    ) -> Self {
        // acos(1/sqrt(5)) (upstream `m_fPsi`)
        let psi = 1.107_148_7_f32;

        let pointer = side_mm * Vector3::x();
        let pointer_01 = vec_operations::rotate_around_axis(pointer, -0.5 * psi, Vector3::z());
        let pointer_02 = vec_operations::rotate_around_axis(pointer, 0.5 * psi, Vector3::z());

        // Build vertices in local coordinates.
        let mut pt1 = Vector3::zeros();
        let mut pt2 = pt1 + pointer_01;
        let mut pt3 = pt2 + pointer_02;
        let mut pt4 = pt3 - pointer_01;

        // Transform onto the provided frame.
        match def {
            IcosehedralFaceDef::Centre => {
                let centre = pt1 + 0.5 * (pt3 - pt1);
                pt1 -= centre;
                pt2 -= centre;
                pt3 -= centre;
                pt4 -= centre;

                pt1 = vec_operations::translate_point_onto_frame(&frame, pt1);
                pt2 = vec_operations::translate_point_onto_frame(&frame, pt2);
                pt3 = vec_operations::translate_point_onto_frame(&frame, pt3);
                pt4 = vec_operations::translate_point_onto_frame(&frame, pt4);
            }
            IcosehedralFaceDef::LongAxis => {
                let shift = pt1;
                pt1 -= shift;
                pt2 -= shift;
                pt3 -= shift;
                pt4 -= shift;

                pt1 = vec_operations::translate_point_onto_frame(&frame, pt1);
                pt2 = vec_operations::translate_point_onto_frame(&frame, pt2);
                pt3 = vec_operations::translate_point_onto_frame(&frame, pt3);
                pt4 = vec_operations::translate_point_onto_frame(&frame, pt4);
            }
            IcosehedralFaceDef::ShortAxis => {
                let centre = pt1 + 0.5 * (pt3 - pt1);
                pt1 -= centre;
                pt2 -= centre;
                pt3 -= centre;
                pt4 -= centre;

                let rot = (-90.0_f32).to_radians();
                pt1 = vec_operations::rotate_around_z(pt1, rot);
                pt2 = vec_operations::rotate_around_z(pt2, rot);
                pt3 = vec_operations::rotate_around_z(pt3, rot);
                pt4 = vec_operations::rotate_around_z(pt4, rot);

                let shift = pt2;
                pt1 -= shift;
                pt2 -= shift;
                pt3 -= shift;
                pt4 -= shift;

                pt1 = vec_operations::translate_point_onto_frame(&frame, pt1);
                pt2 = vec_operations::translate_point_onto_frame(&frame, pt2);
                pt3 = vec_operations::translate_point_onto_frame(&frame, pt3);
                pt4 = vec_operations::translate_point_onto_frame(&frame, pt4);
            }
        }

        let centre = pt1 + 0.5 * (pt3 - pt1);
        let long_axis = (pt3 - pt1).normalized();
        let short_axis = (pt4 - pt2).normalized();

        Self {
            pt1,
            pt2,
            pt3,
            pt4,
            long_axis,
            short_axis,
            centre,
            connector,
        }
    }

    /// Flip the two vertices that make up the long axis.
    pub fn flip_around_short_axis(&mut self) {
        let t1 = self.pt1;
        let t2 = self.pt2;
        let t3 = self.pt3;
        let t4 = self.pt4;

        self.pt1 = t3;
        self.pt2 = t2;
        self.pt3 = t1;
        self.pt4 = t4;
    }

    /// Flip the two vertices that make up the short axis.
    pub fn flip_around_long_axis(&mut self) {
        let t1 = self.pt1;
        let t2 = self.pt2;
        let t3 = self.pt3;
        let t4 = self.pt4;

        self.pt1 = t1;
        self.pt2 = t4;
        self.pt3 = t3;
        self.pt4 = t2;
    }

    /// Visualize the face boundary, long and short axis, and optionally the connector.
    pub fn preview(&self, show_connector: bool) -> picogk::Result<()> {
        let boundary = [self.pt1, self.pt2, self.pt3, self.pt4, self.pt1];
        let long_axis = [self.pt1, self.pt3];
        let short_axis = [self.pt2, self.pt4];

        let _ = shapekernel::sh::preview_line(&boundary, shapekernel::cp::clr_black())?;
        let _ = shapekernel::sh::preview_line(&long_axis, shapekernel::cp::clr_green())?;
        let _ = shapekernel::sh::preview_line(&short_axis, shapekernel::cp::clr_red())?;

        if !show_connector {
            return Ok(());
        }

        let mut lattice = picogk::Lattice::new()?;
        match self.connector {
            IcosehedralFaceType::Line => {
                let start = self.pt1 + 0.2 * (self.pt3 - self.pt1);
                let end = self.pt1 + 0.8 * (self.pt3 - self.pt1);
                lattice.add_beam(start, end, 0.5, 0.5);
                let _ = shapekernel::sh::preview_lattice(
                    lattice,
                    shapekernel::cp::clr_blue(),
                    0.9,
                    0.4,
                    0.7,
                )?;
            }
            IcosehedralFaceType::Arrow => {
                let start = self.pt2 + 0.2 * (self.pt4 - self.pt2);
                let end = self.pt2 + 0.8 * (self.pt4 - self.pt2);
                lattice.add_beam(start, end, 0.5, 0.5);

                let arrow1 = self.pt2 + 0.4 * (self.pt4 - self.pt2) + 0.2 * (self.pt3 - self.pt1);
                let arrow2 = self.pt2 + 0.4 * (self.pt4 - self.pt2) - 0.2 * (self.pt3 - self.pt1);
                lattice.add_beam(start, arrow1, 0.5, 0.5);
                lattice.add_beam(start, arrow2, 0.5, 0.5);

                let _ = shapekernel::sh::preview_lattice(
                    lattice,
                    shapekernel::cp::clr_red(),
                    0.9,
                    0.4,
                    0.7,
                )?;
            }
            IcosehedralFaceType::Triangle => {
                let start = self.pt2 + 0.2 * (self.pt4 - self.pt2);
                let end = self.pt2 + 0.8 * (self.pt4 - self.pt2);
                lattice.add_beam(start, end, 0.5, 0.5);

                let tri = self.pt2 + 0.5 * (self.pt4 - self.pt2) + 0.25 * (self.pt3 - self.pt1);
                lattice.add_beam(start, tri, 0.5, 0.5);
                lattice.add_beam(end, tri, 0.5, 0.5);

                let _ = shapekernel::sh::preview_lattice(
                    lattice,
                    shapekernel::cp::clr_billie(),
                    0.9,
                    0.4,
                    0.7,
                )?;
            }
        }

        Ok(())
    }
}
