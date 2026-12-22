use crc::*;

const INIT: &[u8] = b"123456789";

/// Lets the tests name `Simd` without the feature.
#[cfg(not(feature = "simd"))]
type Simd = Table<1>;

/// Checks every implementation against the check value of each algorithm.
///
/// `INIT` is too short for the block loops of `Table<16>` and `Simd`, so longer inputs are compared
/// to `NoTable`, which has no such loop.
macro_rules! check_algorithms {
    ($ty:ty, $algs:expr $(, $extra:ty)*) => {
        let long: Vec<u8> = (0..=255).collect();
        for alg in $algs {
            let expected_long = Crc::<$ty, NoTable>::new(alg).checksum(&long);
            check_algorithms!(@impl $ty, alg, long, expected_long,
                NoTable, Table<1>, Table<4>, Table<16> $(, $extra)*);
        }
    };
    (@impl $ty:ty, $alg:ident, $long:ident, $expected_long:ident, $($impl:ty),+) => {$(
        let crc = Crc::<$ty, $impl>::new($alg);
        for (data, expected) in [(INIT, $alg.check), (&$long[..], $expected_long)] {
            assert_eq!(expected, crc.checksum(data), "{}, {:?}", stringify!($impl), $alg);
            let (part1, part2) = data.split_at(4);
            let mut digest = crc.digest();
            digest.update(part1);
            digest.update(part2);
            assert_eq!(expected, digest.finalize(), "{}, {:?}", stringify!($impl), $alg);
        }
    )+};
}

/// Covers parameters that the catalog algorithms of the same type do not, such as a non-zero `init`
/// with a partial width. The check values come from an independent bit-by-bit implementation.
#[test]
fn custom_algorithms() {
    const CRC_12_REFLECTED: Algorithm<u16> = Algorithm {
        init: 1,
        refin: true,
        refout: true,
        check: 0x716,
        ..CRC_12_DECT
    };
    const CRC_40_REFLECTED: Algorithm<u64> = Algorithm {
        init: 1,
        refin: true,
        refout: true,
        xorout: 0xffffffffff,
        check: 0x98d03866b0,
        ..CRC_40_GSM
    };
    const CRC_40: Algorithm<u64> = Algorithm {
        init: 1,
        xorout: 0xffffffffff,
        check: 0x9d5a4f54d6,
        ..CRC_40_GSM
    };
    const CRC_82: Algorithm<u128> = Algorithm {
        init: 1,
        refin: false,
        refout: false,
        xorout: 0x3ffffffffffffffffffff,
        check: 0x3296e40bf0776819cbe2d,
        ..CRC_82_DARC
    };
    const CRC_82_REFIN: Algorithm<u128> = Algorithm {
        refin: true,
        check: 0x2df501ff8efd6e40faa1b,
        ..CRC_82
    };
    const CRC_128: Algorithm<u128> = Algorithm {
        width: 128,
        poly: 0x0123456789abcdeffedcba9876543217,
        init: 1,
        refin: false,
        refout: false,
        xorout: u128::MAX,
        check: 0x4983b45de58e99ec9bf821a9a12892f1,
        residue: 0,
    };
    const CRC_128_REFLECTED: Algorithm<u128> = Algorithm {
        refin: true,
        refout: true,
        check: 0x9b68750d45d6500cfcc0a68e8b151639,
        ..CRC_128
    };

    check_algorithms!(u16, &[CRC_12_REFLECTED], Simd);
    check_algorithms!(u64, &[CRC_40_REFLECTED, CRC_40], Simd);
    check_algorithms!(u128, &[CRC_82, CRC_82_REFIN, CRC_128, CRC_128_REFLECTED]);
}

