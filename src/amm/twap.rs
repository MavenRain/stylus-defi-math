//! Time-Weighted Average Price (TWAP) accumulators.
//!
//! Provides a cumulative price accumulator that can be sampled at
//! two points in time to derive a TWAP, matching the pattern used
//! by Uniswap v2/v3 oracles.
//!
//! Full implementation is Milestone 2.

use {
    crate::fixed_point::{FixedPointError, Wad},
    alloy_primitives::U256,
};

/// A snapshot of a cumulative price accumulator at a given timestamp.
#[derive(Debug, Clone, Copy)]
pub struct Observation {
    /// Block timestamp (seconds).
    pub timestamp: u64,
    /// Cumulative price (price × seconds, in Wad units).
    pub price_cumulative: U256,
}

/// Record a new observation given the current price and time elapsed.
///
/// Accumulates `price * elapsed_seconds` into the cumulative sum.
pub fn accumulate(
    prev: Observation,
    current_price: Wad,
    current_timestamp: u64,
) -> Result<Observation, FixedPointError> {
    let elapsed = U256::from(current_timestamp.saturating_sub(prev.timestamp));
    let (increment, overflow) = current_price.raw().overflowing_mul(elapsed);
    if overflow {
        Err(FixedPointError::Overflow)
    } else {
        let (price_cumulative, overflow) = prev.price_cumulative.overflowing_add(increment);
        if overflow {
            Err(FixedPointError::Overflow)
        } else {
            Ok(Observation {
                timestamp: current_timestamp,
                price_cumulative,
            })
        }
    }
}

/// Compute the TWAP between two observations.
///
/// Returns the average price (Wad) over the interval.
///
/// # Errors
/// Returns [`FixedPointError::DivisionByZero`] if the observations share the same timestamp.
pub fn twap(a: Observation, b: Observation) -> Result<Wad, FixedPointError> {
    let (earlier, later) = if a.timestamp <= b.timestamp {
        (a, b)
    } else {
        (b, a)
    };
    let elapsed = later.timestamp.saturating_sub(earlier.timestamp);
    if elapsed == 0 {
        return Err(FixedPointError::DivisionByZero);
    }
    let delta = later.price_cumulative - earlier.price_cumulative;
    Ok(Wad::from_raw(delta / U256::from(elapsed)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twap_constant_price() {
        let price = Wad::from_raw(U256::from(2_000_000_000_000_000_000u128)); // 2.0
        let obs0 = Observation {
            timestamp: 100,
            price_cumulative: U256::ZERO,
        };
        let obs1 = accumulate(obs0, price, 200).unwrap();
        let obs2 = accumulate(obs1, price, 300).unwrap();
        let avg = twap(obs1, obs2).unwrap();
        assert_eq!(avg, price);
    }
}
