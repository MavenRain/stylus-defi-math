//! Fixed-point arithmetic types for DeFi calculations.
//!
//! Two precision levels:
//! - [`Wad`] — 18 decimal places (standard ERC-20 / DeFi precision)
//! - [`Ray`] — 27 decimal places (interest rate accrual precision, a la Aave)
//!
//! The type system prevents accidentally mixing precisions. Explicit
//! conversion via [`Wad::to_ray`] / [`Ray::to_wad`] is required.

use {
    alloy_primitives::U256,
    core::{
        fmt,
        ops::{Add, Div, Mul, Sub},
    },
};

/// 512-bit unsigned integer for overflow-safe intermediate products.
type U512 = alloy_primitives::Uint<512, 8>;

/// 1e18 — the scaling factor for Wad values.
pub const WAD: U256 = U256::from_limbs([1_000_000_000_000_000_000, 0, 0, 0]);

/// 1e9 — conversion factor between Wad and Ray (1e27 / 1e18).
pub const WAD_RAY_RATIO: U256 = U256::from_limbs([1_000_000_000, 0, 0, 0]);

/// Half a Wad, for rounding.
pub const HALF_WAD: U256 = U256::from_limbs([500_000_000_000_000_000, 0, 0, 0]);

/// 1e27 computed correctly for U256. (1e18 * 1e9)
fn ray_unit() -> U256 {
    WAD * WAD_RAY_RATIO
}

fn half_ray() -> U256 {
    ray_unit() / U256::from(2)
}

// ---------------------------------------------------------------------------
// Widening helpers — lift U256 → U512 for overflow-safe intermediates
// ---------------------------------------------------------------------------

/// Widen a U256 to U512 (zero-extend).
fn widen(x: U256) -> U512 {
    U512::from_limbs([
        x.as_limbs()[0],
        x.as_limbs()[1],
        x.as_limbs()[2],
        x.as_limbs()[3],
        0,
        0,
        0,
        0,
    ])
}

/// Narrow a U512 back to U256, returning Overflow if the high limbs are nonzero.
fn narrow(x: U512) -> Result<U256, FixedPointError> {
    let limbs = x.as_limbs();
    if limbs[4] | limbs[5] | limbs[6] | limbs[7] != 0 {
        Err(FixedPointError::Overflow)
    } else {
        Ok(U256::from_limbs([limbs[0], limbs[1], limbs[2], limbs[3]]))
    }
}

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

/// Errors arising from fixed-point arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedPointError {
    /// Multiplication or addition would overflow U256.
    Overflow,
    /// Division by zero.
    DivisionByZero,
}

impl fmt::Display for FixedPointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => write!(f, "fixed-point overflow"),
            Self::DivisionByZero => write!(f, "division by zero"),
        }
    }
}

// ---------------------------------------------------------------------------
// Wad (18 decimals)
// ---------------------------------------------------------------------------

/// An 18-decimal fixed-point value.
///
/// Internally a `U256`. One `Wad` unit equals 1e18 in raw representation.
///
/// ```
/// use {
///     core::ops::Add,
///     stylus_defi_math::fixed_point::{Wad, WAD}
/// };
/// let one = Wad::one();
/// let two = one.add(one).unwrap();
/// assert_eq!(two.raw(), WAD + WAD);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Wad(U256);

// -- Arithmetic ---------------------------------------------------------

impl Add for Wad {
    type Output = Result<Self, FixedPointError>;
    /// Checked addition.
    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        let (result, overflow) = self.0.overflowing_add(rhs.0);
        if overflow {
            Err(FixedPointError::Overflow)
        } else {
            Ok(Self(result))
        }
    }
}

impl Sub for Wad {
    type Output = Result<Self, FixedPointError>;

    /// Checked subtraction. Returns `Overflow` on underflow.
    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        let (result, overflow) = self.0.overflowing_sub(rhs.0);
        if overflow {
            Err(FixedPointError::Overflow)
        } else {
            Ok(Self(result))
        }
    }
}

impl Mul for Wad {
    type Output = Result<Self, FixedPointError>;
    /// Wad multiplication: `(a * b + HALF_WAD) / WAD`.
    ///
    /// Uses a 512-bit intermediate to avoid overflow. Rounds to nearest.
    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        if self.is_zero() || rhs.is_zero() {
            return Ok(Self::zero());
        }
        let product = widen(self.0) * widen(rhs.0);
        let rounded = product + widen(HALF_WAD);
        narrow(rounded / widen(WAD)).map(Self)
    }
}

