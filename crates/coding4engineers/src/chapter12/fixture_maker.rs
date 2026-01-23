// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_12/chapter_12.cs`
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::{Vector2, Vector3};
use picogk::{BBox3, Error, Lattice, Result, Voxels};

use crate::chapter10::fixtures::ProgressReporter;

pub struct BasePlate {
    size_mm: Vector2<f32>,
    hole_spacing_mm: f32,
    hole_radius_mm: f32,
}

impl BasePlate {
    pub fn new(size_mm: Vector2<f32>, hole_spacing_mm: f32, hole_diameter_mm: f32) -> Self {
        Self {
            size_mm,
            hole_spacing_mm,
            hole_radius_mm: hole_diameter_mm * 0.5,
        }
    }

    pub fn does_fit(&self, vox_flange: &Voxels) -> bool {
        let bbox = vox_flange.bounding_box();
        let size = bbox.size();

        // TODO: try the other way around (90deg rotated), matching the C# comment.
        size.x <= self.size_mm.x && size.y <= self.size_mm.y
    }

    pub fn create_mountable_flange(&self, vox_flange: &Voxels) -> Result<Voxels> {
        if !self.does_fit(vox_flange) {
            return Err(Error::InvalidParameter(
                "Flange doesn't fit onto base plate".into(),
            ));
        }

        let bbox = vox_flange.bounding_box();
        let size = bbox.size();

        // Drill grid extents match the flange extents (C# behavior).
        let n_x_count = (size.x / self.hole_spacing_mm).ceil() as i32 + 1;
        let n_y_count = (size.y / self.hole_spacing_mm).ceil() as i32 + 1;

        // Use flange center as reference, align grid around it (integer division matches C#).
        let center = bbox.center();
        let origin = center
            - Vector3::new(
                self.hole_spacing_mm * (n_x_count / 2) as f32,
                self.hole_spacing_mm * (n_y_count / 2) as f32,
                0.0,
            );

        let mut begin = origin;
        let mut end = origin;
        begin.z = bbox.max().z + 1.0;
        end.z = bbox.min().z - 1.0;

        let mut drills = Lattice::new()?;
        for _x in 0..n_x_count {
            begin.y = origin.y;
            end.y = origin.y;

            for _y in 0..n_y_count {
                drills.add_beam(begin, end, self.hole_radius_mm, self.hole_radius_mm);
                begin.y += self.hole_spacing_mm;
                end.y += self.hole_spacing_mm;
            }

            begin.x += self.hole_spacing_mm;
            end.x += self.hole_spacing_mm;
        }

        // Port of: `return voxFlange - new Voxels(latDrills);`
        let vox_drills = Voxels::from_lattice(&drills)?;
        let mut vox_drilled = vox_flange.try_clone()?;
        vox_drilled.bool_subtract(&vox_drills);
        Ok(vox_drilled)
    }
}

pub struct Object {
    vox_object: Voxels,
    wall_mm: f32,
    sleeve_mm: f32,
    object_bottom_mm: f32,
    flange_mm: f32,
    tolerance_mm: f32,
    small_feature_mm: f32,
}

impl Object {
    pub fn new(
        mesh: &picogk::Mesh,
        object_bottom_mm: f32,
        sleeve_mm: f32,
        wall_mm: f32,
        flange_mm: f32,
    ) -> Result<Self> {
        Self::new_with_options(
            mesh,
            object_bottom_mm,
            sleeve_mm,
            wall_mm,
            flange_mm,
            0.1,
            1.0,
        )
    }

    pub fn new_with_options(
        mesh: &picogk::Mesh,
        object_bottom_mm: f32,
        sleeve_mm: f32,
        wall_mm: f32,
        flange_mm: f32,
        object_tolerance_mm: f32,
        small_feature_size_mm: f32,
    ) -> Result<Self> {
        if object_bottom_mm <= 0.0 {
            return Err(Error::InvalidParameter(
                "Object cannot be placed below build plate".into(),
            ));
        }
        if small_feature_size_mm < 0.0 {
            return Err(Error::InvalidParameter(
                "Small feature elimination size must be equal or larger than 0".into(),
            ));
        }
        if object_tolerance_mm < 0.0 {
            return Err(Error::InvalidParameter(
                "Object tolerance must be equal or larger than 0".into(),
            ));
        }

        let bbox = mesh.bounding_box();
        let center = bbox.center();
        let min = bbox.min();
        let offset = Vector3::new(-center.x, -center.y, -min.z + object_bottom_mm);

        let mesh_aligned = mesh.create_transformed(Vector3::new(1.0, 1.0, 1.0), offset)?;
        let vox_object = Voxels::from_mesh(&mesh_aligned)?;

        Ok(Self {
            vox_object,
            wall_mm,
            sleeve_mm,
            object_bottom_mm,
            flange_mm,
            tolerance_mm: object_tolerance_mm,
            small_feature_mm: small_feature_size_mm,
        })
    }

