# Grant Proposal: `stylus-defi-math`

## Gas-Optimized DeFi Math Primitives for Arbitrum Stylus

---

## 1. Project Overview

**stylus-defi-math** is an open-source Rust crate providing production-ready, gas-optimized DeFi math primitives for Arbitrum Stylus smart contracts. It fills a critical gap in the Stylus ecosystem: while OpenZeppelin's `openzeppelin-stylus` provides token standards and access control, no equivalent library exists for the mathematical foundations that every DeFi protocol requires — fixed-point arithmetic, AMM pricing curves, lending rate models, and oracle integration helpers.

This library is to DeFi what OpenZeppelin Contracts for Stylus is to token standards: the reusable math layer that prevents every team from reimplementing (and re-auditing) the same numerical primitives.

**Repository:** github.com/[TBD]/stylus-defi-math
**License:** MIT OR Apache-2.0
**Crate:** crates.io/crates/stylus-defi-math

---

## 2. Problem Statement

### The Math Gap in Stylus DeFi

Solidity's DeFi ecosystem benefits from battle-tested math libraries:
- **PRBMath** — fixed-point arithmetic (UD60x18, SD59x18)
- **Uniswap v3 libraries** — TickMath, SqrtPriceMath, FullMath
- **Aave/Compound** — interest rate model implementations
- **Chainlink** — price feed integration patterns

Developers building DeFi on Stylus today have **none of these**. Each team must:
1. Reimplement fixed-point math from scratch
2. Port AMM formulas without reference implementations
3. Build oracle integrations without established patterns
4. Hope their math is correct — or pay for a separate audit

This creates three problems:
- **Duplicated effort** across every Stylus DeFi project
- **Security risk** from unreviewed math implementations
- **Adoption friction** that discourages DeFi teams from choosing Stylus

### Why Rust/WASM Changes the Game

Stylus's WASM execution offers 10-100x gas savings for compute-intensive operations. DeFi math — full-precision integer multiplication, exponentiation, logarithms — is exactly where this advantage is largest. But without a shared library, teams can't easily capture this advantage.

---

## 3. Proposed Solution

### Core Modules

#### `fixed_point` — Fixed-Point Arithmetic
- **Wad** (18 decimals) and **Ray** (27 decimals) types with compile-time precision guarantees
- Full arithmetic: add, sub, mul, div, pow, sqrt, ln, exp
- Overflow-checked and unchecked variants
- Rust's type system enforces correct usage (no mixing Wad and Ray without explicit conversion)

#### `amm` — Automated Market Maker Math
- Constant product (x*y=k) swap math with fee handling
- Concentrated liquidity tick math (Uniswap v3-style):
  - `tick_to_sqrt_price`, `sqrt_price_to_tick`
  - Liquidity position math (mint/burn/swap amounts)
- TWAP (Time-Weighted Average Price) accumulators
- Stable swap invariant (Curve-style)

#### `lending` — Lending Protocol Math
- Compound interest calculations (per-second accrual)
- Utilization rate curves (linear, kinked, jump-rate)
- Health factor and liquidation threshold computation
- Collateral ratio math

#### `oracle` — Price Oracle Helpers
- Chainlink AggregatorV3 interface for Stylus
- Price normalization (different decimal counts)
- Staleness checks and circuit breakers
- Multi-oracle median/TWAP patterns

#### `bench` — Gas Benchmarking Suite
- Comparative benchmarks: Stylus vs Solidity for each operation
- Published results in the README showing concrete gas savings
- CI-integrated benchmark regression testing

### Design Principles

1. **Type-driven correctness** — Distinct newtypes for Wad, Ray, Tick, SqrtPrice. The compiler rejects mixing them.
2. **`no_std` compatible** — Works in Stylus's WASM environment with zero allocations on hot paths.
3. **Composable with OpenZeppelin** — Built to layer on top of `openzeppelin-stylus`. Uses their ERC-20 types where applicable.
4. **Gas-optimized** — Leverages Rust's zero-cost abstractions and WASM's native 64-bit arithmetic.
5. **Auditable** — Small, focused modules with extensive property-based tests and formal documentation of mathematical invariants.

---

## 4. Milestones

### Milestone 1: Fixed-Point Arithmetic + Project Foundation (4 weeks)

**Deliverables:**
- Published `stylus-defi-math` crate on crates.io (v0.1.0)
- `fixed_point` module: Wad and Ray types with full arithmetic
- Property-based test suite (using `proptest`)
- Gas benchmarks: Stylus fixed-point vs Solidity PRBMath
- Documentation with mathematical specifications
- CI/CD pipeline (GitHub Actions)

**Acceptance criteria:**
- All arithmetic operations match PRBMath results to full precision
- Gas benchmarks show measurable improvement over Solidity equivalents
- 100% test coverage on `fixed_point` module

**Funding request:** 15,000 ARB

### Milestone 2: AMM Math Primitives (4 weeks)

**Deliverables:**
- `amm` module: constant product, concentrated liquidity, stable swap
- Tick math matching Uniswap v3 TickMath.sol to full precision
- TWAP accumulator implementation
- Example contracts: minimal AMM using the library
- Gas benchmarks vs Solidity Uniswap v3 libraries

