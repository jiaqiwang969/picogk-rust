use crate::utils::grid_operations;
use nalgebra::Vector3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceEnds {
    Open,
    Closed,
}

/// B-spline based control grid surface (ported from C# ShapeKernel).
#[derive(Debug, Clone)]
pub struct ControlPointSurface {
    ends_u: SurfaceEnds,
    ends_v: SurfaceEnds,
    knot_u: Vec<f32>,
    knot_v: Vec<f32>,
    degree_u: usize,
    degree_v: usize,
    control_grid: Vec<Vec<Vector3<f32>>>,
    error: f32,
}

impl ControlPointSurface {
    pub fn new(control_grid: Vec<Vec<Vector3<f32>>>) -> Self {
        Self::new_with_options(control_grid, 2, 2, SurfaceEnds::Open, SurfaceEnds::Open)
    }

    pub fn new_with_options(
        mut control_grid: Vec<Vec<Vector3<f32>>>,
        degree_u: usize,
        degree_v: usize,
        ends_u: SurfaceEnds,
        ends_v: SurfaceEnds,
    ) -> Self {
        let error = 1e-7f32;

        // If closed, drop the duplicate last row/col if it equals the first.
        if ends_u == SurfaceEnds::Closed
            && control_grid.len() >= 2
            && !control_grid[0].is_empty()
            && (control_grid[0][0] - control_grid[control_grid.len() - 1][0]).norm() < error
        {
            control_grid.remove(control_grid.len() - 1);
        }

        if ends_v == SurfaceEnds::Closed
            && !control_grid.is_empty()
            && control_grid[0].len() >= 2
            && (control_grid[0][0] - control_grid[0][control_grid[0].len() - 1]).norm() < error
        {
            // Remove last column in Y.
            let last_col = control_grid[0].len() - 1;
            control_grid = grid_operations::remove_list_in_y(control_grid, last_col);
        }

        let mut s = Self {
            ends_u,
            ends_v,
            knot_u: Vec::new(),
            knot_v: Vec::new(),
            degree_u,
            degree_v,
            control_grid,
            error,
        };

        // Match the C# order: build U first (may extend rows), then V (may extend columns).
        s.knot_u = s.build_u_knot_vector();
        s.knot_v = s.build_v_knot_vector();
        s
    }

    pub fn control_grid(&self) -> &[Vec<Vector3<f32>>] {
        &self.control_grid
    }

    pub fn control_point(&self, u: usize, v: usize) -> Option<Vector3<f32>> {
        self.control_grid.get(u).and_then(|row| row.get(v)).copied()
    }

    pub fn update_control_point(&mut self, pt: Vector3<f32>, u: usize, v: usize) {
        if let Some(row) = self.control_grid.get_mut(u) {
            if let Some(cell) = row.get_mut(v) {
                *cell = pt;
            }
        }
    }

    pub fn knot_u(&self) -> &[f32] {
        &self.knot_u
    }

    pub fn knot_v(&self) -> &[f32] {
        &self.knot_v
    }

    fn build_open_knot_vector(n_control_points: usize, degree: usize) -> Vec<f32> {
        let n_knots = n_control_points + degree + 1;
        if n_knots == 0 {
            return Vec::new();
        }

        let n_valid_range = n_control_points.saturating_sub(degree);
        let dr = if n_valid_range == 0 {
            0.0
        } else {
            1.0 / n_valid_range as f32
        };

        let mut vec = vec![0.0f32; n_knots];
        for (i, v) in vec.iter_mut().enumerate() {
            let mut value = -(dr * degree as f32) + dr * i as f32;
            value = value.clamp(0.0, 1.0);
            *v = value;
        }
        vec
    }

    fn build_closed_knot_vector(n_control_points: usize, degree: usize) -> Vec<f32> {
        let n_knots = n_control_points + degree + 1;
        if n_knots == 0 {
            return Vec::new();
        }

        let n_valid_range = n_control_points.saturating_sub(degree);
        let dr = if n_valid_range == 0 {
            0.0
        } else {
            1.0 / n_valid_range as f32
        };

        let mut vec = vec![0.0f32; n_knots];
        for (i, v) in vec.iter_mut().enumerate() {
            *v = -(dr * degree as f32) + dr * i as f32;
        }
        vec
    }

