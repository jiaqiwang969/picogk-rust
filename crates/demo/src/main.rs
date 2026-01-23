use std::path::PathBuf;

use nalgebra::Vector3;

mod quasi_crystal_examples;

struct RunContext {
    output_dir: PathBuf,
    voxel_size_mm: f32,
}

type TaskFn = fn(&RunContext) -> picogk::Result<()>;

#[derive(Clone, Copy)]
enum TaskKind {
    ShapeKernel,
    LatticeLibrary,
    Viewer,
}

struct Task {
    name: &'static str,
    kind: TaskKind,
    default_voxel_size_mm: f32,
    run: TaskFn,
}

fn workspace_root() -> PathBuf {
    // `CARGO_MANIFEST_DIR` points to `.../crates/demo`.
    // We treat `.../crates` as the workspace root for locating crate folders.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("demo crate has a parent directory")
        .to_path_buf()
}

fn repo_root() -> PathBuf {
    workspace_root()
        .parent()
        .expect("crates has a parent directory")
        .to_path_buf()
}

fn default_output_dir(task: &Task) -> PathBuf {
    let root = workspace_root();
    match task.kind {
        TaskKind::ShapeKernel | TaskKind::Viewer => {
            root.join("shapekernel").join("output").join("demo")
        }
        // Match workspace folder name (`crates/lattice-library`).
        TaskKind::LatticeLibrary => root.join("lattice-library").join("output").join("demo"),
    }
}

fn print_usage(tasks: &[Task]) {
    eprintln!("Usage:");
    eprintln!("  shapekernel-demo list");
    eprintln!("  shapekernel-demo [--voxel-size <mm>] [--output <dir>] <task>");
    eprintln!("  shapekernel-demo <task> [--voxel-size <mm>] [--output <dir>]");
    eprintln!();
    eprintln!("Tasks:");
    for t in tasks {
        eprintln!("  - {}", t.name);
    }
    eprintln!();
    eprintln!("Notes:");
    eprintln!("  - Default output:");
    eprintln!("      ShapeKernel:    shapekernel/output/demo/");
    eprintln!("      LatticeLibrary: lattice-library/output/demo/");
    eprintln!("  - `--output-dir` is accepted as an alias of `--output`.");
}