impl Div for Wad {
    type Output = Result<Self, FixedPointError>;

    /// Wad division: `(a * WAD + b/2) / b`.
    #[inline]
    fn div(self, rhs: Self) -> Result<Self, FixedPointError> {
        if rhs.is_zero() {
            return Err(FixedPointError::DivisionByZero);
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        let scaled = widen(self.0) * widen(WAD);
        let rounded = scaled + widen(rhs.0 / U256::from(2));
        narrow(rounded / widen(rhs.0)).map(Self)
    }
}

impl Wad {
    /// Wrap a raw U256 value as a Wad.
    /// The caller asserts this value is already scaled by 1e18.
    #[inline]
    pub const fn from_raw(raw: U256) -> Self {
        Self(raw)
    }

    /// The underlying U256.
    #[inline]
    pub const fn raw(self) -> U256 {
        self.0
    }

    /// Zero.
    #[inline]
    pub const fn zero() -> Self {
        Self(U256::ZERO)
    }

    /// One (1e18).
    #[inline]
    pub const fn one() -> Self {
        Self(WAD)
    }

    /// Create from a whole number (e.g., `Wad::from_whole(5)` = 5e18).
    #[inline]
    pub fn from_whole(n: u64) -> Self {
        Self(U256::from(n) * WAD)
    }

    /// Whether this value is zero.
    #[inline]
    pub fn is_zero(self) -> bool {
        self.0 == U256::ZERO
    }

    /// Integer square root of a Wad value, returning a Wad.
    ///
    /// Computes `sqrt(self * WAD)` so the result is properly scaled.
    /// Uses Newton's method via `try_fold` for convergence.
    pub fn sqrt(self) -> Result<Self, FixedPointError> {
        if self.is_zero() {
            Ok(Self::zero())
        } else {
            // sqrt(self.0 * WAD) — compute the product in U512 to avoid overflow,
            // then narrow back to U256 for Newton's method.
            let product = widen(self.0) * widen(WAD);
            let x = narrow(product).unwrap_or(self.0); // Fallback for very large values: approximate as sqrt(self) * 1e9
            // If the narrow succeeded, compute sqrt directly. Otherwise use fallback.
            Ok(Self(if narrow(product).is_ok() {
                sqrt_u256(x)
            } else {
                sqrt_u256(self.0) * U256::from(1_000_000_000u64)
            }))
        }
    }

    // -- Conversions --------------------------------------------------------

    /// Convert to Ray precision (multiply by 1e9).
    #[inline]
    pub fn to_ray(self) -> Result<Ray, FixedPointError> {
        let (result, overflow) = self.0.overflowing_mul(WAD_RAY_RATIO);
        if overflow {
            Err(FixedPointError::Overflow)
        } else {
            Ok(Ray::from_raw(result))
        }
    }
}

// ---------------------------------------------------------------------------
// Ray (27 decimals)
// ---------------------------------------------------------------------------

/// A 27-decimal fixed-point value, used for high-precision interest rate math.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Ray(U256);

impl Add for Ray {
    type Output = Result<Self, FixedPointError>;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        let (result, overflow) = self.0.overflowing_add(rhs.0);
        if overflow {
            Err(FixedPointError::Overflow)
        } else {
            Ok(Self(result))
        }
    }
}

impl Sub for Ray {
    type Output = Result<Self, FixedPointError>;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        let (result, overflow) = self.0.overflowing_sub(rhs.0);
        if overflow {
            Err(FixedPointError::Overflow)
        } else {
            Ok(Self(result))
        }
    }
}

impl Mul for Ray {
    type Output = Result<Self, FixedPointError>;

    /// Ray multiplication: `(a * b + HALF_RAY) / RAY`.
    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        if self.is_zero() || rhs.is_zero() {
            Ok(Self::zero())
        } else {
            let product = widen(self.0) * widen(rhs.0);
            let rounded = product + widen(half_ray());
            narrow(rounded / widen(ray_unit())).map(Self)
        }
    }
}

impl Div for Ray {
    type Output = Result<Self, FixedPointError>;

    /// Ray division: `(a * RAY + b/2) / b`.
    #[inline]
    fn div(self, rhs: Self) -> Self::Output {
        match () {
            _ if rhs.is_zero() => Err(FixedPointError::DivisionByZero),
            _ if self.is_zero() => Ok(Self::zero()),
            _ => {
                let scaled = widen(self.0) * widen(ray_unit());
                let rounded = scaled + widen(rhs.0 / U256::from(2));
                narrow(rounded / widen(rhs.0)).map(Self)
            }
        }
    }
}

