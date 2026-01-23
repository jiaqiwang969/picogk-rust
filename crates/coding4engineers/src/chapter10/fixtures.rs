// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_10/chapter_10.cs`
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Vector3;
use picogk::{BBox3, ColorFloat, Error, Mesh, Result, Voxels};

pub struct BasePlate;

pub trait ProgressReporter {
    fn add_voxels(&self, _voxels: &Voxels, _group_id: i32) {}
    fn add_mesh(&self, _mesh: &Mesh, _group_id: i32) {}
    fn set_group_material(
        &self,
        _group_id: i32,
        _color: ColorFloat,
        _metallic: f32,
        _roughness: f32,
    ) {
    }
    fn report_task(&self, _task: &str) {}
}

pub struct ProgressReporterSilent;
impl ProgressReporter for ProgressReporterSilent {}

/// Viewer-backed progress reporter (requires `picogk::Library::go` to be active).
pub struct ProgressReporterActive;

impl ProgressReporter for ProgressReporterActive {
    fn add_voxels(&self, voxels: &Voxels, group_id: i32) {
        if let Ok(viewer) = picogk::Library::viewer() {
            viewer.add_voxels(voxels, group_id);
        }
    }

    fn add_mesh(&self, mesh: &Mesh, group_id: i32) {
        if let Ok(viewer) = picogk::Library::viewer() {
            // Safe here because we add immediately and do not outlive the mesh in the caller.
            unsafe { viewer.add_mesh(mesh, group_id) };
        }
    }

    fn set_group_material(&self, group_id: i32, color: ColorFloat, metallic: f32, roughness: f32) {
        if let Ok(viewer) = picogk::Library::viewer() {
            viewer.set_group_material(group_id, color, metallic, roughness);
        }
    }

    fn report_task(&self, task: &str) {
        let _ = picogk::Library::log(task);
    }
}

pub struct FixtureObject {
    vox_object: Voxels,
    wall_mm: f32,
    sleeve_mm: f32,
    object_bottom_mm: f32,
    flange_mm: f32,
}

impl FixtureObject {
    pub fn new(
        mesh: &Mesh,
        object_bottom_mm: f32,
        sleeve_mm: f32,
        wall_mm: f32,
        flange_mm: f32,
    ) -> Result<Self> {
        if object_bottom_mm <= 0.0 {
            return Err(Error::InvalidParameter(
                "Object cannot be placed below build plate".into(),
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
}

pub struct Fixture {
    vox_fixture: Voxels,
}

impl Fixture {
    pub fn new(
        _plate: &BasePlate,
        object: &FixtureObject,
        progress: &dyn ProgressReporter,
    ) -> Result<Self> {
        progress.report_task("Creating a new fixture");

        let mut vox_fixture = object.vox_object().try_clone()?;

        progress.report_task("Creating the sleeve");
        vox_fixture.offset(object.wall_mm());
        vox_fixture.project_z_slice(object.flange_height_mm() + object.sleeve_mm(), 0.0);

        // Limit the sleeve to a bounded volume (equivalent to intersecting with a cube mesh).
        let mut sleeve_bbox = vox_fixture.as_mesh()?.bounding_box();
        let mut sleeve_min = sleeve_bbox.min();
        let mut sleeve_max = sleeve_bbox.max();
        sleeve_min.z = 0.0;
        sleeve_max.z = object.flange_height_mm() + object.sleeve_mm();
        sleeve_bbox = BBox3::new(sleeve_min, sleeve_max);
        vox_fixture.trim(sleeve_bbox)?;

        progress.report_task("Building the flange");
        let mut vox_flange = vox_fixture.try_clone()?;
        vox_flange.offset(object.flange_width_mm());

        let mut flange_bbox = vox_flange.as_mesh()?.bounding_box();
        let mut flange_min = flange_bbox.min();
        let mut flange_max = flange_bbox.max();
        flange_min.z = 0.0;
        flange_max.z = object.flange_height_mm();
        flange_bbox = BBox3::new(flange_min, flange_max);
        vox_flange.trim(flange_bbox)?;

        vox_fixture.bool_add(&vox_flange);

        // Ensure the object is removable by projecting its Z-slices upwards and subtracting.
        progress.report_task("Ensuring object removability");
        let mut vox_object_removable = object.vox_object().try_clone()?;
        let object_bbox = vox_object_removable.as_mesh()?.bounding_box();
        vox_object_removable.project_z_slice(object_bbox.min().z, object_bbox.max().z);
        vox_fixture.bool_subtract(&vox_object_removable);

        // Materials + visualization (mirrors the C# example).
        let clr = |hex: &str| ColorFloat::from_hex(hex).expect("valid hex");
        progress.set_group_material(0, clr("da9c6b"), 0.3, 0.7);
        progress.set_group_material(1, clr("FF0000BB"), 0.5, 0.5);
        progress.set_group_material(2, clr("0000FF33"), 0.5, 0.5);
        progress.add_voxels(object.vox_object(), 1);
        progress.add_voxels(&vox_object_removable, 2);
        progress.add_voxels(&vox_fixture, 0);

        Ok(Self { vox_fixture })
    }

    pub fn voxels(&self) -> &Voxels {
        &self.vox_fixture
    }
}
