// SPDX-License-Identifier: Apache-2.0

//! Tests for the mask-specialised codeword readers in `bitmatrix_parser`.
//!
//! Each reader unmasks with a compile-time-selected mask. Two properties pin that down without
//! needing a hand-built symbol per mask:
//!
//! - **Absolute:** reading the mask pattern `P_k` itself with mask `k` yields all-zero codewords,
//!   since every data module is `P_k(x, y) ^ P_k(x, y)`. A reader that applied the wrong mask, or
//!   read modules at the wrong positions, would produce non-zero bytes.
//! - **Relative:** for any matrix `M`, reading `M` with mask `k` equals reading
//!   `M ^ P_k ^ P_j` with mask `j`, because the two masks cancel on every module.

use crate::{
    Exceptions,
    common::BitMatrix,
    qrcode::{
        common::{ErrorCorrectionLevel, FormatInformation, Version, VersionRef},
        cpp_port::{
            Type,
            bitmatrix_parser::{
                ReadMQRCodewords, ReadQRCodewords, ReadQRCodewordsModel1, ReadRMQRCodewords,
            },
            data_mask::GetDataMaskBit,
        },
    },
};

type Reader = fn(&BitMatrix, VersionRef, &FormatInformation) -> crate::common::Result<Vec<u8>>;

struct Symbol {
    reader: Reader,
    version: VersionRef,
    width: u32,
    height: u32,
    is_micro: bool,
    num_masks: u8,
    ec_level: ErrorCorrectionLevel,
}

fn symbol(qr_type: Type, number: u32, reader: Reader) -> Symbol {
    let version = match qr_type {
        Type::Model1 => Version::Model1(number),
        Type::Model2 => Version::Model2(number),
        Type::Micro => Version::Micro(number),
        Type::RectMicro => Version::rMQR(number),
    }
    .expect("valid version");
    let size = Version::SymbolSize(number, qr_type);
    let is_micro = qr_type == Type::Micro;
    Symbol {
        reader,
        version,
        width: size.x as u32,
        height: size.y as u32,
        is_micro,
        num_masks: if is_micro { 4 } else { 8 },
        ec_level: ErrorCorrectionLevel::M,
    }
}

fn symbols() -> Vec<Symbol> {
    let mut micro_l = symbol(Type::Micro, 3, ReadMQRCodewords);
    micro_l.ec_level = ErrorCorrectionLevel::L; // exercises the other D4M block index
    vec![
        symbol(Type::Model2, 1, ReadQRCodewords),
        symbol(Type::Model2, 7, ReadQRCodewords), // has version information blocks
        symbol(Type::Model1, 1, ReadQRCodewordsModel1),
        symbol(Type::Model1, 4, ReadQRCodewordsModel1),
        symbol(Type::Micro, 1, ReadMQRCodewords), // M1 has a 2x2 D4M block
        symbol(Type::Micro, 3, ReadMQRCodewords),
        micro_l,
        symbol(Type::Micro, 4, ReadMQRCodewords),
        symbol(Type::RectMicro, 1, ReadRMQRCodewords),
        symbol(Type::RectMicro, 12, ReadRMQRCodewords),
    ]
}

fn format(sym: &Symbol, data_mask: u8, mirrored: bool) -> FormatInformation {
    FormatInformation {
        data_mask,
        isMirrored: mirrored,
        error_correction_level: sym.ec_level,
        ..Default::default()
    }
}

/// The full-symbol mask pattern for `mask`, transposed when `mirrored` (a mirrored reader reads
/// module `(x, y)` from matrix position `(y, x)`).
fn mask_pattern(sym: &Symbol, mask: u8, mirrored: bool) -> BitMatrix {
    let mut m = BitMatrix::new(sym.width, sym.height).unwrap();
    for y in 0..sym.height {
        for x in 0..sym.width {
            if GetDataMaskBit(mask as u32, x, y, Some(sym.is_micro)).unwrap() {
                if mirrored {
                    m.set(y, x);
                } else {
                    m.set(x, y);
                }
            }
        }
    }
    m
}

