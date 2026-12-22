//! SIMD-accelerated CRC implementation.
//!
//! The algorithm uses carry-less multiplication to fold blocks of 64 bytes into 16 bytes that have
//! the same remainder. The lookup table then processes these 16 bytes and the rest of the input.
//! Refer to Intel's paper "Fast CRC Computation for Generic Polynomials Using PCLMULQDQ
//! Instruction" for the theory.

mod arch;

use crate::table::{crc16_table, crc32_table, crc64_table, crc8_table};
use crate::{crc16, crc32, crc64, crc8};
use crate::{Algorithm, Crc, Digest, Implementation, Simd};
use arch::{Backend, Vector};

/// Number of bytes in a [`Vector`].
const LANE: usize = 16;

/// Number of bytes that one iteration of the main loop folds.
const BLOCK: usize = 4 * LANE;

impl Implementation for Simd {
    type Data<W> = SimdData<W>;
}

/// One lane that replaces the folded blocks, and the bytes that were not folded.
type Folded<'a> = ([u8; LANE], &'a [u8]);

/// Precomputed data for [`Simd`].
#[derive(Clone)]
pub struct SimdData<W> {
    /// Lookup table for short inputs and for the last bytes of long inputs.
    table: [[W; 256]; 1],
    /// Constants for long inputs.
    folder: Folder,
}

/// Folds long inputs for one polynomial with a width of at most 64 bits.
#[derive(Clone)]
struct Folder {
    /// Bit order of the algorithm (`refin`).
    reflect: bool,
    /// Multipliers that move a lane forward by one [`BLOCK`].
    by_block: u128,
    /// Multipliers that move a lane forward by one [`LANE`].
    by_lane: u128,
}

impl Folder {
    /// Computes the constants for a polynomial, given in the catalog notation.
    const fn new(width: u8, poly: u64, reflect: bool) -> Self {
        Self {
            reflect,
            by_block: multipliers(8 * BLOCK as u32, width, poly, reflect),
            by_lane: multipliers(8 * LANE as u32, width, poly, reflect),
        }
    }

    /// Folds all complete blocks of `bytes` into one lane and returns it with the unused bytes.
    ///
    /// `crc` is the current register value. It is aligned to the least significant bit if the
    /// algorithm is reflected, and to the most significant bit if it is not. A register value of
    /// zero that processes the returned lane gives the same result as `crc` that processes the
    /// folded blocks.
    ///
    /// Returns `None` if `bytes` is shorter than one block, or if the CPU is not supported.
    fn fold<'a>(&self, crc: u64, bytes: &'a [u8]) -> Option<Folded<'a>> {
        if bytes.len() < BLOCK {
            return None;
        }

        let backend = Backend::detect()?;
        if self.reflect {
            backend.fold::<true>(self, crc, bytes)
        } else {
            backend.fold::<false>(self, crc, bytes)
        }
    }

    /// Implements [`Folder::fold`]. `REFLECT` must be equal to `self.reflect`.
    ///
    /// The bit order is a constant because a branch in the main loop reduces the throughput.
    #[inline(always)]
    fn fold_blocks<'a, const REFLECT: bool>(
        &self,
        backend: Backend,
        crc: u64,
        bytes: &'a [u8],
    ) -> Option<Folded<'a>> {
        let mut blocks = bytes.chunks_exact(BLOCK);
        let mut lanes = load_block::<REFLECT>(backend, blocks.next()?);

        let crc = if REFLECT {
            u128::from(crc)
        } else {
            u128::from(crc) << 64
        };
        lanes[0] = lanes[0].xor(backend.vector(crc));

        let by_block = backend.vector(self.by_block);
        for block in &mut blocks {
            let next = load_block::<REFLECT>(backend, block);
            for (lane, next) in lanes.iter_mut().zip(next) {
                *lane = lane.fold(by_block, next);
            }
        }

        let by_lane = backend.vector(self.by_lane);
        let [first, second, third, fourth] = lanes;
        let lane = first
            .fold(by_lane, second)
            .fold(by_lane, third)
            .fold(by_lane, fourth)
            .get();

        let lane = if REFLECT {
            lane.to_le_bytes()
        } else {
            lane.to_be_bytes()
        };
        Some((lane, blocks.remainder()))
    }
}

/// Loads the four lanes of a block. `block` must have a length of [`BLOCK`].
#[inline(always)]
fn load_block<const REFLECT: bool>(backend: Backend, block: &[u8]) -> [Vector; 4] {
    core::array::from_fn(|i| {
        let mut lane = [0; LANE];
        lane.copy_from_slice(&block[i * LANE..][..LANE]);

        backend.vector(if REFLECT {
            u128::from_le_bytes(lane)
        } else {
            u128::from_be_bytes(lane)
        })
    })
}

/// Returns the two multipliers that move a lane forward by `distance` bits.
///
/// The low half applies to the low half of the lane, the high half to the high half.
const fn multipliers(distance: u32, width: u8, poly: u64, reflect: bool) -> u128 {
    let (low, high) = if reflect {
        // The low half holds the higher powers of x. The product of two reflected values has an
        // additional factor of x, which the exponents compensate for.
        (
            x_pow_mod(distance + 63, width, poly).reverse_bits(),
            x_pow_mod(distance - 1, width, poly).reverse_bits(),
        )
    } else {
        (
            x_pow_mod(distance, width, poly),
            x_pow_mod(distance + 64, width, poly),
        )
    };
    (high as u128) << 64 | low as u128
}