fn tasks() -> Vec<Task> {
    vec![
        // ShapeKernel
        Task {
            name: "base_lens_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_base_lens_showcase,
        },
        Task {
            name: "base_box_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_base_box_showcase,
        },
        Task {
            name: "base_cylinder_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_base_cylinder_showcase,
        },
        Task {
            name: "base_sphere_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_base_sphere_showcase,
        },
        Task {
            name: "base_pipe_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_base_pipe_showcase,
        },
        Task {
            name: "base_ring_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_base_ring_showcase,
        },
        Task {
            name: "basic_lattices_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_basic_lattices_showcase,
        },
        Task {
            name: "implicit_gyroid_sphere_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.2,
            run: sk_implicit_gyroid_sphere_showcase,
        },
        Task {
            name: "lattice_pipe_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_lattice_pipe_showcase,
        },
        Task {
            name: "lattice_manifold_showcase",
            kind: TaskKind::ShapeKernel,
            default_voxel_size_mm: 0.5,
            run: sk_lattice_manifold_showcase,
        },
        // Viewer demo (optional)
        Task {
            name: "viewer_preview_showcase",
            kind: TaskKind::Viewer,
            default_voxel_size_mm: 0.5,
            run: sk_viewer_preview_showcase,
        },
        // Quasi-crystals (viewer)
        Task {
            name: "penrose_pattern_showcase",
            kind: TaskKind::Viewer,
            default_voxel_size_mm: 0.5,
            run: quasi_crystal_examples::qc_penrose_pattern_showcase,
        },
        Task {
            name: "introduce_quasi_tiles",
            kind: TaskKind::Viewer,
            default_voxel_size_mm: 0.5,
            run: quasi_crystal_examples::qc_introduce_quasi_tiles_task,
        },
        Task {
            name: "crystal_from_face",
            kind: TaskKind::Viewer,
            default_voxel_size_mm: 0.5,
            run: quasi_crystal_examples::qc_crystal_from_face_task,
        },
        Task {
            name: "crystal_from_tile",
            kind: TaskKind::Viewer,
            default_voxel_size_mm: 0.5,
            run: quasi_crystal_examples::qc_crystal_from_tile_task,
        },
        Task {
            name: "wireframe_from_crystal",
            kind: TaskKind::Viewer,
            default_voxel_size_mm: 0.5,
            run: quasi_crystal_examples::qc_wireframe_from_crystal_task,
        },
        // LatticeLibrary
        Task {
            name: "regular_task",
            kind: TaskKind::LatticeLibrary,
            default_voxel_size_mm: 0.5,
            run: lat_regular_task,
        },
        Task {
            name: "conformal_task",
            kind: TaskKind::LatticeLibrary,
            default_voxel_size_mm: 0.5,
            run: lat_conformal_task,
        },
        Task {
            name: "implicit_regular_task",
            kind: TaskKind::LatticeLibrary,
            default_voxel_size_mm: 0.5,
            run: lat_implicit_regular_task,
        },
        Task {
            name: "implicit_radial_task",
            kind: TaskKind::LatticeLibrary,
            default_voxel_size_mm: 0.5,
            run: lat_implicit_radial_task,
        },
        Task {
            name: "implicit_random_task",
            kind: TaskKind::LatticeLibrary,
            default_voxel_size_mm: 0.5,
            run: lat_implicit_random_task,
        },
        Task {
            name: "implicit_logic_split_task",
            kind: TaskKind::LatticeLibrary,
            default_voxel_size_mm: 0.5,
            run: lat_implicit_logic_split_task,
        },
        Task {
            name: "implicit_modular_task",
            kind: TaskKind::LatticeLibrary,
            default_voxel_size_mm: 0.5,
            run: lat_implicit_modular_task,
        },
    ]
}

fn main() -> picogk::Result<()> {
    let tasks = tasks();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print_usage(&tasks);
        return Ok(());
    }

    // Allow both `list` and `--list` as a simple command.
    if args.len() == 1 && (args[0] == "list" || args[0] == "--list") {
        for t in &tasks {
            println!("{}", t.name);
        }
        return Ok(());
    }

    let mut voxel_size_mm: Option<f32> = None;
    let mut output_dir: Option<PathBuf> = None;
    let mut task_name: Option<String> = None;
    let mut passthrough: Vec<String> = Vec::new();

    // Parse arguments in a permissive way:
    // - Our flags (`--voxel-size`, `--output`) can appear before or after the task name.
    // - For viewer tasks, additional flags like `--keep-open` are allowed (and consumed by
    //   the task via `std::env::args()`).
    // - For non-viewer tasks, unexpected extra args are rejected to avoid silent misuse.
    let mut list_only = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "list" | "--list" => {
                list_only = true;
                i += 1;
            }
            "--voxel-size" | "--voxel" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("Missing value for --voxel-size");
                    print_usage(&tasks);
                    return Ok(());
                };
                voxel_size_mm = Some(v.parse().map_err(|_| {
                    picogk::Error::OperationFailed(format!("Invalid --voxel-size value: {v}"))
                })?);
                i += 2;
            }
            "--output" | "--output-dir" | "-o" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("Missing value for --output");
                    print_usage(&tasks);
                    return Ok(());
                };
                output_dir = Some(PathBuf::from(v));
                i += 2;
            }
            other if other.starts_with('-') => {
                passthrough.push(other.to_string());
                i += 1;
            }
            other => {
                if task_name.is_none() {
                    task_name = Some(other.to_string());
                } else {
                    passthrough.push(other.to_string());
                }
                i += 1;
            }
        }
    }

    if list_only && task_name.is_none() {
        for t in &tasks {
            println!("{}", t.name);
        }
        return Ok(());
    }

    let Some(task_name) = task_name else {
        print_usage(&tasks);
        return Ok(());
    };

    let Some(task) = tasks.iter().find(|t| t.name == task_name) else {
        eprintln!("Unknown task: {task_name}");
        print_usage(&tasks);
        return Ok(());
    };

    if !passthrough.is_empty() && !matches!(task.kind, TaskKind::Viewer) {
        eprintln!(
            "Unexpected extra arguments for task '{task_name}': {}",
            passthrough.join(" ")
        );
        eprintln!("Note: put flags before the task, or use only --voxel-size/--output anywhere.");
        print_usage(&tasks);
        return Ok(());
    }

    let out_dir = output_dir.unwrap_or_else(|| default_output_dir(task));
    std::fs::create_dir_all(&out_dir)?;

    let voxel = voxel_size_mm.unwrap_or(task.default_voxel_size_mm);
    let ctx = RunContext {
        output_dir: out_dir,
        voxel_size_mm: voxel,
    };

    match task.kind {
        TaskKind::Viewer => {
            // `Library::go` performs `Library::init` internally.
            (task.run)(&ctx)?;
        }
        TaskKind::ShapeKernel | TaskKind::LatticeLibrary => {
            let _lib = picogk::Library::init(ctx.voxel_size_mm)?;
            (task.run)(&ctx)?;
        }
    }

    println!("Done. Output: {}", ctx.output_dir.to_string_lossy());
    Ok(())
}

