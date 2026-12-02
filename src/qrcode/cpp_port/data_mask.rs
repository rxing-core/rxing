/*
* Copyright 2016 Nu-book Inc.
* Copyright 2016 ZXing authors
*/
// SPDX-License-Identifier: Apache-2.0

use crate::Exceptions;
use crate::common::BitMatrix;
use crate::common::Result;

/// Compile-time specialized QR data-mask predicate for mask index `MASK` (`0..=7`).
#[inline(always)]
pub const fn get_data_mask_bit_const<const MASK: u8>(x: u32, y: u32) -> bool {
    const {
        assert!(MASK < 8, "QR data mask index must be in 0..=7");
    }
    match MASK {
        0 => (y + x).is_multiple_of(2),
        1 => y.is_multiple_of(2),
        2 => x.is_multiple_of(3),
        3 => (y + x).is_multiple_of(3),
        4 => ((y / 2) + (x / 3)).is_multiple_of(2),
        5 => (y * x).is_multiple_of(6),
        6 => ((y * x) % 6) < 3,
        7 => (y + x + ((y * x) % 3)).is_multiple_of(2),
        _ => unreachable!(),
    }
}

/// Encapsulates data masks for the data bits in a QR  and micro QR code, per ISO 18004:2006 6.8.
///  Note that the diagram in section 6.8.1 is misleading since it indicates that i is column
/// position and j is row position. In fact, as the text says, i is row position and j is column
/// position.
pub fn GetDataMaskBit(maskIndex: u32, x: u32, y: u32, isMicro: Option<bool>) -> Result<bool> {
    let isMicro = isMicro.unwrap_or(false);
    let mut maskIndex = maskIndex;
    if isMicro {
        if !(0..4).contains(&maskIndex) {
            return Err(Exceptions::illegal_argument_with(
                "QRCode maskIndex out of range",
            ));
        }
        maskIndex = [1, 4, 6, 7][maskIndex as usize]; // map from MQR to QR indices
    }

    match maskIndex {
        0 => Ok(get_data_mask_bit_const::<0>(x, y)),
        1 => Ok(get_data_mask_bit_const::<1>(x, y)),
        2 => Ok(get_data_mask_bit_const::<2>(x, y)),
        3 => Ok(get_data_mask_bit_const::<3>(x, y)),
        4 => Ok(get_data_mask_bit_const::<4>(x, y)),
        5 => Ok(get_data_mask_bit_const::<5>(x, y)),
        6 => Ok(get_data_mask_bit_const::<6>(x, y)),
        7 => Ok(get_data_mask_bit_const::<7>(x, y)),
        _ => Err(Exceptions::illegal_argument_with(
            "QRCode maskIndex out of range",
        )),
    }
}

#[allow(dead_code)]
pub fn GetMaskedBit(
    bits: &BitMatrix,
    x: u32,
    y: u32,
    maskIndex: u32,
    isMicro: Option<bool>,
) -> Result<bool> {
    Ok(GetDataMaskBit(maskIndex, x, y, isMicro)? != bits.get(x, y))
}
