use crate::utils::vec_operations;
use nalgebra::Vector3;
use picogk::Vector3Ext;

#[derive(Debug, Clone, Copy)]
pub struct LocalFrame {
    position: Vector3<f32>,
    local_x: Vector3<f32>,
    local_y: Vector3<f32>,
    local_z: Vector3<f32>,
}

impl Default for LocalFrame {
    fn default() -> Self {
        Self::new()
    }
}

impl LocalFrame {
    /// Create a local frame at the origin with the global axes.
    pub fn new() -> Self {
        let position = Vector3::zeros();
        let local_z = Vector3::z();
        let local_x = Vector3::x();
        let local_y = Self::local_y_from(local_z, local_x);
        Self {
            position,
            local_x,
            local_y,
            local_z,
        }
    }

    /// Create a local frame at `position` with global axes.
    pub fn with_position(position: Vector3<f32>) -> Self {
        let local_z = Vector3::z();
        let local_x = Vector3::x();
        let local_y = Self::local_y_from(local_z, local_x);
        Self {
            position,
            local_x,
            local_y,
            local_z,
        }
    }

    /// Create a local frame by copying axes from `base`, but using a new position.
    pub fn from_base(base: &LocalFrame, new_pos: Vector3<f32>) -> Self {
        Self {
            position: new_pos,
            local_x: base.local_x,
            local_y: base.local_y,
            local_z: base.local_z,
        }
    }

    /// Create a local frame with a custom local Z.
    ///
    /// Local X is chosen as an arbitrary orthogonal direction.
    pub fn with_z(position: Vector3<f32>, local_z: Vector3<f32>) -> Self {
        let local_z = local_z.normalized();
        if local_z == Vector3::zeros() {
            panic!("Local Z direction has zero length");
        }
        let local_x = vec_operations::orthogonal_dir(local_z);
        let local_y = Self::local_y_from(local_z, local_x);
        Self {
            position,
            local_x,
            local_y,
            local_z,
        }
    }

    /// Create a local frame with custom local Z and local X.
    pub fn with_zx(position: Vector3<f32>, local_z: Vector3<f32>, local_x: Vector3<f32>) -> Self {
        let local_z = local_z.normalized();
        if local_z == Vector3::zeros() {
            panic!("Local Z direction has zero length");
        }

        let mut local_x = local_x - local_z * local_z.dot(&local_x);
        local_x = local_x.normalized();
        if local_x == Vector3::zeros() {
            local_x = vec_operations::orthogonal_dir(local_z);
        }

        let local_y = Self::local_y_from(local_z, local_x);
        Self {
            position,
            local_x,
            local_y,
            local_z,
        }
    }

    pub fn position(&self) -> Vector3<f32> {
        self.position
    }

    pub fn local_x(&self) -> Vector3<f32> {
        self.local_x
    }

    pub fn local_y(&self) -> Vector3<f32> {
        self.local_y
    }

    pub fn local_z(&self) -> Vector3<f32> {
        self.local_z
    }

    /// Return a frame with optional axis inversions (position unchanged).
    pub fn invert(&self, mirror_z: bool, mirror_x: bool) -> Self {
        let mut new_z = self.local_z;
        let mut new_x = self.local_x;
        if mirror_z {
            new_z = -new_z;
        }
        if mirror_x {
            new_x = -new_x;
        }
        Self::with_zx(self.position, new_z, new_x)
    }

    /// Return a translated frame (axes unchanged).
    pub fn translate(&self, delta: Vector3<f32>) -> Self {
        Self::with_zx(self.position + delta, self.local_z, self.local_x)
    }

    /// Return a rotated frame (position unchanged).
    pub fn rotate(&self, phi_rad: f32, axis: Vector3<f32>) -> Self {
        let new_x = vec_operations::rotate_around_axis(self.local_x, phi_rad, axis);
        let new_z = vec_operations::rotate_around_axis(self.local_z, phi_rad, axis);
        Self::with_zx(self.position, new_z, new_x)
    }

    /// Right-hand completion: local Y = local Z x local X.
    pub fn local_y_from(local_z: Vector3<f32>, local_x: Vector3<f32>) -> Vector3<f32> {
        local_z.cross(&local_x)
    }
}