// ============================================================
// ShapeKernel tasks (ported from `shapekernel/examples/*`)
// ============================================================

fn sk_base_lens_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;

    let out = ctx.output_dir.as_path();
    let frame = LocalFrame::with_position(Vector3::zeros());
    let lens = BaseLens::new(frame, 10.0, 10.0, 30.0);
    let vox = lens.vox_construct()?;
    let mesh = vox.as_mesh()?;
    mesh.save_stl(out.join("base_lens.stl"))?;
    Ok(())
}

fn sk_base_box_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;

    let out = ctx.output_dir.as_path();
    // Basic box
    let frame1 = LocalFrame::with_position(Vector3::new(-30.0, 0.0, 0.0));
    let box1 = BaseBox::new(frame1, 20.0, 10.0, 15.0);

    // Modulated box
    let frame2 = LocalFrame::with_position(Vector3::new(30.0, 0.0, 0.0));
    let mut box2 = BaseBox::new(frame2, 20.0, 20.0, 20.0);
    box2.set_width(LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos()));
    box2.set_depth(LineModulation::new_func(|lr| 8.0 - 1.0 * (40.0 * lr).cos()));
    box2.set_length_steps(80);
    box2.set_width_steps(80);
    box2.set_depth_steps(80);

    let mut vox = box1.vox_construct()?;
    vox.bool_add(&box2.vox_construct()?);
    vox.as_mesh()?.save_stl(out.join("base_box_showcase.stl"))?;
    Ok(())
}

fn sk_base_cylinder_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;

    let out = ctx.output_dir.as_path();
    let frame = LocalFrame::with_position(Vector3::zeros());
    let cylinder = BaseCylinder::new(frame, 40.0, 10.0);
    cylinder
        .vox_construct()?
        .as_mesh()?
        .save_stl(out.join("base_cylinder.stl"))?;
    Ok(())
}

fn sk_base_sphere_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;

    let out = ctx.output_dir.as_path();
    let frame = LocalFrame::with_position(Vector3::zeros());
    let sphere = BaseSphere::new(frame, 20.0);
    sphere
        .vox_construct()?
        .as_mesh()?
        .save_stl(out.join("base_sphere.stl"))?;
    Ok(())
}