    fn build_u_knot_vector(&mut self) -> Vec<f32> {
        match self.ends_u {
            SurfaceEnds::Open => {
                Self::build_open_knot_vector(self.control_grid.len(), self.degree_u)
            }
            SurfaceEnds::Closed => {
                // Add n-1 control rows.
                let n_before = self.control_grid.len();
                if n_before >= 2 {
                    for i in 0..n_before - 1 {
                        self.control_grid.push(self.control_grid[i].clone());
                    }
                }
                Self::build_closed_knot_vector(self.control_grid.len(), self.degree_u)
            }
        }
    }

    fn build_v_knot_vector(&mut self) -> Vec<f32> {
        let n_cols = self.control_grid.first().map(|r| r.len()).unwrap_or(0);
        match self.ends_v {
            SurfaceEnds::Open => Self::build_open_knot_vector(n_cols, self.degree_v),
            SurfaceEnds::Closed => {
                // Add n-1 control columns by working in the transposed grid.
                let mut inverse = grid_operations::inverse_grid(&self.control_grid);
                let n_before = inverse.len();
                if n_before >= 2 {
                    for i in 0..n_before - 1 {
                        inverse.push(inverse[i].clone());
                    }
                }
                self.control_grid = grid_operations::inverse_grid(&inverse);

                let n_cols = self.control_grid.first().map(|r| r.len()).unwrap_or(0);
                Self::build_closed_knot_vector(n_cols, self.degree_v)
            }
        }
    }

    /// Render the surface as a point grid.
    pub fn grid(&self, u_samples: usize, v_samples: usize) -> Vec<Vec<Vector3<f32>>> {
        let u_samples = u_samples.max(2);
        let v_samples = v_samples.max(2);

        let mut grid = Vec::with_capacity(u_samples);
        for i in 0..u_samples {
            let u = i as f32 / (u_samples - 1) as f32;
            let mut row = Vec::with_capacity(v_samples);
            for j in 0..v_samples {
                let v = j as f32 / (v_samples - 1) as f32;
                row.push(self.point_at(u, v));
            }
            grid.push(row);
        }
        grid
    }

    /// Sample a point at parametric coordinates in [0, 1]x[0, 1].
    pub fn point_at(&self, u_ratio: f32, v_ratio: f32) -> Vector3<f32> {
        let mut pt = Vector3::zeros();

        for u in 0..self.control_grid.len() {
            let bu = self.base_func(&self.knot_u, u_ratio, u, self.degree_u);
            for v in 0..self.control_grid[u].len() {
                let bv = self.base_func(&self.knot_v, v_ratio, v, self.degree_v);
                pt += bu * bv * self.control_grid[u][v];
            }
        }

        pt
    }

    fn base_func(&self, knot: &[f32], t: f32, ctrl: usize, degree: usize) -> f32 {
        if knot.len() < 2 {
            return 0.0;
        }

        if degree == 0 {
            let left = knot[ctrl];
            let right = knot[ctrl + 1];
            let last_knot = *knot.last().unwrap_or(&1.0);

            if (t >= left && t < right)
                || ((t - right).abs() < self.error && (t - last_knot).abs() < self.error)
            {
                1.0
            } else {
                0.0
            }
        } else {
            let mut value = 0.0f32;

            let denom1 = knot[ctrl + degree] - knot[ctrl];
            if denom1.abs() > self.error {
                value += (t - knot[ctrl]) / denom1 * self.base_func(knot, t, ctrl, degree - 1);
            }

            let denom2 = knot[ctrl + degree + 1] - knot[ctrl + 1];
            if denom2.abs() > self.error {
                value += (knot[ctrl + degree + 1] - t) / denom2
                    * self.base_func(knot, t, ctrl + 1, degree - 1);
            }

            value
        }
    }
}
