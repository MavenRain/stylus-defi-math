//! Utilization rate curves for lending protocols.
//!
//! Maps pool utilization (borrows / total_liquidity) to a borrow interest rate.
//!
//! Full implementation is Milestone 3.

use {
    crate::fixed_point::{FixedPointError, Ray},
    alloy_primitives::U256,
    core::ops::Div,
};

/// A kinked (jump-rate) interest rate model.
///
/// Below `optimal_utilization`, the rate rises linearly at `base_rate + slope1 * utilization`.
/// Above it, the rate jumps: `base_rate + slope1 * optimal + slope2 * (utilization - optimal)`.
#[derive(Debug, Clone, Copy)]
pub struct KinkedRateModel {
    /// The utilization ratio at which the kink occurs (Ray).
    pub optimal_utilization: Ray,
    /// Base borrow rate at 0% utilization (Ray, per-second).
    pub base_rate: Ray,
    /// Slope below the kink (Ray).
    pub slope1: Ray,
    /// Slope above the kink (Ray).
    pub slope2: Ray,
}

/// Compute the utilization ratio: `total_borrows / total_liquidity`.
///
/// Returns a Ray value in [0, 1e27].
pub fn utilization_rate(
    total_borrows: U256,
    total_liquidity: U256,
) -> Result<Ray, FixedPointError> {
    if total_liquidity == U256::ZERO {
        Ok(Ray::zero())
    } else {
        Ray::from_raw(total_borrows).div(Ray::from_raw(total_liquidity))
    }
}

/// Compute the borrow rate for a given utilization under a kinked model.
pub fn borrow_rate(_model: &KinkedRateModel, _utilization: Ray) -> Result<Ray, FixedPointError> {
    // TODO(M3): Piecewise linear rate calculation
    todo!("Milestone 3: kinked rate model")
}