fn sk_base_pipe_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;
    use std::sync::Arc;

    let out = ctx.output_dir.as_path();
    // basic
    let frame1 = LocalFrame::with_position(Vector3::new(-50.0, 0.0, 0.0));
    let pipe1 = BasePipe::new(frame1, 60.0, 10.0, 20.0);

    // transformed
    let frame2 = LocalFrame::with_position(Vector3::new(0.0, 0.0, 0.0));
    let mut pipe2 = BasePipe::new(frame2, 60.0, 10.0, 20.0);
    pipe2.set_transformation(Arc::new(|pt: Vector3<f32>| {
        let new_x = pt.y + 0.2 * pt.z - 50.0;
        let new_y = 0.5 * pt.z + 50.0;
        let new_z = 0.5 * pt.x;
        Vector3::new(new_x, new_y, new_z)
    }));

    // modulated
    let frame3 = LocalFrame::with_position(Vector3::new(50.0, -50.0, 0.0));
    let mut pipe3 = BasePipe::new(frame3, 60.0, 2.0, 40.0);
    pipe3.set_length_steps(200);
    let outer_line = LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos());
    pipe3.set_radius(
        SurfaceModulation::new_const(6.0),
        SurfaceModulation::from_line(outer_line, SurfaceModulationLine::Second),
    );

    // spined (polyline-based)
    let control = vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.0, 40.0, 0.0),
        Vector3::new(0.0, 50.0, 20.0),
        Vector3::new(0.0, 60.0, 60.0),
    ];
    let frames = Frames::from_points_target_x(&control, Vector3::y(), 0.5);
    let pipe4 = BasePipe::from_frames(frames, 10.0, 12.0);

    let mut vox = pipe1.vox_construct()?;
    vox.bool_add(&pipe2.vox_construct()?);
    vox.bool_add(&pipe3.vox_construct()?);
    vox.bool_add(&pipe4.vox_construct()?);

    vox.as_mesh()?
        .save_stl(out.join("base_pipe_showcase.stl"))?;
    Ok(())
}

fn sk_base_ring_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;

    let out = ctx.output_dir.as_path();
    let frame = LocalFrame::with_position(Vector3::zeros());
    BaseRing::new(frame, 40.0, 5.0)
        .vox_construct()?
        .as_mesh()?
        .save_stl(out.join("base_ring.stl"))?;
    Ok(())
}

fn sk_basic_lattices_showcase(ctx: &RunContext) -> picogk::Result<()> {
    let out = ctx.output_dir.as_path();
    let mut lattice = picogk::Lattice::new()?;
    lattice.add_sphere(Vector3::new(1.0, 5.0, -10.0), 5.0);

    let p1 = Vector3::new(5.0, 3.0, 0.0);
    let p2 = Vector3::new(-3.0, 0.0, 7.0);
    lattice.add_beam_with_cap(p1, p2, 1.0, 3.0, true);
    lattice.add_beam_with_cap(p1, p2, 1.0, 3.0, false);

    let vox = picogk::Voxels::from_lattice(&lattice)?;
    shapekernel::sh::export_voxels_to_stl(&vox, out.join("basic_lattices.stl"))?;
    Ok(())
}

fn sk_implicit_gyroid_sphere_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use picogk::BBox3;
    use shapekernel::prelude::*;

    let out = ctx.output_dir.as_path();
    let centre = Vector3::zeros();
    let radius = 10.0f32;
    let sphere = ImplicitSphere::new(centre, radius);
    let bbox = BBox3::new(
        1.2 * Vector3::new(-radius, -radius, -radius),
        1.2 * Vector3::new(radius, radius, radius),
    );

    let vox_sphere = picogk::Voxels::from_implicit_with_bounds(&sphere, bbox)?;
    let pattern = ImplicitGyroid::new(3.0, 1.0);
    let vox_gyroid_sphere = vox_sphere.vox_intersect_implicit(&pattern)?;

    shapekernel::sh::export_voxels_to_stl(
        &vox_gyroid_sphere,
        out.join("implicit_gyroid_sphere.stl"),
    )?;
    shapekernel::sh::export_voxels_to_stl(&vox_sphere, out.join("implicit_sphere.stl"))?;
    Ok(())
}

