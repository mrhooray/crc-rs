//! Vector operations for little-endian AArch64 with PMULL, which is part of the `aes` feature.
#![expect(unsafe_code, reason = "the intrinsics are unsafe to call")]

use core::arch::aarch64::*;
use core::mem::transmute;

/// Whether [`Vector`] uses hardware instructions.
pub(crate) const ACCELERATED: bool = true;

/// A 128-bit vector.
#[derive(Clone, Copy)]
pub(crate) struct Vector(uint64x2_t);

impl Vector {
    /// Moves a value into a vector.
    #[inline(always)]
    pub(crate) fn new(value: u128) -> Self {
        // SAFETY: Both types have the same size, and all bit patterns are valid.
        Self(unsafe { transmute::<u128, uint64x2_t>(value) })
    }

    /// Moves the value out of the vector.
    #[inline(always)]
    pub(crate) fn get(self) -> u128 {
        // SAFETY: Both types have the same size, and all bit patterns are valid.
        unsafe { transmute::<uint64x2_t, u128>(self.0) }
    }

    /// Computes the bitwise XOR.
    #[inline(always)]
    pub(crate) fn xor(self, other: Self) -> Self {
        // SAFETY: This module is only compiled if NEON is available.
        Self(unsafe { veorq_u64(self.0, other.0) })
    }

    /// Multiplies the low halves and the high halves without carry, and adds both products to
    /// `next`.
    #[inline(always)]
    pub(crate) fn fold(self, multipliers: Self, next: Self) -> Self {
        let (a, b) = (self.halves(), multipliers.halves());
        // SAFETY: This module is only compiled if NEON and AES are available.
        let low = unsafe { vmull_p64(a[0], b[0]) };
        // SAFETY: This module is only compiled if NEON and AES are available.
        let high = unsafe { vmull_p64(a[1], b[1]) };
        Self::new(low).xor(Self::new(high)).xor(next)
    }

    /// Returns the low half and the high half.
    #[inline(always)]
    fn halves(self) -> [u64; 2] {
        // SAFETY: Both types have the same size, and all bit patterns are valid.
        unsafe { transmute::<uint64x2_t, [u64; 2]>(self.0) }
    }
}
