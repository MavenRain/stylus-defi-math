//! Concentrated liquidity math (Uniswap v3-style).
//!
//! Provides tick ↔ sqrt-price conversions and liquidity position math.
//! Full implementation is Milestone 2.

use {crate::fixed_point::FixedPointError, alloy_primitives::U256};

/// A tick index. Uniswap v3 uses i24; we use i32 for convenience.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(pub i32);

/// A Q64.96 sqrt-price value, matching Uniswap v3's representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SqrtPrice(pub U256);

/// Minimum tick value (Uniswap v3 range).
pub const MIN_TICK: Tick = Tick(-887272);
/// Maximum tick value.
pub const MAX_TICK: Tick = Tick(887272);

/// Convert a tick index to a Q64.96 sqrt-price.
///
/// Implements the formula: `sqrt(1.0001^tick) * 2^96`
///
/// # Errors
/// Returns [`FixedPointError::Overflow`] if tick is out of range.
pub fn tick_to_sqrt_price(_tick: Tick) -> Result<SqrtPrice, FixedPointError> {
    // TODO(M2): Port Uniswap v3 TickMath.getSqrtRatioAtTick
    // Uses a series of magic-constant multiplications for gas efficiency.
    todo!("Milestone 2: concentrated liquidity tick math")
}

/// Convert a Q64.96 sqrt-price back to the nearest tick index.
///
/// # Errors
/// Returns [`FixedPointError::Overflow`] if price is out of representable range.
pub fn sqrt_price_to_tick(_price: SqrtPrice) -> Result<Tick, FixedPointError> {
    // TODO(M2): Port Uniswap v3 TickMath.getTickAtSqrtRatio
    todo!("Milestone 2: concentrated liquidity tick math")
}
