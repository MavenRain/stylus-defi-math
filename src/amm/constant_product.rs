//! Constant-product AMM math (`x · y = k`).
//!
//! Provides swap amount calculations and fee handling for the classic
//! Uniswap v2-style invariant.

use {
    crate::fixed_point::{FixedPointError, Wad},
    alloy_primitives::U256,
};

/// The fee numerator and denominator representation.
///
/// A fee of 0.3% is `Fee { numerator: 3, denominator: 1000 }`.
#[derive(Debug, Clone, Copy)]
pub struct Fee {
    pub numerator: u64,
    pub denominator: u64,
}

impl Fee {
    /// Standard Uniswap v2 fee: 0.3%.
    pub const UNISWAP_V2: Self = Self {
        numerator: 3,
        denominator: 1000,
    };

    /// The "one minus fee" fraction as (num, denom).
    fn complement(self) -> (U256, U256) {
        (
            U256::from(self.denominator - self.numerator),
            U256::from(self.denominator),
        )
    }
}

/// Compute the output amount for a constant-product swap.
///
/// Given reserves `(reserve_in, reserve_out)` and an `amount_in`,
/// returns the `amount_out` after applying `fee`.
///
/// Formula: `amount_out = reserve_out · amount_in_after_fee / (reserve_in + amount_in_after_fee)`
pub fn get_amount_out(
    reserve_in: U256,
    reserve_out: U256,
    amount_in: U256,
    fee: Fee,
) -> Result<U256, FixedPointError> {
    if reserve_in == U256::ZERO || reserve_out == U256::ZERO {
        Err(FixedPointError::DivisionByZero)
    } else {
        let (fee_num, fee_den) = fee.complement();
        let amount_in_with_fee = amount_in * fee_num;
        let numerator = amount_in_with_fee * reserve_out;
        let denominator = reserve_in * fee_den + amount_in_with_fee;
        Ok(numerator / denominator)
    }
}

/// Compute the input amount required to receive `amount_out`.
///
/// Inverse of [`get_amount_out`].
pub fn get_amount_in(
    reserve_in: U256,
    reserve_out: U256,
    amount_out: U256,
    fee: Fee,
) -> Result<U256, FixedPointError> {
    if reserve_in == U256::ZERO || reserve_out == U256::ZERO || amount_out >= reserve_out {
        Err(FixedPointError::DivisionByZero)
    } else {
        let (fee_num, fee_den) = fee.complement();
        let numerator = reserve_in * amount_out * fee_den;
        let denominator = (reserve_out - amount_out) * fee_num;
        // +1 to round up (taker pays the rounding)
        Ok(numerator / denominator + U256::from(1))
    }
}

/// Compute the share of LP tokens to mint for a deposit.
///
/// `total_supply == 0` on first deposit returns `sqrt(amount_a * amount_b)`.
pub fn mint_liquidity(
    amount_a: U256,
    amount_b: U256,
    reserve_a: U256,
    reserve_b: U256,
    total_supply: U256,
) -> Result<U256, FixedPointError> {
    use core::ops::Mul;
    if total_supply == U256::ZERO {
        let product = Wad::from_raw(amount_a).mul(Wad::from_raw(amount_b))?;
        Wad::from_raw(product.raw()).sqrt().map(|w| w.raw())
    } else {
        let share_a = amount_a * total_supply / reserve_a;
        let share_b = amount_b * total_supply / reserve_b;
        Ok(core::cmp::min(share_a, share_b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_basic() {
        let reserve_in = U256::from(1_000_000u64);
        let reserve_out = U256::from(1_000_000u64);
        let amount_in = U256::from(1_000u64);
        let out = get_amount_out(reserve_in, reserve_out, amount_in, Fee::UNISWAP_V2).unwrap();
        // With 0.3% fee on 1:1 pool, output < input
        assert!(out < amount_in);
        assert!(out > U256::ZERO);
    }

    #[test]
    fn get_amount_in_inverts_get_amount_out() {
        // get_amount_in on the SAME reserves should recover the original input
        // (within integer rounding of +1 from the ceiling division).
        let r_in = U256::from(1_000_000u64);
        let r_out = U256::from(1_000_000u64);
        let amt = U256::from(10_000u64);
        let fee = Fee::UNISWAP_V2;
        let out = get_amount_out(r_in, r_out, amt, fee).unwrap();
        let back = get_amount_in(r_in, r_out, out, fee).unwrap();
        let diff = if back > amt { back - amt } else { amt - back };
        assert!(diff <= U256::from(1), "diff was {diff}");
    }
}
