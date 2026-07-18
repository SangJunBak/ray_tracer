use rand::RngExt;
pub use std::f64::consts::PI;

pub const INFINITY: f64 = f64::INFINITY;

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

/// Returns a random real in [min,max).
pub fn random_double_range(min: f64, max: f64) -> f64 {
    rand::rng().random_range(min..max)
}

/// Returns a random real in [0,1).
pub fn random_double() -> f64 {
    random_double_range(0.0, 1.0)
}
