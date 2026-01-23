use nalgebra::Vector3;
use picogk::{Library, Mesh, Triangle};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize library
    let _lib = Library::init(0.5)?;

    // Load STL file (create a tiny sample STL on first run so this example is self-contained).
    let input_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "triangle.stl".to_string());
    if !std::path::Path::new(&input_path).exists() {
        println!("Input STL not found, generating a sample: {input_path}");
        let mut mesh = Mesh::new()?;
        let v0 = mesh.add_vertex(Vector3::new(0.0, 0.0, 0.0));
        let v1 = mesh.add_vertex(Vector3::new(10.0, 0.0, 0.0));
        let v2 = mesh.add_vertex(Vector3::new(5.0, 10.0, 0.0));
        mesh.add_triangle(Triangle::new(v0, v1, v2));
        mesh.save_stl(&input_path)?;
    }

    println!("Loading STL file: {}", input_path);

    let mesh = Mesh::load_stl(&input_path)?;

    println!("✓ STL file loaded successfully");
    println!("  Vertices: {}", mesh.vertex_count());
    println!("  Triangles: {}", mesh.triangle_count());

    // Print first few vertices
    println!("\nFirst 3 vertices:");
    for i in 0..3.min(mesh.vertex_count()) {
        if let Some(v) = mesh.get_vertex(i) {
            println!("  v{}: ({:.2}, {:.2}, {:.2})", i, v.x, v.y, v.z);
        }
    }

    Ok(())
}
