//! Lending protocol math primitives.
//!
//! ## Submodules
//!
//! - [`interest`] — Compound interest accrual (per-second)
//! - [`utilization`] — Utilization rate curves (linear, kinked/jump-rate)
//! - [`health`] — Health factor and liquidation threshold math

pub mod health;
pub mod interest;
pub mod utilization;
