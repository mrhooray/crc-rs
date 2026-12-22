//! Vector operations for each target architecture.
//!
//! This is the only module that contains unsafe code. The target features are checked at
//! compile-time, so the functions in this module are safe to call.

#[cfg(all(
    any(target_arch = "x86", target_arch = "x86_64"),
    target_feature = "sse2",
    target_feature = "pclmulqdq"
))]
#[path = "arch/x86.rs"]
mod imp;

#[cfg(all(
    target_arch = "aarch64",
    target_endian = "little",
    target_feature = "neon",
    target_feature = "aes"
))]
#[path = "arch/aarch64.rs"]
mod imp;

#[cfg(not(any(
    all(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature = "sse2",
        target_feature = "pclmulqdq"
    ),
    all(
        target_arch = "aarch64",
        target_endian = "little",
        target_feature = "neon",
        target_feature = "aes"
    )
)))]
#[path = "arch/fallback.rs"]
mod imp;

pub(super) use imp::{Vector, ACCELERATED};
