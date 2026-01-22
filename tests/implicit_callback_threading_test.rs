#![cfg(not(feature = "no-native"))]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

use nalgebra::Vector3;
use picogk::{BBox3, Implicit, Library, Voxels};

struct SphereImplicit {
    center: Vector3<f32>,
    radius: f32,
    bounds: BBox3,
    sleep_once: AtomicBool,
    sleep_ms: u64,
}

impl Implicit for SphereImplicit {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        // Slow down the first callback a bit so the second thread reliably attempts to start
        // while an implicit render is already in flight.
        if !self.sleep_once.swap(true, Ordering::SeqCst) && self.sleep_ms > 0 {
            thread::sleep(Duration::from_millis(self.sleep_ms));
        }
        (point - self.center).norm() - self.radius
    }

    fn bounds(&self) -> Option<BBox3> {
        Some(self.bounds)
    }
}

#[test]
fn implicit_render_is_serialized_across_threads() -> picogk::Result<()> {
    // A large voxel size keeps the native work small; the explicit sleep makes the overlap
    // deterministic.
    let _lib = Library::init(1.0)?;

    let implicit = Arc::new(SphereImplicit {
        center: Vector3::zeros(),
        radius: 5.0,
        bounds: BBox3::new(Vector3::new(-6.0, -6.0, -6.0), Vector3::new(6.0, 6.0, 6.0)),
        sleep_once: AtomicBool::new(false),
        sleep_ms: 50,
    });

    let barrier = Arc::new(Barrier::new(3));

    let imp_a = implicit.clone();
    let bar_a = barrier.clone();
    let t1 = thread::spawn(move || -> picogk::Result<f32> {
        bar_a.wait();
        let vox = Voxels::from_implicit(imp_a.as_ref())?;
        Ok(vox.volume_mm3())
    });

    let imp_b = implicit.clone();
    let bar_b = barrier.clone();
    let t2 = thread::spawn(move || -> picogk::Result<f32> {
        bar_b.wait();
        // Ensure thread 1 is likely to have started first.
        thread::sleep(Duration::from_millis(5));
        let vox = Voxels::from_implicit(imp_b.as_ref())?;
        Ok(vox.volume_mm3())
    });

    barrier.wait();

    let v1 = t1.join().expect("thread 1 panicked")?;
    let v2 = t2.join().expect("thread 2 panicked")?;

    assert!(v1.is_finite() && v1 > 0.0);
    assert!(v2.is_finite() && v2 > 0.0);
    Ok(())
}
