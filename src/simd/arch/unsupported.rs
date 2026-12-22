//! Placeholder for targets without an accelerated implementation.

use crate::simd::{Folded, Folder};
use core::convert::Infallible;

/// Proof of CPU support. It has no values, because these targets are not supported.
#[derive(Clone, Copy)]
pub(crate) struct Backend(Infallible);

impl Backend {
    /// Always returns `None`.
    pub(crate) fn detect() -> Option<Self> {
        None
    }

    /// Moves a value into a vector.
    pub(crate) fn vector(self, _value: u128) -> Vector {
        match self.0 {}
    }

    /// Calls [`Folder::fold_blocks`] with the CPU features enabled.
    pub(crate) fn fold<'a, const REFLECT: bool>(
        self,
        folder: &Folder,
        crc: u64,
        bytes: &'a [u8],
    ) -> Option<Folded<'a>> {
        folder.fold_blocks::<REFLECT>(self, crc, bytes)
    }
}

/// A 128-bit vector. It has no values, because these targets are not supported.
#[derive(Clone, Copy)]
pub(crate) struct Vector(Infallible);

impl Vector {
    /// Moves the value out of the vector.
    pub(crate) fn get(self) -> u128 {
        match self.0 {}
    }

    /// Computes the bitwise XOR.
    pub(crate) fn xor(self, _other: Self) -> Self {
        match self.0 {}
    }

    /// Multiplies the low halves and the high halves without carry, and adds both products to
    /// `next`.
    pub(crate) fn fold(self, _multipliers: Self, _next: Self) -> Self {
        match self.0 {}
    }
}
