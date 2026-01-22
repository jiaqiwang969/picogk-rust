use std::fmt;

#[derive(Clone)]
pub struct Bisection {
    epsilon: f32,
    min_input: f32,
    max_input: f32,
    target_output: f32,
    func: std::sync::Arc<dyn Fn(f32) -> f32 + Send + Sync>,
    iterations: u32,
    max_iterations: u32,
    remaining_diff: f32,
    best_guess: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BisectionError {
    NoValidLimits,
    MaxIterationsReached,
}

impl fmt::Display for BisectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BisectionError::NoValidLimits => write!(f, "No valid limits."),
            BisectionError::MaxIterationsReached => {
                write!(f, "No solution reached after max number of iterations.")
            }
        }
    }
}

impl std::error::Error for BisectionError {}

impl Bisection {
    /// Bisection solver to approximate an input value such that `func(input) ~= target_output`.
    ///
    /// Ported from C# ShapeKernel `Bisection` utility.
    pub fn new<F>(
        func: F,
        min_input: f32,
        max_input: f32,
        target_output: f32,
        epsilon: f32,
        max_iterations: u32,
    ) -> Self
    where
        F: Fn(f32) -> f32 + Send + Sync + 'static,
    {
        Self {
            epsilon,
            min_input,
            max_input,
            target_output,
            func: std::sync::Arc::new(func),
            iterations: 0,
            max_iterations,
            remaining_diff: max_input - min_input,
            best_guess: min_input,
        }
    }

    fn output_from_func(&self, input: f32) -> f32 {
        (self.func)(input) - self.target_output
    }

    pub fn find_optimal_input(&mut self) -> Result<f32, BisectionError> {
        let mut min = self.min_input;
        let mut max = self.max_input;

        let out_min = self.output_from_func(min);
        let out_max = self.output_from_func(max);
        if out_min * out_max >= 0.0 {
            return Err(BisectionError::NoValidLimits);
        }

        let mut mid = min;
        self.remaining_diff = max - min;

        while self.remaining_diff >= self.epsilon {
            mid = 0.5 * (min + max);

            let out_mid = self.output_from_func(mid);
            if out_mid == 0.0 {
                break;
            }

            if out_mid * self.output_from_func(min) < 0.0 {
                max = mid;
            } else {
                min = mid;
            }

            self.remaining_diff = max - min;
            self.iterations += 1;
            self.best_guess = mid;

            if self.iterations == self.max_iterations {
                return Err(BisectionError::MaxIterationsReached);
            }
        }

        Ok(mid)
    }

    pub fn iterations(&self) -> u32 {
        self.iterations
    }

    pub fn remaining_diff(&self) -> f32 {
        self.remaining_diff
    }

    pub fn best_guess(&self) -> f32 {
        self.best_guess
    }
}
