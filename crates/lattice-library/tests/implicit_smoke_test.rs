use std::sync::Arc;

use lattice_library::prelude::*;
use picogk::Implicit;

#[test]
#[cfg(not(feature = "no-native"))]
fn implicit_preset_intersection_produces_voxels() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let bx = BaseBox::new(LocalFrame::new(), 20.0, 20.0, 20.0);
    let bounding = bx.vox_construct()?;

    let implicit = ImplicitSchwarzDiamond::new(10.0, 0.5);
    let vox = bounding.vox_intersect_implicit(&implicit)?;

    assert!(vox.is_valid());
    let (vol, _bbox) = vox.calculate_properties();
    assert!(vol > 0.0);
    Ok(())
}

#[test]
fn random_deformation_field_interpolates_within_value_bounds() {
    let bbox = picogk::BBox3::new(
        Vector3::new(-10.0, -10.0, -10.0),
        Vector3::new(10.0, 10.0, 10.0),
    );
    let field = RandomDeformationField::new(bbox, 10.0, -2.0, 2.0);

    for pt in [
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(5.0, -3.0, 7.0),
        Vector3::new(-10.0, 10.0, -10.0),
    ] {
        let v = field.get_data(pt);
        assert!((-2.0..=2.0).contains(&v.x));
        assert!((-2.0..=2.0).contains(&v.y));
        assert!((-2.0..=2.0).contains(&v.z));
    }
}

#[test]
fn implicit_modular_signed_distance_is_finite() {
    let raw: Arc<dyn RawTPMSPattern> = Arc::new(RawTransitionTPMSPattern::default());
    let trafo: Arc<dyn CoordinateTrafo> = Arc::new(ScaleTrafo::new(10.0, 10.0, 10.0));
    let split: Arc<dyn SplittingLogic> = Arc::new(FullWallLogic);
    let wall: Arc<dyn WallThickness> = Arc::new(ConstantWallThickness::new(0.5));

    let imp = ImplicitModular::new(raw, wall, trafo, split);
    let d = imp.signed_distance(Vector3::new(1.0, 2.0, 3.0));
    assert!(d.is_finite());
}
