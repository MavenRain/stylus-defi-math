#![cfg_attr(not(feature = "std"), no_std)]
#![doc = include_str!("../README.md")]

//! # stylus-defi-math
//!
//! Gas-optimized DeFi math primitives for Arbitrum Stylus.
//!
//! ## Modules
//!
//! - [`fixed_point`] — Wad (18-decimal) and Ray (27-decimal) fixed-point arithmetic
//! - [`amm`] — AMM pricing curves (constant product, concentrated liquidity, stable swap)
//! - [`lending`] — Interest rate models and health factor computation
//! - [`oracle`] — Chainlink price feed integration and normalization

pub mod amm;
pub mod fixed_point;
pub mod lending;
pub mod oracle;
