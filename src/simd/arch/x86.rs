//! Vector operations for x86 and x86-64 with PCLMULQDQ.
#![expect(unsafe_code, reason = "the intrinsics are unsafe to call")]

#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;
use core::mem::transmute;

use crate::simd::{Folded, Folder};

/// Proof that the CPU supports SSE2 and PCLMULQDQ.
#[derive(Clone, Copy)]
pub(crate) struct Backend(());

impl Backend {
    /// Returns a value if the CPU has the necessary features.
    ///
    /// Without the `std` feature, this only considers the target features of the compilation.
    #[inline]
    pub(crate) fn detect() -> Option<Self> {
        #[cfg(feature = "std")]
        let supported = std::arch::is_x86_feature_detected!("sse2")
            && std::arch::is_x86_feature_detected!("pclmulqdq");
        #[cfg(not(feature = "std"))]
        let supported = cfg!(all(target_feature = "sse2", target_feature = "pclmulqdq"));

        supported.then_some(Self(()))
    }

    /// Moves a value into a vector.
    #[inline(always)]
    pub(crate) fn vector(self, value: u128) -> Vector {
        Vector::new(value)
    }

    /// Calls [`Folder::fold_blocks`] with the CPU features enabled.
    pub(crate) fn fold<'a, const REFLECT: bool>(
        self,
        folder: &Folder,
        crc: u64,
        bytes: &'a [u8],
    ) -> Option<Folded<'a>> {
        // SAFETY: `self` proves that the CPU has the necessary features.
        unsafe { fold::<REFLECT>(self, folder, crc, bytes) }
    }
}

/// Calls [`Folder::fold_blocks`], which is inlined here to use the CPU features.
///
/// # Safety
///
/// The CPU must support SSE2 and PCLMULQDQ.
#[target_feature(enable = "sse2,pclmulqdq")]
unsafe fn fold<'a, const REFLECT: bool>(
    backend: Backend,
    folder: &Folder,
    crc: u64,
    bytes: &'a [u8],
) -> Option<Folded<'a>> {
    folder.fold_blocks::<REFLECT>(backend, crc, bytes)
}

/// A 128-bit vector. It only exists if the CPU has the features of [`Backend`].
#[derive(Clone, Copy)]
pub(crate) struct Vector(__m128i);

impl Vector {
    /// Moves a value into a vector.
    #[inline(always)]
    fn new(value: u128) -> Self {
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
        // SAFETY: A `Vector` proves that the CPU has this feature.
        Self(unsafe { _mm_xor_si128(self.0, other.0) })
    }

    /// Multiplies the low halves and the high halves without carry, and adds both products to
    /// `next`.
    #[inline(always)]
    pub(crate) fn fold(self, multipliers: Self, next: Self) -> Self {
        // SAFETY: A `Vector` proves that the CPU has this feature.
        let low = unsafe { _mm_clmulepi64_si128::<0x00>(self.0, multipliers.0) };
        // SAFETY: A `Vector` proves that the CPU has this feature.
        let high = unsafe { _mm_clmulepi64_si128::<0x11>(self.0, multipliers.0) };
        Self(low).xor(Self(high)).xor(next)
    }
}