impl Ray {
    #[inline]
    pub const fn from_raw(raw: U256) -> Self {
        Self(raw)
    }

    #[inline]
    pub const fn raw(self) -> U256 {
        self.0
    }

    #[inline]
    pub const fn zero() -> Self {
        Self(U256::ZERO)
    }

    #[inline]
    pub fn one() -> Self {
        Self(ray_unit())
    }

    #[inline]
    pub fn from_whole(n: u64) -> Self {
        Self(U256::from(n) * ray_unit())
    }

    #[inline]
    pub fn is_zero(self) -> bool {
        self.0 == U256::ZERO
    }

    /// Convert to Wad precision (divide by 1e9, rounding to nearest).
    #[inline]
    pub fn to_wad(self) -> Wad {
        let half = WAD_RAY_RATIO / U256::from(2);
        Wad::from_raw((self.0 + half) / WAD_RAY_RATIO)
    }
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Integer square root of a U256 via Newton's method.
///
/// Converges in at most 128 iterations (bit-width halves each step).
/// Uses `try_fold` to short-circuit once the sequence stabilises.
fn sqrt_u256(x: U256) -> U256 {
    if x <= U256::from(3) {
        if x == U256::ZERO {
            U256::ZERO
        } else {
            U256::from(1)
        }
    } else {
        let bits = 256 - x.leading_zeros();
        let initial = U256::from(1) << bits.div_ceil(2);
        let two = U256::from(2);

        (0..128u32)
            .try_fold(initial, |guess, _| {
                let next = (guess + x / guess) / two;
                if next >= guess { Err(guess) } else { Ok(next) }
            })
            .unwrap_or_else(|converged| converged)
    }
}

// ---------------------------------------------------------------------------
// Display
// ---------------------------------------------------------------------------

impl fmt::Display for Wad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Wad({})", self.0)
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ray({})", self.0)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wad_one_plus_one() {
        let two = Wad::one().add(Wad::one()).unwrap();
        assert_eq!(two.raw(), WAD + WAD);
    }

    #[test]
    fn wad_mul_identity() {
        let a = Wad::from_whole(7);
        assert_eq!(a.mul(Wad::one()).unwrap(), a);
    }

    #[test]
    fn wad_mul_commutative() {
        let a = Wad::from_raw(U256::from(3_500_000_000_000_000_000u128)); // 3.5
        let b = Wad::from_raw(U256::from(2_000_000_000_000_000_000u128)); // 2.0
        assert_eq!(a.mul(b).unwrap(), b.mul(a).unwrap());
    }

    #[test]
    fn wad_mul_result() {
        let a = Wad::from_raw(U256::from(3_000_000_000_000_000_000u128)); // 3.0
        let b = Wad::from_raw(U256::from(2_000_000_000_000_000_000u128)); // 2.0
        assert_eq!(a.mul(b).unwrap(), Wad::from_whole(6));
    }

    #[test]
    fn wad_div_identity() {
        let a = Wad::from_whole(7);
        assert_eq!(a.div(Wad::one()).unwrap(), a);
    }

    #[test]
    fn wad_div_result() {
        let a = Wad::from_whole(6);
        let b = Wad::from_whole(3);
        assert_eq!(a.div(b).unwrap(), Wad::from_whole(2));
    }

    #[test]
    fn wad_div_by_zero() {
        assert_eq!(
            Wad::from_whole(1).div(Wad::zero()),
            Err(FixedPointError::DivisionByZero)
        );
    }

    #[test]
    fn wad_to_ray_and_back() {
        let w = Wad::from_whole(42);
        let r = w.to_ray().unwrap();
        assert_eq!(r.to_wad(), w);
    }

    #[test]
    fn wad_sqrt_perfect() {
        let result = Wad::from_whole(4).sqrt().unwrap();
        let two = Wad::from_whole(2);
        let diff = if result > two {
            result.sub(two).unwrap()
        } else {
            two.sub(result).unwrap()
        };
        assert!(diff.raw() <= U256::from(1));
    }

    #[test]
    fn ray_mul_identity() {
        let a = Ray::from_whole(5);
        assert_eq!(a.mul(Ray::one()).unwrap(), a);
    }

    #[test]
    fn zero_mul_is_zero() {
        assert_eq!(Wad::zero().mul(Wad::from_whole(999)).unwrap(), Wad::zero());
        assert_eq!(Ray::zero().mul(Ray::from_whole(999)).unwrap(), Ray::zero());
    }
}
