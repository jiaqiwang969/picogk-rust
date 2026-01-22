use nalgebra::Vector3;
use picogk::Library;
use shapekernel::{cp, prelude::*};

/// Port of `LEAP71_ShapeKernel/Examples/Ex_MeshPainterShowCase.cs`.
///
/// Note: STL does not store per-triangle colors; this example exports one STL per color class.
fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    std::fs::create_dir_all("output/mesh_painter")?;

    // Step 1: Generate example meshes (from voxel fields).
    let radius = 50.0;
    let s1 = BaseSphere::new(
        LocalFrame::with_position(Vector3::new(-120.0, 0.0, 0.0)),
        radius,
    );
    let s2 = BaseSphere::new(
        LocalFrame::with_position(Vector3::new(0.0, 0.0, 0.0)),
        radius,
    );
    let s3 = BaseSphere::new(
        LocalFrame::with_position(Vector3::new(120.0, 0.0, 0.0)),
        radius,
    );

    let msh1 = s1.vox_construct()?.as_mesh()?;
    let msh2 = s2.vox_construct()?.as_mesh()?;
    let msh3 = s3.vox_construct()?.as_mesh()?;

    // Step 2: Show local overhang distribution on first mesh.
    let min_angle = 0.0;
    let max_angle = 90.0;
    let show_only_down_facing = false;
    let classes = 50;
    let spectrum = RainboxSpectrum;
    let scale1 = ColorScale3D::new(&spectrum, min_angle, max_angle);

    let parts1 = MeshPainter::split_overhang_angle(&msh1, &scale1, show_only_down_facing, classes)?;
    for (i, (m, _clr)) in parts1.into_iter().enumerate() {
        if m.triangle_count() == 0 {
            continue;
        }
        m.save_stl(format!("output/mesh_painter/overhang_sphere1_{i:02}.stl"))?;
    }

    // Step 3: Show critical overhang areas on second mesh.
    let crit_angle = 30.0;
    let transition_smooth = 5.0;
    let show_only_down_facing = true;
    let scale2 = CustomColorScale2D::new(
        cp::clr_green(),
        cp::clr_red(),
        min_angle,
        max_angle,
        crit_angle,
        transition_smooth,
    );
    let parts2 = MeshPainter::split_overhang_angle(&msh2, &scale2, show_only_down_facing, classes)?;
    for (i, (m, _clr)) in parts2.into_iter().enumerate() {
        if m.triangle_count() == 0 {
            continue;
        }
        m.save_stl(format!("output/mesh_painter/overhang_sphere2_{i:02}.stl"))?;
    }

    // Step 4: Show custom property on third mesh.
    let min_value = 0.0;
    let max_value = 10.0;
    let scale3 = LinearColorScale2D::new(cp::clr_crystal(), cp::clr_pitaya(), min_value, max_value);
    let parts3 = MeshPainter::split_custom_property(
        &msh3,
        &scale3,
        &|a: Vector3<f32>, b: Vector3<f32>, c: Vector3<f32>| {
            let centre = (a + b + c) / 3.0;
            centre.x.abs() % 10.0
        },
        classes,
    )?;
    for (i, (m, _clr)) in parts3.into_iter().enumerate() {
        if m.triangle_count() == 0 {
            continue;
        }
        m.save_stl(format!("output/mesh_painter/custom_sphere3_{i:02}.stl"))?;
    }

    Ok(())
}
