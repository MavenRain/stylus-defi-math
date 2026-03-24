//! Stable swap invariant math (Curve-style).
//!
//! Implements the StableSwap invariant: `A·n^n·∑x + D = A·D·n^n + D^(n+1) / (n^n·∏x)`
//!
//! Full implementation is Milestone 2.

use {crate::fixed_point::FixedPointError, alloy_primitives::U256};

/// The amplification coefficient for a stable pool.
#[derive(Debug, Clone, Copy)]
pub struct Amplification(pub U256);

/// Compute the StableSwap invariant `D` given reserves and amplification.
///
/// Uses Newton's method to find D satisfying the Curve invariant.
///
/// # Errors
/// Returns [`FixedPointError::Overflow`] if Newton's method does not converge.
pub fn compute_d(_reserves: &[U256], _amp: Amplification) -> Result<U256, FixedPointError> {
    // TODO(M2): Newton's method for the Curve invariant
    todo!("Milestone 2: stable swap D computation")
}

/// Compute the output amount for a stable swap between two assets.
///
/// Given the pool reserves, amplification, and input amount for asset `i`,
/// returns the output amount of asset `j`.
pub fn get_dy(
    _reserves: &[U256],
    _amp: Amplification,
    _i: usize,
    _j: usize,
    _dx: U256,
) -> Result<U256, FixedPointError> {
    // TODO(M2): Compute y from the invariant, return dy = old_y - new_y
    todo!("Milestone 2: stable swap output calculation")
}