#[test]
fn crc_8() {
    let algs = &[
        CRC_3_GSM,
        CRC_3_ROHC,
        CRC_4_G_704,
        CRC_4_INTERLAKEN,
        CRC_5_EPC_C1G2,
        CRC_5_G_704,
        CRC_5_USB,
        CRC_6_CDMA2000_A,
        CRC_6_CDMA2000_B,
        CRC_6_DARC,
        CRC_6_G_704,
        CRC_6_GSM,
        CRC_7_MMC,
        CRC_7_ROHC,
        CRC_7_UMTS,
        CRC_8_AUTOSAR,
        CRC_8_BLUETOOTH,
        CRC_8_CDMA2000,
        CRC_8_DARC,
        CRC_8_DVB_S2,
        CRC_8_GSM_A,
        CRC_8_GSM_B,
        CRC_8_HITAG,
        CRC_8_I_432_1,
        CRC_8_I_CODE,
        CRC_8_LTE,
        CRC_8_MAXIM_DOW,
        CRC_8_MIFARE_MAD,
        CRC_8_NRSC_5,
        CRC_8_OPENSAFETY,
        CRC_8_ROHC,
        CRC_8_SAE_J1850,
        CRC_8_SMBUS,
        CRC_8_TECH_3250,
        CRC_8_WCDMA,
    ];
    check_algorithms!(u8, algs, Simd);
}

#[test]
fn crc_16() {
    let algs = &[
        CRC_10_ATM,
        CRC_10_CDMA2000,
        CRC_10_GSM,
        CRC_11_FLEXRAY,
        CRC_11_UMTS,
        CRC_12_CDMA2000,
        CRC_12_DECT,
        CRC_12_GSM,
        CRC_12_UMTS,
        CRC_13_BBC,
        CRC_14_DARC,
        CRC_14_GSM,
        CRC_15_CAN,
        CRC_15_MPT1327,
        CRC_16_ARC,
        CRC_16_CDMA2000,
        CRC_16_CMS,
        CRC_16_DDS_110,
        CRC_16_DECT_R,
        CRC_16_DECT_X,
        CRC_16_DNP,
        CRC_16_EN_13757,
        CRC_16_GENIBUS,
        CRC_16_GSM,
        CRC_16_IBM_3740,
        CRC_16_IBM_SDLC,
        CRC_16_ISO_IEC_14443_3_A,
        CRC_16_KERMIT,
        CRC_16_LJ1200,
        CRC_16_M17,
        CRC_16_MAXIM_DOW,
        CRC_16_MCRF4XX,
        CRC_16_MODBUS,
        CRC_16_NRSC_5,
        CRC_16_OPENSAFETY_A,
        CRC_16_OPENSAFETY_B,
        CRC_16_PROFIBUS,
        CRC_16_RIELLO,
        CRC_16_SPI_FUJITSU,
        CRC_16_T10_DIF,
        CRC_16_TELEDISK,
        CRC_16_TMS37157,
        CRC_16_UMTS,
        CRC_16_USB,
        CRC_16_XMODEM,
    ];
    check_algorithms!(u16, algs, Simd);
}

#[test]
fn crc_32() {
    let algs = &[
        CRC_17_CAN_FD,
        CRC_21_CAN_FD,
        CRC_24_BLE,
        CRC_24_FLEXRAY_A,
        CRC_24_FLEXRAY_B,
        CRC_24_INTERLAKEN,
        CRC_24_LTE_A,
        CRC_24_LTE_B,
        CRC_24_OPENPGP,
        CRC_24_OS_9,
        CRC_30_CDMA,
        CRC_31_PHILIPS,
        CRC_32_AIXM,
        CRC_32_AUTOSAR,
        CRC_32_BASE91_D,
        CRC_32_BZIP2,
        CRC_32_CD_ROM_EDC,
        CRC_32_CKSUM,
        CRC_32_ISCSI,
        CRC_32_ISO_HDLC,
        CRC_32_JAMCRC,
        CRC_32_MEF,
        CRC_32_MPEG_2,
        CRC_32_XFER,
    ];
    check_algorithms!(u32, algs, Simd);
}

#[test]
fn crc_64() {
    let algs = &[
        CRC_40_GSM,
        CRC_64_ECMA_182,
        CRC_64_GO_ISO,
        CRC_64_MS,
        CRC_64_REDIS,
        CRC_64_WE,
        CRC_64_XZ,
    ];
    check_algorithms!(u64, algs, Simd);
}

#[test]
fn crc_128() {
    let algs = &[CRC_82_DARC];
    check_algorithms!(u128, algs);
}