/// Computes `x^exponent` modulo the polynomial.
const fn x_pow_mod(exponent: u32, width: u8, poly: u64) -> u64 {
    let unused_bits = 64 - width;
    let poly = poly << unused_bits;

    // The register is aligned to the most significant bit, so the carry is always bit 63.
    let mut value = 1 << unused_bits;
    let mut i = 0;
    while i < exponent {
        value = (value << 1) ^ ((value >> 63) * poly);
        i += 1;
    }
    value >> unused_bits
}

/// Implements [`Crc`] and [`Digest`] with [`Simd`] for one register type.
macro_rules! impl_simd {
    ($ty:ty, $module:ident, $table:ident) => {
        impl Crc<$ty, Simd> {
            pub const fn new(algorithm: &'static Algorithm<$ty>) -> Self {
                let Algorithm {
                    width, poly, refin, ..
                } = *algorithm;
                Self {
                    algorithm,
                    data: SimdData {
                        table: $table(width, poly, refin),
                        folder: Folder::new(width, poly as u64, refin),
                    },
                }
            }

            pub fn checksum(&self, bytes: &[u8]) -> $ty {
                let mut digest = self.digest();
                digest.update(bytes);
                digest.finalize()
            }

            fn update(&self, crc: $ty, bytes: &[u8]) -> $ty {
                let unused_bits = if self.algorithm.refin {
                    0
                } else {
                    u64::BITS - <$ty>::BITS
                };
                let register = u64::from(crc) << unused_bits;
                match self.data.folder.fold(register, bytes) {
                    Some((lane, rest)) => self.update_table(self.update_table(0, &lane), rest),
                    None => self.update_table(crc, bytes),
                }
            }

            /// Processes `bytes` without SIMD.
            fn update_table(&self, crc: $ty, bytes: &[u8]) -> $ty {
                $module::update_table(crc, self.algorithm, &self.data.table, bytes)
            }

            pub const fn digest(&self) -> Digest<'_, $ty, Simd> {
                self.digest_with_initial(self.algorithm.init)
            }

            /// Construct a `Digest` with a given initial value.
            ///
            /// This overrides the initial value specified by the algorithm.
            /// The effects of the algorithm's properties `refin` and `width`
            /// are applied to the custom initial value.
            pub const fn digest_with_initial(&self, initial: $ty) -> Digest<'_, $ty, Simd> {
                let value = $module::init(self.algorithm, initial);
                Digest { crc: self, value }
            }
        }

        impl Digest<'_, $ty, Simd> {
            pub fn update(&mut self, bytes: &[u8]) {
                self.value = self.crc.update(self.value, bytes);
            }

            pub const fn finalize(self) -> $ty {
                $module::finalize(self.crc.algorithm, self.value)
            }
        }
    };
}

impl_simd!(u8, crc8, crc8_table);
impl_simd!(u16, crc16, crc16_table);
impl_simd!(u32, crc32, crc32_table);
impl_simd!(u64, crc64, crc64_table);

#[cfg(test)]
mod test {
    use super::*;
    use crc_catalog::*;

    /// Compares [`Folder`] to the lookup table for all lengths up to several blocks.
    macro_rules! check_fold {
        ($ty:ty, $module:ident, $($alg:ident),+) => {$(
            let crc = Crc::<$ty, Simd>::new(&$alg);
            let unused_bits = if $alg.refin { 0 } else { 64 - <$ty>::BITS };
            let initial = $module::init(&$alg, 1);
            let bytes: [u8; 300] = core::array::from_fn(|i| (i * i / 7) as u8);

            for start in [0, 1] {
                for end in start..=bytes.len() {
                    let bytes = &bytes[start..end];
                    let expected = crc.update_table(initial, bytes);
                    assert_eq!(expected, crc.update(initial, bytes));

                    let folded = crc.data.folder.fold(u64::from(initial) << unused_bits, bytes);
                    let supported = Backend::detect().is_some();
                    assert_eq!(folded.is_some(), supported && bytes.len() >= BLOCK);
                    if let Some((lane, rest)) = folded {
                        assert!(rest.len() < BLOCK);
                        let actual = crc.update_table(crc.update_table(0, &lane), rest);
                        assert_eq!(expected, actual, "{}, {start}..{end}", stringify!($alg));
                    }
                }
            }
        )+};
    }

    #[test]
    fn fold_matches_table() {
        check_fold!(u8, crc8, CRC_3_GSM, CRC_5_USB, CRC_8_SMBUS, CRC_8_BLUETOOTH);
        check_fold!(u16, crc16, CRC_12_DECT, CRC_16_XMODEM, CRC_16_IBM_SDLC);
        check_fold!(
            u32,
            crc32,
            CRC_24_BLE,
            CRC_31_PHILIPS,
            CRC_32_BZIP2,
            CRC_32_ISCSI
        );
        check_fold!(u64, crc64, CRC_40_GSM, CRC_64_ECMA_182, CRC_64_XZ);
    }
}