/// A deterministic pseudo-random matrix.
fn noise(sym: &Symbol, seed: u32) -> BitMatrix {
    let mut m = BitMatrix::new(sym.width, sym.height).unwrap();
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    for y in 0..sym.height {
        for x in 0..sym.width {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            if state & 1 == 1 {
                m.set(x, y);
            }
        }
    }
    m
}

fn xor(a: &BitMatrix, b: &BitMatrix) -> BitMatrix {
    let mut out = a.clone();
    for y in 0..a.getHeight() {
        for x in 0..a.getWidth() {
            if b.get(x, y) {
                out.flip_coords(x, y);
            }
        }
    }
    out
}

/// rMQR symbols are not square, so they have no mirrored (transposed) reading.
fn mirror_options(sym: &Symbol) -> &'static [bool] {
    if sym.width == sym.height {
        &[false, true]
    } else {
        &[false]
    }
}

#[test]
fn reading_the_mask_pattern_with_its_own_mask_gives_zero_codewords() {
    for sym in symbols() {
        for &mirrored in mirror_options(&sym) {
            for mask in 0..sym.num_masks {
                let matrix = mask_pattern(&sym, mask, mirrored);
                let codewords = (sym.reader)(&matrix, sym.version, &format(&sym, mask, mirrored))
                    .expect("codewords");
                assert_eq!(
                    codewords.len(),
                    sym.version.getTotalCodewords() as usize,
                    "{:?} v{} mask {mask}",
                    sym.version.qr_type,
                    sym.version.getVersionNumber()
                );
                assert!(
                    codewords.iter().all(|&b| b == 0),
                    "{:?} v{} mask {mask} mirrored {mirrored}: {codewords:02x?}",
                    sym.version.qr_type,
                    sym.version.getVersionNumber()
                );
            }
        }
    }
}

#[test]
fn reading_a_blank_symbol_exposes_each_mask() {
    for sym in symbols() {
        let blank = BitMatrix::new(sym.width, sym.height).unwrap();
        let mut seen = Vec::new();
        for mask in 0..sym.num_masks {
            let codewords = (sym.reader)(&blank, sym.version, &format(&sym, mask, false)).unwrap();
            assert!(
                codewords.iter().any(|&b| b != 0),
                "{:?} mask {mask} was not applied",
                sym.version.qr_type
            );
            assert!(
                !seen.contains(&codewords),
                "{:?} mask {mask} duplicates another mask",
                sym.version.qr_type
            );
            seen.push(codewords);
        }
    }
}

#[test]
fn swapping_masks_on_a_rebased_matrix_reads_the_same_codewords() {
    for sym in symbols() {
        for &mirrored in mirror_options(&sym) {
            for seed in 1..=3 {
                let matrix = noise(&sym, seed);
                for k in 0..sym.num_masks {
                    let expected =
                        (sym.reader)(&matrix, sym.version, &format(&sym, k, mirrored)).unwrap();
                    let p_k = mask_pattern(&sym, k, mirrored);
                    for j in 0..sym.num_masks {
                        let rebased = xor(&xor(&matrix, &p_k), &mask_pattern(&sym, j, mirrored));
                        let actual =
                            (sym.reader)(&rebased, sym.version, &format(&sym, j, mirrored))
                                .unwrap();
                        assert_eq!(
                            actual,
                            expected,
                            "{:?} v{} seed {seed} k {k} j {j} mirrored {mirrored}",
                            sym.version.qr_type,
                            sym.version.getVersionNumber()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn out_of_range_mask_is_rejected_by_every_reader() {
    for sym in symbols() {
        let blank = BitMatrix::new(sym.width, sym.height).unwrap();
        for mask in [sym.num_masks, 8, 9, u8::MAX] {
            let err = (sym.reader)(&blank, sym.version, &format(&sym, mask, false))
                .expect_err("mask out of range");
            assert!(
                matches!(err, Exceptions::IllegalArgumentException(_)),
                "{:?} mask {mask}: {err:?}",
                sym.version.qr_type
            );
        }
    }
}
