use nalgebra::Vector3;
use picogk::Library;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    let mut lattice = picogk::Lattice::new()?;
    lattice.add_sphere(Vector3::new(1.0, 5.0, -10.0), 5.0);

    let p1 = Vector3::new(5.0, 3.0, 0.0);
    let p2 = Vector3::new(-3.0, 0.0, 7.0);
    lattice.add_beam_with_cap(p1, p2, 1.0, 3.0, true);
    lattice.add_beam_with_cap(p1, p2, 1.0, 3.0, false);

    let vox = picogk::Voxels::from_lattice(&lattice)?;
    shapekernel::sh::export_voxels_to_stl(&vox, "output/basic_lattices.stl")?;

    Ok(())
}