**Acceptance criteria:**
- Tick math matches Uniswap v3 reference implementation across full tick range
- Example AMM contract deploys and executes swaps on Arbitrum Sepolia
- Documentation includes mathematical derivations for each formula

**Funding request:** 20,000 ARB

### Milestone 3: Lending Math + Oracle Integration (4 weeks)

**Deliverables:**
- `lending` module: interest accrual, utilization curves, health factors
- `oracle` module: Chainlink integration, price normalization, staleness checks
- Example contracts: minimal lending pool using the library
- Integration tests against Arbitrum Sepolia Chainlink feeds

**Acceptance criteria:**
- Interest calculations match Aave V3 reference to full precision
- Oracle module successfully reads live Chainlink feeds on Arbitrum Sepolia
- Example lending contract demonstrates full borrow/repay cycle

**Funding request:** 20,000 ARB

### Milestone 4: Benchmarks, Documentation, and Ecosystem Integration (2 weeks)

**Deliverables:**
- Comprehensive benchmark suite with published results (README + dedicated page)
- Complete API documentation on docs.rs
- Integration guide showing composition with `openzeppelin-stylus`
- Tutorial: "Build a DeFi protocol on Stylus in 30 minutes"
- v1.0.0 release on crates.io

**Acceptance criteria:**
- Benchmark suite runs in CI with regression detection
- Tutorial produces a working protocol on Arbitrum Sepolia
- Library used in at least one example protocol combining `openzeppelin-stylus` + `stylus-defi-math`

**Funding request:** 10,000 ARB

---

## 5. Budget Summary

| Milestone | Duration | ARB Requested |
|-----------|----------|--------------|
| M1: Fixed-Point Arithmetic | 4 weeks | 15,000 ARB |
| M2: AMM Math | 4 weeks | 20,000 ARB |
| M3: Lending + Oracles | 4 weeks | 20,000 ARB |
| M4: Benchmarks + Docs | 2 weeks | 10,000 ARB |
| **Total** | **14 weeks** | **65,000 ARB** |

At current ARB prices (~$0.35), this is approximately $22,750 USD for 14 weeks of work — well below market rate for specialized Rust/WASM smart contract development, reflecting the project's open-source nature and long-term ecosystem value.

---

## 6. Team

**Solo developer** with:
- PhD in Mathematics — the formal foundations for every formula in this library
- Professional software engineering experience
- Rust expertise with a focus on type-driven, functional design (newtypes, sum types, trait-based domain boundaries)
- WASM development experience
- Active in permissionless open-source development

---

## 7. Expected Impact

### Quantitative
- **Reduction in duplicated code**: Every Stylus DeFi project currently reimplements ~2,000-5,000 lines of math. This library eliminates that.
- **Gas savings**: Benchmarks will quantify Stylus's advantage for DeFi math, providing concrete marketing material for Stylus adoption.
- **Developer onboarding**: The tutorial and examples lower the barrier for DeFi teams considering Stylus.

### Qualitative
- **Security**: One audited math library is safer than N unaudited reimplementations.
- **Ecosystem credibility**: Demonstrates that Stylus has mature DeFi infrastructure, not just token standards.
- **Composability**: Combined with `openzeppelin-stylus`, gives teams a complete foundation for DeFi on Stylus.

### Success Metrics
- crates.io downloads (target: 500+ in first 6 months)
- GitHub stars (target: 100+ in first 6 months)
- Downstream dependents (target: 3+ projects using the library within 6 months)
- Forum/Twitter mentions from Stylus developers

---

## 8. Why Stylus Needs This Now

The Stylus Sprint funded 147 applications across tooling, IDE integration, and cross-chain migration. OpenZeppelin shipped token standards. But **DeFi is the primary value driver for Arbitrum** — it's where the TVL lives, where the fees come from, and where Stylus's gas advantage matters most.

Without shared DeFi math infrastructure, every team that wants to build a DEX, lending protocol, or derivatives platform on Stylus starts from zero. This library changes that equation: start from a tested, documented, gas-benchmarked foundation and build your protocol logic on top.

---

## 9. Related Work

| Project | What it covers | What's missing |
|---------|---------------|----------------|
| `openzeppelin-stylus` | ERC-20/721/1155, access control, pausable | No DeFi math |
| PRBMath (Solidity) | Fixed-point arithmetic | Solidity only, no Stylus |
| Uniswap v3 libs (Solidity) | AMM tick math | Solidity only, no Stylus |
| Stylus SDK | Low-level contract primitives | No domain-specific math |

`stylus-defi-math` fills the gap between the Stylus SDK / OpenZeppelin base layer and application-level DeFi protocols.

---

## 10. Risks and Mitigations

| Risk | Likelihood | Mitigation |
|------|-----------|------------|
| Mathematical errors in implementations | Medium | Property-based testing against Solidity reference implementations; formal documentation of invariants |
| Stylus SDK breaking changes | Low | Pin SDK version; maintain compatibility matrix |
| Low adoption | Medium | Publish benchmarks showing concrete gas savings; create compelling tutorials; engage Stylus developer community |
| Scope creep | Low | Fixed milestone structure; each milestone delivers independently useful functionality |
