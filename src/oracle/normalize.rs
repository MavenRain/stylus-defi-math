//! Price normalization utilities.
//!
//! Helpers for combining prices from feeds with different decimal
//! precisions, computing derived prices (e.g., cross-rates), and
//! scaling between token decimal counts.

use {
    crate::fixed_point::{FixedPointError, Wad},
    alloy_primitives::U256,
    core::ops::{Div, Mul},
};

/// Scale a token amount from its native decimals to Wad (18 decimals).
///
/// For example, USDC (6 decimals): `scale_to_wad(1_000_000, 6)` → 1e18.
pub fn scale_to_wad(amount: U256, token_decimals: u8) -> Wad {
    match token_decimals.cmp(&18) {
        core::cmp::Ordering::Less => {
            let scale = U256::from(10u64).pow(U256::from(18 - token_decimals));
            Wad::from_raw(amount * scale)
        }
        core::cmp::Ordering::Greater => {
            let scale = U256::from(10u64).pow(U256::from(token_decimals - 18));
            Wad::from_raw(amount / scale)
        }
        core::cmp::Ordering::Equal => Wad::from_raw(amount),
    }
}

/// Scale a Wad value back to a token's native decimals.
///
/// Inverse of [`scale_to_wad`]. Truncates (rounds toward zero).
pub fn scale_from_wad(value: Wad, token_decimals: u8) -> U256 {
    match token_decimals.cmp(&18) {
        core::cmp::Ordering::Less => {
            let scale = U256::from(10u64).pow(U256::from(18 - token_decimals));
            value.raw() / scale
        }
        core::cmp::Ordering::Greater => {
            let scale = U256::from(10u64).pow(U256::from(token_decimals - 18));
            value.raw() * scale
        }
        core::cmp::Ordering::Equal => value.raw(),
    }
}

/// Compute a cross-rate from two USD-denominated prices.
///
/// `price_a_b = price_a_usd / price_b_usd`
///
/// Both inputs and output are in Wad.
pub fn cross_rate(price_a_usd: Wad, price_b_usd: Wad) -> Result<Wad, FixedPointError> {
    price_a_usd.div(price_b_usd)
}

/// Compute the USD value of a token amount.
///
/// `value = amount_wad * price_usd_wad`
pub fn usd_value(amount_wad: Wad, price_usd: Wad) -> Result<Wad, FixedPointError> {
    amount_wad.mul(price_usd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usdc_scaling() {
        // 1 USDC = 1_000_000 raw (6 decimals)
        let one_usdc = U256::from(1_000_000u64);
        let wad = scale_to_wad(one_usdc, 6);
        assert_eq!(wad, Wad::from_whole(1));

        let back = scale_from_wad(wad, 6);
        assert_eq!(back, one_usdc);
    }

    #[test]
    fn eth_cross_rate() {
        let eth_usd = Wad::from_whole(3000);
        let btc_usd = Wad::from_whole(60000);
        let eth_btc = cross_rate(eth_usd, btc_usd).unwrap();
        // 3000/60000 = 0.05
        let expected = Wad::from_raw(U256::from(50_000_000_000_000_000u128));
        assert_eq!(eth_btc, expected);
    }
}