    pub fn vox_object(&self) -> &Voxels {
        &self.vox_object
    }

    pub fn wall_mm(&self) -> f32 {
        self.wall_mm
    }

    pub fn sleeve_mm(&self) -> f32 {
        self.sleeve_mm
    }

    pub fn flange_height_mm(&self) -> f32 {
        self.object_bottom_mm
    }

    pub fn flange_width_mm(&self) -> f32 {
        self.flange_mm
    }

    pub fn object_tolerance_mm(&self) -> f32 {
        self.tolerance_mm
    }

    pub fn small_feature_size_mm(&self) -> f32 {
        self.small_feature_mm
    }
}

pub struct Fixture {
    vox_fixture: Voxels,
}

impl Fixture {
    pub fn new(
        plate: &BasePlate,
        object: &Object,
        progress: &dyn ProgressReporter,
    ) -> Result<Self> {
        progress.report_task("Creating a new fixture");
        let mut vox_fixture = object.vox_object().try_clone()?;

        progress.report_task("Creating the sleeve");
        vox_fixture.offset(object.wall_mm());
        vox_fixture.project_z_slice(object.flange_height_mm() + object.sleeve_mm(), 0.0);

        // Port of `m_voxFixture &= new Voxels(Utils.mshCreateCube(oFixtureBounds));`
        let mut sleeve_bbox = vox_fixture.bounding_box();
        let mut sleeve_min = sleeve_bbox.min();
        let mut sleeve_max = sleeve_bbox.max();
        sleeve_min.z = 0.0;
        sleeve_max.z = object.flange_height_mm() + object.sleeve_mm();
        sleeve_bbox = BBox3::new(sleeve_min, sleeve_max);
        vox_fixture.trim(sleeve_bbox)?;

        progress.report_task("Building the flange");
        let mut vox_flange = vox_fixture.try_clone()?;
        vox_flange.offset(object.flange_width_mm());

        // Port of `voxFlange &= new Voxels(Utils.mshCreateCube(oFlangeBounds));`
        let mut flange_bbox = vox_flange.bounding_box();
        let mut flange_min = flange_bbox.min();
        let mut flange_max = flange_bbox.max();
        flange_min.z = 0.0;
        flange_max.z = object.flange_height_mm();
        flange_bbox = BBox3::new(flange_min, flange_max);
        vox_flange.trim(flange_bbox)?;

        // Create mounting holes in the flange (base-plate constraint).
        if !plate.does_fit(&vox_flange) {
            return Err(Error::InvalidParameter(
                "Flange doesn't fit onto base plate".into(),
            ));
        }
        let vox_mountable = plate.create_mountable_flange(&vox_flange)?;
        vox_fixture.bool_add(&vox_mountable);

        // Ensure the object is removable: expand by tolerance, project Z-slices, subtract.
        let mut vox_object_removable = object.vox_object().try_clone()?;
        vox_object_removable.offset(object.object_tolerance_mm());
        let object_bbox = vox_object_removable.bounding_box();
        vox_object_removable.project_z_slice(object_bbox.min().z, object_bbox.max().z);
        vox_fixture.bool_subtract(&vox_object_removable);

        // Remove small features by "over offset" with negative radius.
        vox_fixture.over_offset(-object.small_feature_size_mm(), 0.0);

        // Visualization + materials (mirrors the C# example).
        let clr = |hex: &str| picogk::ColorFloat::from_hex(hex).expect("valid hex");
        progress.set_group_material(0, clr("da9c6b"), 0.3, 0.7);
        progress.set_group_material(1, clr("FF0000AA"), 0.5, 0.5);
        progress.set_group_material(2, clr("0000FF22"), 0.5, 0.5);
        progress.add_voxels(object.vox_object(), 1);
        // C# example comments out adding `voxObjectRemovable`.
        progress.add_voxels(&vox_fixture, 0);

        Ok(Self { vox_fixture })
    }

    pub fn voxels(&self) -> &Voxels {
        &self.vox_fixture
    }
}
