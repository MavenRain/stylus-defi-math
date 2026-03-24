//! Chainlink AggregatorV3 interface for Stylus contracts.
//!
//! Provides a type-safe wrapper around Chainlink price feeds deployed
//! on Arbitrum, with staleness checks and decimal normalization.
//!
//! Full implementation is Milestone 3.

use {crate::fixed_point::Wad, alloy_primitives::U256, alloy_sol_types::sol};

// Generate the Chainlink AggregatorV3Interface bindings.
sol! {
    interface IAggregatorV3 {
        function latestRoundData()
            external
            view
            returns (
                uint80 roundId,
                int256 answer,
                uint256 startedAt,
                uint256 updatedAt,
                uint80 answeredInRound
            );

        function decimals() external view returns (uint8);
    }
}

/// A validated price reading from a Chainlink feed.
#[derive(Debug, Clone, Copy)]
pub struct PriceReading {
    /// The price as a Wad (18 decimals), regardless of feed's native decimals.
    pub price: Wad,
    /// The block timestamp when this price was last updated.
    pub updated_at: u64,
    /// The round ID from Chainlink.
    pub round_id: u64,
}

/// Maximum acceptable staleness for a price feed (in seconds).
/// Defaults to 1 hour; callers should override per-feed.
pub const DEFAULT_MAX_STALENESS: u64 = 3600;

/// Check whether a price reading is stale.
pub fn is_stale(reading: &PriceReading, current_timestamp: u64, max_staleness: u64) -> bool {
    current_timestamp.saturating_sub(reading.updated_at) > max_staleness
}

/// Normalize a raw Chainlink answer (with `feed_decimals`) to Wad (18 decimals).
pub fn normalize_to_wad(answer: U256, feed_decimals: u8) -> Wad {
    match feed_decimals.cmp(&18) {
        core::cmp::Ordering::Less => {
            let scale = U256::from(10u64).pow(U256::from(18 - feed_decimals));
            Wad::from_raw(answer * scale)
        }
        core::cmp::Ordering::Greater => {
            let scale = U256::from(10u64).pow(U256::from(feed_decimals - 18));
            Wad::from_raw(answer / scale)
        }
        core::cmp::Ordering::Equal => Wad::from_raw(answer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_8_decimals() {
        // ETH/USD at $3000 from an 8-decimal feed: 300_000_000_000 (3000 * 1e8)
        let answer = U256::from(300_000_000_000u64);
        let wad = normalize_to_wad(answer, 8);
        // Should be 3000 * 1e18
        assert_eq!(wad, Wad::from_whole(3000));
    }

    #[test]
    fn normalize_18_decimals_noop() {
        let answer = U256::from(1_500_000_000_000_000_000u128);
        let wad = normalize_to_wad(answer, 18);
        assert_eq!(wad.raw(), answer);
    }

    #[test]
    fn staleness_check() {
        let reading = PriceReading {
            price: Wad::from_whole(3000),
            updated_at: 1000,
            round_id: 42,
        };
        assert!(!is_stale(&reading, 2000, 3600));
        assert!(is_stale(&reading, 5000, 3600));
    }
}
