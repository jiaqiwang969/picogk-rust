use nalgebra::Vector3;

/// Switch rows (X) and columns (Y) within the grid.
pub fn inverse_grid(grid: &[Vec<Vector3<f32>>]) -> Vec<Vec<Vector3<f32>>> {
    if grid.is_empty() {
        return Vec::new();
    }

    let cols = grid[0].len();
    let mut inverse = Vec::with_capacity(cols);
    for col in 0..cols {
        let mut points = Vec::with_capacity(grid.len());
        for row in grid {
            points.push(row[col]);
        }
        inverse.push(points);
    }
    inverse
}

/// Add a row (in X) at the end.
pub fn add_list_in_x(
    mut grid: Vec<Vec<Vector3<f32>>>,
    points: Vec<Vector3<f32>>,
) -> Vec<Vec<Vector3<f32>>> {
    grid.push(points);
    grid
}

/// Remove a row (in X) at the specified index.
pub fn remove_list_in_x(mut grid: Vec<Vec<Vector3<f32>>>, index: usize) -> Vec<Vec<Vector3<f32>>> {
    grid.remove(index);
    grid
}

/// Return the row (in X) at the specified index (cloned).
pub fn get_list_in_x(grid: &[Vec<Vector3<f32>>], index: usize) -> Vec<Vector3<f32>> {
    grid[index].clone()
}

/// Add a column (in Y) at the end.
pub fn add_list_in_y(
    grid: Vec<Vec<Vector3<f32>>>,
    points: Vec<Vector3<f32>>,
) -> Vec<Vec<Vector3<f32>>> {
    let inverse = inverse_grid(&grid);
    let inverse = add_list_in_x(inverse, points);
    inverse_grid(&inverse)
}

/// Remove a column (in Y) at the specified index.
pub fn remove_list_in_y(grid: Vec<Vec<Vector3<f32>>>, index: usize) -> Vec<Vec<Vector3<f32>>> {
    let mut inverse = inverse_grid(&grid);
    inverse.remove(index);
    inverse_grid(&inverse)
}

/// Return the column (in Y) at the specified index (cloned).
pub fn get_list_in_y(grid: &[Vec<Vector3<f32>>], index: usize) -> Vec<Vector3<f32>> {
    let inverse = inverse_grid(grid);
    inverse[index].clone()
}
