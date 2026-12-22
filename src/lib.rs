//! # crc
//! Rust implementation of CRC.
//!
//! ### Examples
//! Using a well-known algorithm:
//! ```rust
//! const X25: crc::Crc<u16> = crc::Crc::<u16>::new(&crc::CRC_16_IBM_SDLC);
//! assert_eq!(X25.checksum(b"123456789"), 0x906e);
//! ```
//!
//! Using a custom algorithm:
//! ```rust
//! const CUSTOM_ALG: crc::Algorithm<u16> = crc::Algorithm {
//!     width: 16,
//!     poly: 0x8005,
//!     init: 0xffff,
//!     refin: false,
//!     refout: false,
//!     xorout: 0x0000,
//!     check: 0xaee7,
//!     residue: 0x0000
//! };
//! let crc = crc::Crc::<u16>::new(&CUSTOM_ALG);
//! let mut digest = crc.digest();
//! digest.update(b"123456789");
//! assert_eq!(digest.finalize(), 0xaee7);
//! ```
#![no_std]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
// `forbid` cannot be overridden, and the intrinsics in `simd::arch` need unsafe code.
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(feature = "std")]
extern crate std;

use core::fmt::Debug;

pub use crc_catalog::algorithm::*;
pub use crc_catalog::{Algorithm, Width};

mod crc128;
mod crc16;
mod crc32;
mod crc64;
mod crc8;
#[cfg(feature = "simd")]
mod simd;
mod table;
mod util;

/// A trait for CRC implementations.
pub trait Implementation {
    /// Associated data necessary for the implementation (e.g. lookup tables).
    type Data<W>;
}

/// A table-based implementation of the CRC algorithm, with `L` lanes.
/// The number of entries in the lookup table is `L * 256`.
#[derive(Copy, Clone)]
pub struct Table<const L: usize> {}

/// An implementation of the CRC algorithm with no lookup table.
pub type NoTable = Table<0>;

/// An implementation of the CRC algorithm that uses carry-less multiplication instructions.
///
/// It supports the widths `u8` to `u64`, and needs a lookup table with 256 entries. The necessary
/// CPU features are `pclmulqdq` on x86 and x86-64, and `aes` on AArch64. The `std` feature detects
/// them at runtime. Without `std`, they must be enabled at compile-time. If they are not available,
/// this implementation has the same performance as [`Table<1>`](Table).
///
/// In contrast to [`Table`], `checksum` and `update` are not `const`.
#[cfg(feature = "simd")]
#[derive(Copy, Clone)]
pub struct Simd {}

type DefaultImpl = Table<1>;

impl<const L: usize> Implementation for Table<L> {
    type Data<W> = [[W; 256]; L];
}

mod private {
    pub trait Sealed {}
    impl Sealed for super::Table<0> {}
    impl Sealed for super::Table<1> {}
    impl Sealed for super::Table<4> {}
    impl Sealed for super::Table<16> {}
}

/// Crc instance with a specific width, algorithm, and implementation.
#[derive(Clone)]
pub struct Crc<W: Width, I: Implementation = DefaultImpl> {
    pub algorithm: &'static Algorithm<W>,
    data: I::Data<W>,
}

#[derive(Clone)]
pub struct Digest<'a, W: Width, I: Implementation = DefaultImpl> {
    crc: &'a Crc<W, I>,
    value: W,
}

impl<W: Width + Debug, I: Implementation> Debug for Digest<'_, W, I> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let width = "0x".len() + size_of::<W>() * 2;
        let value = &self.value;
        f.debug_struct("Digest")
            .field("value", &format_args!("{value:#0width$x?}"))
            .finish()
    }
}

#[cfg(test)]
mod test {
    use super::{Crc, CRC_32_ISCSI};

    #[test]
    fn test_clone() {
        const CRC: Crc<u32> = Crc::<u32>::new(&CRC_32_ISCSI);
        let crc = CRC.clone();
        let digest = crc.digest();
        let _digest = digest.clone();
    }
}
