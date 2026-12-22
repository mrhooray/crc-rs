//! Vector operations for x86 and x86-64 with PCLMULQDQ.
#![expect(unsafe_code, reason = "the intrinsics are unsafe to call")]

#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;
use core::mem::transmute;

/// Whether [`Vector`] uses hardware instructions.
pub(crate) const ACCELERATED: bool = true;

/// A 128-bit vector.
#[derive(Clone, Copy)]
pub(crate) struct Vector(__m128i);

impl Vector {
    /// Moves a value into a vector.
    #[inline(always)]
    pub(crate) fn new(value: u128) -> Self {
        // SAFETY: Both types have the same size, and all bit patterns are valid.
        Self(unsafe { transmute::<u128, __m128i>(value) })
    }

    /// Moves the value out of the vector.
    #[inline(always)]
    pub(crate) fn get(self) -> u128 {
        // SAFETY: Both types have the same size, and all bit patterns are valid.
        unsafe { transmute::<__m128i, u128>(self.0) }
    }

    /// Computes the bitwise XOR.
    #[inline(always)]
    pub(crate) fn xor(self, other: Self) -> Self {
        // SAFETY: This module is only compiled if SSE2 is available.
        Self(unsafe { _mm_xor_si128(self.0, other.0) })
    }

    /// Multiplies the low halves and the high halves without carry, and adds both products to
    /// `next`.
    #[inline(always)]
    pub(crate) fn fold(self, multipliers: Self, next: Self) -> Self {
        // SAFETY: This module is only compiled if PCLMULQDQ is available.
        let low = unsafe { _mm_clmulepi64_si128::<0x00>(self.0, multipliers.0) };
        // SAFETY: This module is only compiled if PCLMULQDQ is available.
        let high = unsafe { _mm_clmulepi64_si128::<0x11>(self.0, multipliers.0) };
        Self(low).xor(Self(high)).xor(next)
    }
}
