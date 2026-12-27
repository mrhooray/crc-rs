# Changelog

## Unreleased

- Added `Table<4>`, a slice-by-four implementation between `Table<1>` and
  `Table<16>` in lookup table size.
- Added `Debug` for `Digest`, showing the running value in hexadecimal.

## 3.4.0 (2025-11-26)

- Made `Digest::update` a `const fn`, allowing incremental updates during
  constant evaluation.
- Raised the minimum supported Rust version from 1.65 to 1.83.

## 3.3.0 (2025-05-07)

- Unified the table implementations using const generics. The supported
  table sizes are 0 (`NoTable`), 1 and 16.

## 3.2.1 (2024-04-08)

- Restored `Clone` for `Crc`. Use this release or later when upgrading
  from 3.0.x to the pluggable implementations.

## 3.2.0 (2024-04-07, yanked)

- Select an implementation with the second type parameter of `Crc` and
  `Digest`. Existing `Crc<u32>` declarations use `Table<1>`. Use
  `Crc<u32, NoTable>` to avoid a lookup table or `Crc<u32, Table<16>>`
  to process 16 bytes at a time.
- Added `Crc::table()` to access the lookup tables.
- Requires Rust 1.65.

## 3.1.0 (2024-03-01, yanked)

- Introduced a different implementation parameter for `Crc`. The 3.2
  series restored the width type as the first parameter.

## 3.0.1 (2023-01-28)

- Updated the documentation and dependency examples for 3.x.

## 3.0.0 (2022-04-23)

- Added support for non-power-of-two widths and CRCs up to 128 bits.
- **Upgrading from 2.x** — Add the algorithm's bit width to each custom
  `Algorithm` literal. For example, a 12-bit CRC stored in a `u16` uses
  `width: 12`. Catalogue constants already include the width.
- Added `Crc::digest_with_initial`. The algorithm's input reflection and
  width apply to the supplied initial value.
- Added `Clone` for `Digest`.

## 2.1.0 (2021-10-28)

- Added support for 8-bit CRCs.

## 2.0.0 (2021-05-27)

- Replaced the width-specific modules with `Crc` and `Algorithm`, and
  re-exported the algorithms from `crc-catalog`.
- **Upgrading from 1.x** — For example, replace
  `crc16::checksum_x25(bytes)` with `X25.checksum(bytes)` using the
  definition below. For incremental checksums, replace `write` and
  `sum16` with `update` and `finalize`.

  ```rust
  use crc::{Crc, CRC_16_IBM_SDLC};

  const X25: Crc<u16> = Crc::<u16>::new(&CRC_16_IBM_SDLC);
  let mut digest = X25.digest();
  digest.update(b"1234");
  digest.update(b"56789");
  assert_eq!(digest.finalize(), X25.checksum(b"123456789"));
  assert_eq!(X25.checksum(b"123456789"), 0x906e);
  ```

- The crate uses `no_std` by default and requires Rust 1.46.

## 1.x highlights

- 1.8.0 added CRC-16.
- 1.5.0 allowed disabling the default `std` feature and moved table generation to build time.
- 1.4.0 implemented `std::hash::Hasher`.
- 1.2.0 made the static CRC tables public.
- 1.1.0 added digest construction with an initial value.
