//! List operations on scalar arrays (ported from C# `ListOperations`).

/// Oversample a list by inserting `samples_per_step` values per original segment.
pub fn over_sample_list(values: &[f32], samples_per_step: usize) -> Vec<f32> {
    if values.len() < 2 {
        return values.to_vec();
    }
    let sps = samples_per_step.max(1);
    let mut out = Vec::with_capacity((values.len() - 1) * sps + 1);
    for w in values.windows(2) {
        let a = w[0];
        let b = w[1];
        for j in 0..sps {
            let t = j as f32 / sps as f32;
            out.push(a + t * (b - a));
        }
    }
    out.push(*values.last().unwrap());
    out
}

/// Subsample a list by taking every `sample_size`-th value, always keeping the last.
pub fn sub_sample_list(values: &[f32], sample_size: usize) -> Vec<f32> {
    if values.is_empty() {
        return Vec::new();
    }
    let step = sample_size.max(1);
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < values.len() {
        out.push(values[i]);
        i += step;
    }
    if *out.last().unwrap() != *values.last().unwrap() {
        out.push(*values.last().unwrap());
    }
    out
}

/// Index of the maximum value in a list.
pub fn index_of_max_value(values: &[f32]) -> Option<usize> {
    let mut max = f32::MIN;
    let mut idx = None;
    for (i, &v) in values.iter().enumerate() {
        if v > max {
            max = v;
            idx = Some(i);
        }
    }
    idx
}

/// Index of the minimum value in a list.
pub fn index_of_min_value(values: &[f32]) -> Option<usize> {
    let mut min = f32::MAX;
    let mut idx = None;
    for (i, &v) in values.iter().enumerate() {
        if v < min {
            min = v;
            idx = Some(i);
        }
    }
    idx
}
