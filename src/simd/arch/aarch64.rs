//! Vector operations for little-endian AArch64 with PMULL, which is part of the `aes` feature.
#![expect(unsafe_code, reason = "the intrinsics are unsafe to call")]

use core::arch::aarch64::*;
use core::mem::transmute;

use crate::simd::{Folded, Folder};

/// Proof that the CPU supports NEON and AES.
#[derive(Clone, Copy)]
pub(crate) struct Backend(());

impl Backend {
    /// Returns a value if the CPU has the necessary features.
    ///
    /// Without the `std` feature, this only considers the target features of the compilation.
    #[inline]
    pub(crate) fn detect() -> Option<Self> {
        #[cfg(feature = "std")]
        let supported = std::arch::is_aarch64_feature_detected!("neon")
            && std::arch::is_aarch64_feature_detected!("aes");
        #[cfg(not(feature = "std"))]
        let supported = cfg!(all(target_feature = "neon", target_feature = "aes"));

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
/// The CPU must support NEON and AES.
#[target_feature(enable = "neon,aes")]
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
pub(crate) struct Vector(uint64x2_t);

impl Vector {
    /// Moves a value into a vector.
    #[inline(always)]
    fn new(value: u128) -> Self {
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
        // SAFETY: A `Vector` proves that the CPU has this feature.
        Self(unsafe { veorq_u64(self.0, other.0) })
    }

    /// Multiplies the low halves and the high halves without carry, and adds both products to
    /// `next`.
    #[inline(always)]
    pub(crate) fn fold(self, multipliers: Self, next: Self) -> Self {
        let (a, b) = (self.halves(), multipliers.halves());
        // SAFETY: A `Vector` proves that the CPU has this feature.
        let low = unsafe { vmull_p64(a[0], b[0]) };
        // SAFETY: A `Vector` proves that the CPU has this feature.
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
