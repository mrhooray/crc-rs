//! Portable vector operations for all other targets.
//!
//! These are slower than a lookup table, so only the tests use them.

/// Whether [`Vector`] uses hardware instructions.
pub(crate) const ACCELERATED: bool = false;

/// A 128-bit vector.
#[derive(Clone, Copy)]
pub(crate) struct Vector(u128);

impl Vector {
    /// Moves a value into a vector.
    pub(crate) fn new(value: u128) -> Self {
        Self(value)
    }

    /// Moves the value out of the vector.
    pub(crate) fn get(self) -> u128 {
        self.0
    }

    /// Computes the bitwise XOR.
    pub(crate) fn xor(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }

    /// Multiplies the low halves and the high halves without carry, and adds both products to
    /// `next`.
    pub(crate) fn fold(self, multipliers: Self, next: Self) -> Self {
        let low = carryless_mul(self.0 as u64, multipliers.0 as u64);
        let high = carryless_mul((self.0 >> 64) as u64, (multipliers.0 >> 64) as u64);
        Self(low ^ high ^ next.0)
    }
}

/// Multiplies two polynomials over GF(2).
fn carryless_mul(a: u64, b: u64) -> u128 {
    (0..u64::BITS)
        .filter(|i| b >> i & 1 == 1)
        .fold(0, |product, i| product ^ u128::from(a) << i)
}
