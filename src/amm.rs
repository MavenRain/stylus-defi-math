//! AMM (Automated Market Maker) math primitives.
//!
//! ## Submodules
//!
//! - [`constant_product`] — x·y = k swap math with fee handling
//! - [`concentrated`] — Concentrated liquidity tick math (Uniswap v3-style)
//! - [`stable_swap`] — Stable swap invariant (Curve-style)
//! - [`twap`] — Time-Weighted Average Price accumulators

pub mod concentrated;
pub mod constant_product;
pub mod stable_swap;
pub mod twap;
