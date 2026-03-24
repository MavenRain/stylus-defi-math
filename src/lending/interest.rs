//! Compound interest calculations.
//!
//! Computes accrued interest using per-second compounding, matching
//! the approach used by Aave V3 and Compound V3.
//!
//! Full implementation is Milestone 3.

use {
    crate::fixed_point::{FixedPointError, Ray},
    core::ops::{Add, Mul},
};

/// Compute compound interest: `principal * (1 + rate)^seconds`.
///
/// Uses Ray precision for the rate. Result is in Ray.
/// Implemented via exponentiation by squaring for gas efficiency.
///
/// # Arguments
/// - `rate` — per-second interest rate in Ray
/// - `seconds` — number of seconds elapsed
/// - `principal` — the principal amount in Ray
pub fn compound(_rate: Ray, _seconds: u64, _principal: Ray) -> Result<Ray, FixedPointError> {
    // TODO(M3): Exponentiation by squaring: (1 + rate)^seconds in Ray
    // This is the core of Aave's MathUtils.calculateCompoundedInterest
    todo!("Milestone 3: compound interest via exp-by-squaring")
}

/// Compute simple (linear) interest: `principal * rate * seconds`.
///
/// Useful as a gas-cheaper approximation for short durations.
pub fn linear(rate: Ray, seconds: u64, principal: Ray) -> Result<Ray, FixedPointError> {
    let time_factor = Ray::from_raw(rate.raw() * alloy_primitives::U256::from(seconds));
    principal.mul(Ray::one().add(time_factor)?)
}
