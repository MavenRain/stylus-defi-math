//! Health factor and liquidation math.
//!
//! Computes whether a position is solvent and the liquidation
//! amounts if it falls below the threshold.
//!
//! Full implementation is Milestone 3.

use {
    crate::fixed_point::{FixedPointError, Wad},
    alloy_primitives::U256,
    core::ops::{Div, Mul},
};

/// Compute the health factor of a lending position.
///
/// `health_factor = (collateral_value * liquidation_threshold) / debt_value`
///
/// A health factor < 1.0 (i.e., < WAD) means the position is liquidatable.
pub fn health_factor(
    collateral_value: Wad,
    debt_value: Wad,
    liquidation_threshold: Wad,
) -> Result<Wad, FixedPointError> {
    if debt_value.is_zero() {
        // No debt → infinite health (we cap at max Wad)
        Ok(Wad::from_raw(U256::MAX))
    } else {
        collateral_value.mul(liquidation_threshold)?.div(debt_value)
    }
}

/// Whether a position is liquidatable (health factor < 1.0).
pub fn is_liquidatable(
    collateral_value: Wad,
    debt_value: Wad,
    liquidation_threshold: Wad,
) -> Result<bool, FixedPointError> {
    health_factor(collateral_value, debt_value, liquidation_threshold).map(|hf| hf < Wad::one())
}

/// Maximum debt that can be liquidated in a single liquidation call.
///
/// Typically 50% of the debt (the "close factor").
pub fn max_liquidation_amount(debt_value: Wad, close_factor: Wad) -> Result<Wad, FixedPointError> {
    debt_value.mul(close_factor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn healthy_position() {
        let collateral = Wad::from_whole(150); // $150
        let debt = Wad::from_whole(100); // $100
        // 80% liquidation threshold
        let threshold = Wad::from_raw(U256::from(800_000_000_000_000_000u128));
        let hf = health_factor(collateral, debt, threshold).unwrap();
        // 150 * 0.8 / 100 = 1.2 → healthy
        assert!(hf > Wad::one());
    }

    #[test]
    fn undercollateralized() {
        let collateral = Wad::from_whole(80);
        let debt = Wad::from_whole(100);
        let threshold = Wad::from_raw(U256::from(800_000_000_000_000_000u128));
        assert!(is_liquidatable(collateral, debt, threshold).unwrap());
    }
}