fn sk_lattice_pipe_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;

    let out = ctx.output_dir.as_path();
    // basic
    let frame1 = LocalFrame::with_position(Vector3::new(-50.0, 0.0, 0.0));
    let pipe1 = LatticePipe::new(frame1, 60.0, 10.0);

    // modulated
    let frame2 = LocalFrame::with_position(Vector3::new(50.0, -50.0, 0.0));
    let mut pipe2 = LatticePipe::new(frame2, 60.0, 10.0);
    pipe2.set_radius(LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos()));

    // spined (polyline-based)
    let control = vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.0, 40.0, 0.0),
        Vector3::new(0.0, 50.0, 20.0),
        Vector3::new(0.0, 60.0, 60.0),
    ];
    let frames = Frames::from_points_target_x(&control, Vector3::y(), 0.5);
    let mut pipe3 = LatticePipe::from_frames(frames, 5.0);
    pipe3.set_radius(LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos()));

    let mut vox = pipe1.vox_construct()?;
    vox.bool_add(&pipe2.vox_construct()?);
    vox.bool_add(&pipe3.vox_construct()?);

    vox.as_mesh()?
        .save_stl(out.join("lattice_pipe_showcase.stl"))?;
    Ok(())
}

fn sk_lattice_manifold_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;

    let out = ctx.output_dir.as_path();
    let mut vox_all = {
        let overhang_deg = 45.0;
        let extend_both = false;
        let length = 50.0;
        let radius = 5.0;
        let frame = LocalFrame::with_z(Vector3::new(-50.0, 0.0, 0.0), Vector3::y());
        let shape = LatticeManifold::new(frame, length, radius, overhang_deg, extend_both, 0.1);
        shape.vox_construct()?
    };

    {
        let overhang_deg = 30.0;
        let extend_both = true;
        let length = 50.0;
        let radius = 10.0;
        let frame = LocalFrame::with_z(Vector3::new(0.0, 0.0, 0.0), Vector3::y());
        let shape = LatticeManifold::new(frame, length, radius, overhang_deg, extend_both, 0.1);
        vox_all.bool_add(&shape.vox_construct()?);
    }

    {
        let overhang_deg = 60.0;
        let extend_both = true;
        let length = 50.0;
        let radius = 5.0;
        let frame = LocalFrame::with_z(Vector3::new(50.0, 0.0, 0.0), Vector3::y());
        let shape = LatticeManifold::new(frame, length, radius, overhang_deg, extend_both, 0.1);
        vox_all.bool_add(&shape.vox_construct()?);
    }

    vox_all
        .as_mesh()?
        .save_stl(out.join("lattice_manifold_showcase.stl"))?;
    Ok(())
}

