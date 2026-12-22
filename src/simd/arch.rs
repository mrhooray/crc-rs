//! CPU support for each target architecture.
//!
//! This is the only module that contains unsafe code. A `Backend` value is the proof that the CPU
//! has the necessary features. Each `Vector` comes from a `Backend`, so its functions are safe.

#[cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), path = "arch/x86.rs")]
#[cfg_attr(
    all(target_arch = "aarch64", target_endian = "little"),
    path = "arch/aarch64.rs"
)]
#[cfg_attr(
    not(any(
        target_arch = "x86",
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_endian = "little")
    )),
    path = "arch/unsupported.rs"
)]
mod imp;

pub(super) use imp::{Backend, Vector};
