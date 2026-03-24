# stylus-defi-math

Gas-optimized DeFi math primitives for [Arbitrum Stylus](https://arbitrum.io/stylus) smart contracts.

## Modules

| Module | Description | Status |
|--------|-------------|--------|
| `fixed_point` | Wad (18-decimal) and Ray (27-decimal) fixed-point arithmetic | M1 |
| `amm` | AMM pricing curves (constant product, concentrated liquidity, stable swap, TWAP) | M2 |
| `lending` | Interest rate models, utilization curves, health factors | M3 |
| `oracle` | Chainlink price feed integration and normalization | M3 |

## Usage

```toml
[dependencies]
stylus-defi-math = "0.1"
```

```rust
use {
    alloy_primitives::U256,
    core::ops::Mul,
    stylus_defi_math::fixed_point::Wad
};

let price = Wad::from_whole(3000);  // $3,000.00
let qty = Wad::from_raw(U256::from(1_500_000_000_000_000_000u128)); // 1.5
let value = price.mul(qty).unwrap(); // $4,500.00
```

## License

MIT OR Apache-2.0