fn sk_viewer_preview_showcase(ctx: &RunContext) -> picogk::Result<()> {
    use shapekernel::prelude::*;

    let keep_open = std::env::args().any(|a| a == "--keep-open");
    let wait_secs: f32 = std::env::var("SHAPE_KERNEL_VIEWER_WAIT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3.0);

    let root = repo_root();
    let lights_file = root.join("ViewerEnvironment").join("PicoGKDefaultEnv.zip");

    let log_dir = ctx.output_dir.join("viewer");
    std::fs::create_dir_all(&log_dir)?;

    let log_dir_str = log_dir.to_string_lossy().to_string();
    let root_str = root.to_string_lossy().to_string();
    let lights_str = lights_file.to_string_lossy().to_string();

    picogk::Library::go(
        ctx.voxel_size_mm,
        move || {
            // Shapes
            let sphere = BaseSphere::new(
                LocalFrame::with_position(Vector3::new(-30.0, 0.0, 0.0)),
                12.0,
            );
            let mesh = sphere.msh_construct().expect("sphere mesh");
            shapekernel::sh::preview_mesh(mesh, shapekernel::cp::clr_blue(), 0.9, 0.4, 0.7)
                .expect("preview mesh");

            let box1 = BaseBox::new(
                LocalFrame::with_position(Vector3::new(30.0, 0.0, 0.0)),
                15.0,
                20.0,
                10.0,
            );
            let vox = box1.vox_construct().expect("box voxels");
            shapekernel::sh::preview_voxels(vox, shapekernel::cp::clr_red(), 0.9, 0.4, 0.7)
                .expect("preview voxels");

            // Frames + wireframe helpers
            let frame = LocalFrame::with_position(Vector3::new(0.0, -30.0, 0.0));
            shapekernel::sh::preview_frame(frame, 10.0).expect("preview frame");
            shapekernel::sh::preview_circle(frame, 8.0, shapekernel::cp::clr_black())
                .expect("preview circle");
            shapekernel::sh::preview_circle_section(
                frame,
                2.0,
                shapekernel::cp::clr_green(),
                0.9,
                0.4,
                0.7,
            )
            .expect("preview circle section");

            let cyl = BaseCylinder::new(
                LocalFrame::with_position(Vector3::new(0.0, 30.0, 0.0)),
                30.0,
                8.0,
            );
            shapekernel::sh::preview_cylinder_wireframe(&cyl, shapekernel::cp::clr_black(), 4, 8)
                .expect("preview cylinder wireframe");

            if !keep_open {
                shapekernel::uf::wait(wait_secs);
            }
        },
        Some(&log_dir_str),
        Some("shapekernel_viewer.log"),
        Some(&root_str),
        Some(&lights_str),
        !keep_open,
    )
}

fn run_viewer_task(
    ctx: &RunContext,
    log_subdir: &str,
    log_file_name: &str,
    task: impl FnOnce() + Send + 'static,
) -> picogk::Result<()> {
    let keep_open = std::env::args().any(|a| a == "--keep-open");
    let wait_secs: f32 = std::env::var("SHAPE_KERNEL_VIEWER_WAIT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3.0);

    let root = repo_root();
    let lights_file = root.join("ViewerEnvironment").join("PicoGKDefaultEnv.zip");

    let log_dir = ctx.output_dir.join("viewer").join(log_subdir);
    std::fs::create_dir_all(&log_dir)?;

    let log_dir_str = log_dir.to_string_lossy().to_string();
    let root_str = root.to_string_lossy().to_string();
    let lights_str = lights_file.to_string_lossy().to_string();

    picogk::Library::go(
        ctx.voxel_size_mm,
        move || {
            task();
            if !keep_open {
                shapekernel::uf::wait(wait_secs);
            }
        },
        Some(&log_dir_str),
        Some(log_file_name),
        Some(&root_str),
        Some(&lights_str),
        !keep_open,
    )
}

// ============================================================
// LatticeLibrary tasks (ported from `lattice_library/examples/*`)
// ============================================================

fn lat_regular_task(ctx: &RunContext) -> picogk::Result<()> {
    use lattice_library::prelude::*;

    let out = ctx.output_dir.as_path();
    let bounding = BaseSphere::new(LocalFrame::new(), 50.0).vox_construct()?;

    let noise_level = 0.2;
    let cell_array = RegularCellArray::new(&bounding, 20.0, 20.0, 20.0, noise_level);
    let lattice_type = BodyCentreLattice::new();

    let mut beam_thickness = CellBasedBeamThickness::new(1.0, 4.0);
    beam_thickness.set_bounding_voxels(&bounding)?;

    let mut vox_lattice =
        vox_get_final_lattice_geometry(&cell_array, &lattice_type, &mut beam_thickness, 5)?;
    vox_lattice.fillet(1.0);
    vox_lattice.bool_intersect(&bounding);

    vox_lattice
        .as_mesh()?
        .save_stl(out.join("regular_task_lattice.stl"))?;
    Ok(())
}

fn lat_conformal_task(ctx: &RunContext) -> picogk::Result<()> {
    use lattice_library::prelude::*;

    let out = ctx.output_dir.as_path();
    let shape = ConformalShowcaseShapes::box_01();
    let bounding = shape.vox_construct()?;

    let cell_array = ConformalCellArray::from_box(&shape, 6, 8, 15);
    let lattice_type = BodyCentreLattice::new();

    let mut beam_thickness = CellBasedBeamThickness::new(2.0, 0.1);
    beam_thickness.set_bounding_voxels(&bounding)?;

    let mut vox_lattice =
        vox_get_final_lattice_geometry(&cell_array, &lattice_type, &mut beam_thickness, 5)?;
    vox_lattice.fillet(0.5);
    vox_lattice.bool_intersect(&bounding);

    vox_lattice
        .as_mesh()?
        .save_stl(out.join("conformal_task_lattice.stl"))?;
    Ok(())
}

fn lat_implicit_regular_task(ctx: &RunContext) -> picogk::Result<()> {
    use lattice_library::prelude::*;

    let out = ctx.output_dir.as_path();
    let bx = BaseBox::new(LocalFrame::new(), 50.0, 50.0, 50.0);
    let bounding = bx.vox_construct()?;

    let implicit = ImplicitSchwarzDiamond::new(10.0, 0.5);
    let vox = bounding.vox_intersect_implicit(&implicit)?;
    vox.as_mesh()?
        .save_stl(out.join("implicit_regular_task.stl"))?;
    Ok(())
}

fn lat_implicit_radial_task(ctx: &RunContext) -> picogk::Result<()> {
    use lattice_library::prelude::*;

    let out = ctx.output_dir.as_path();
    let pipe = BasePipe::new(LocalFrame::new(), 50.0, 20.0, 50.0);
    let bounding = pipe.vox_construct()?;

    let implicit = ImplicitRadialGyroid::new(16, 10.0, 0.5);
    let vox = bounding.vox_intersect_implicit(&implicit)?;
    vox.as_mesh()?
        .save_stl(out.join("implicit_radial_task.stl"))?;
    Ok(())
}

fn lat_implicit_random_task(ctx: &RunContext) -> picogk::Result<()> {
    use lattice_library::prelude::*;
    use std::sync::Arc;

    let out = ctx.output_dir.as_path();
    let bx = BaseBox::new(LocalFrame::new(), 50.0, 50.0, 50.0);
    let bounding = bx.vox_construct()?;

    let deformation_amplitude = 8.0;
    let underlaying_grid_size = 20.0;
    let mut bbox = bounding.bounding_box();
    bbox.grow(deformation_amplitude + 0.2);
    let field = Arc::new(RandomDeformationField::new(
        bbox,
        underlaying_grid_size,
        -deformation_amplitude,
        deformation_amplitude,
    ));

    let implicit = ImplicitRandomizedSchwarzPrimitive::new(10.0, 0.5, field);
    let vox = bounding.vox_intersect_implicit(&implicit)?;
    vox.as_mesh()?
        .save_stl(out.join("implicit_random_task.stl"))?;
    Ok(())
}

fn lat_implicit_logic_split_task(ctx: &RunContext) -> picogk::Result<()> {
    use lattice_library::prelude::*;

    let out = ctx.output_dir.as_path();
    let bx = BaseBox::new(LocalFrame::new(), 50.0, 50.0, 50.0);
    let bounding = bx.vox_construct()?;

    let implicit_01 = ImplicitSplitVoidGyroid::new(10.0, 1.0, true);
    let implicit_02 = ImplicitSplitVoidGyroid::new(10.0, 1.0, false);

    let vox_01 = bounding.vox_intersect_implicit(&implicit_01)?;
    let vox_02 = bounding.vox_intersect_implicit(&implicit_02)?;

    vox_01
        .as_mesh()?
        .save_stl(out.join("implicit_logic_split_task_01.stl"))?;
    vox_02
        .as_mesh()?
        .save_stl(out.join("implicit_logic_split_task_02.stl"))?;
    Ok(())
}

fn lat_implicit_modular_task(ctx: &RunContext) -> picogk::Result<()> {
    use lattice_library::prelude::*;
    use std::sync::Arc;

    let out = ctx.output_dir.as_path();
    let pipe = BasePipe::new(LocalFrame::new(), 50.0, 20.0, 50.0);
    let bounding = pipe.vox_construct()?;

    let raw_tpms: Arc<dyn RawTPMSPattern> = Arc::new(RawTransitionTPMSPattern::default());
    let trafo: Arc<dyn CoordinateTrafo> = Arc::new(ScaleTrafo::new(10.0, 10.0, 10.0));
    let splitting: Arc<dyn SplittingLogic> = Arc::new(FullWallLogic);
    let wall: Arc<dyn WallThickness> = Arc::new(ConstantWallThickness::new(0.5));

    let implicit = ImplicitModular::new(raw_tpms, wall, trafo, splitting);
    let vox = bounding.vox_intersect_implicit(&implicit)?;
    vox.as_mesh()?
        .save_stl(out.join("implicit_modular_task.stl"))?;
    Ok(())
}
