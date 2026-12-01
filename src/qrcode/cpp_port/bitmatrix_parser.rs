/*
* Copyright 2016 Nu-book Inc.
* Copyright 2016 ZXing authors
* Copyright 2023 gitlost
*/
// SPDX-License-Identifier: Apache-2.0

use crate::{
    Exceptions,
    common::{BitMatrix, Result},
    qrcode::common::{ErrorCorrectionLevel, FormatInformation, Version, VersionRef},
};

use super::{Type, data_mask::get_data_mask_bit_const};
use crate::common::cpp_essentials::AppendBit;

#[inline(always)]
fn get_bit_direct(bitMatrix: &BitMatrix, x: u32, y: u32, mirrored: bool) -> bool {
    if mirrored {
        bitMatrix.get(y, x)
    } else {
        bitMatrix.get(x, y)
    }
}

pub fn getBit(bitMatrix: &BitMatrix, x: u32, y: u32, mirrored: Option<bool>) -> bool {
    get_bit_direct(bitMatrix, x, y, mirrored.unwrap_or(false))
}

/// Calls the `MASK`-specialised `$func::<MASK>(args...)` for a runtime QR data-mask index.
///
/// Evaluates to `Ok` of the call's result, or to an `IllegalArgument` error (without calling
/// anything) when the index is outside `0..=7`. This is the only mask-range check, so callers
/// just apply `?`.
macro_rules! dispatch_qr_mask {
    ($mask:expr, $func:ident $(, $arg:expr)*) => {
        match $mask {
            0 => Ok($func::<0>($($arg),*)),
            1 => Ok($func::<1>($($arg),*)),
            2 => Ok($func::<2>($($arg),*)),
            3 => Ok($func::<3>($($arg),*)),
            4 => Ok($func::<4>($($arg),*)),
            5 => Ok($func::<5>($($arg),*)),
            6 => Ok($func::<6>($($arg),*)),
            7 => Ok($func::<7>($($arg),*)),
            _ => Err(mask_out_of_range()),
        }
    };
}

#[cold]
fn mask_out_of_range() -> Exceptions {
    Exceptions::illegal_argument_with("QRCode maskIndex out of range")
}

pub fn ReadVersion(bitMatrix: &BitMatrix, qr_type: Type) -> Result<VersionRef> {
    if !Version::HasValidSize(bitMatrix) {
        return Err(Exceptions::FORMAT);
    }

    let number = Version::Number(bitMatrix);

    match qr_type {
        Type::Model1 => Version::Model1(number),
        Type::Micro => Version::Micro(number),
        Type::Model2 => Version::Model2(number),
        Type::RectMicro => Version::rMQR(number),
    }
}

pub fn ReadFormatInformation(bitMatrix: &BitMatrix) -> Result<FormatInformation> {
    if Version::HasValidSizeType(bitMatrix, Type::Micro) {
        // Read top-left format info bits
        let mut formatInfoBits = 0;
        for x in 1..9 {
            // for (int x = 1; x < 9; x++)
            AppendBit(&mut formatInfoBits, getBit(bitMatrix, x, 8, None));
        }
        for y in (1..=7).rev() {
            // for (int y = 7; y >= 1; y--)
            AppendBit(&mut formatInfoBits, getBit(bitMatrix, 8, y, None));
        }

        return Ok(FormatInformation::DecodeMQR(formatInfoBits as u32));
    }

    if Version::HasValidSizeType(bitMatrix, Type::RectMicro) {
        // Read top-left format info bits
        let mut formatInfoBits1 = 0;
        for y in (1..=3).rev() {
            // for (int y = 3; y >= 1; y--){
            AppendBit(&mut formatInfoBits1, getBit(bitMatrix, 11, y, None));
        }
        for x in (8..=10).rev() {
            // for (int x = 10; x >= 8; x--){
            for y in (1..=5).rev() {
                // for (int y = 5; y >= 1; y--){
                AppendBit(&mut formatInfoBits1, getBit(bitMatrix, x, y, None));
            }
        }
        // Read bottom-right format info bits
        let mut formatInfoBits2 = 0;
        let width = bitMatrix.width();
        let height = bitMatrix.height();
        for x in 3..=5 {
            // for (int x = 3; x <= 5; x++){
            AppendBit(
                &mut formatInfoBits2,
                getBit(bitMatrix, width - x, height - 6, None),
            );
        }
        for x in 6..=8 {
            // for (int x = 6; x <= 8; x++){
            for y in 2..=6 {
                // for (int y = 2; y <= 6; y++){
                AppendBit(
                    &mut formatInfoBits2,
                    getBit(bitMatrix, width - x, height - y, None),
                );
            }
        }
        return Ok(FormatInformation::DecodeRMQR(
            formatInfoBits1 as u32,
            formatInfoBits2 as u32,
        ));
    }

    // Read top-left format info bits
    let mut formatInfoBits1 = 0;
    for x in 0..6 {
        // for (int x = 0; x < 6; x++)
        AppendBit(&mut formatInfoBits1, getBit(bitMatrix, x, 8, None));
    }
    // .. and skip a bit in the timing pattern ...
    AppendBit(&mut formatInfoBits1, getBit(bitMatrix, 7, 8, None));
    AppendBit(&mut formatInfoBits1, getBit(bitMatrix, 8, 8, None));
    AppendBit(&mut formatInfoBits1, getBit(bitMatrix, 8, 7, None));
    // .. and skip a bit in the timing pattern ...
    for y in (0..=5).rev() {
        // for (int y = 5; y >= 0; y--)
        AppendBit(&mut formatInfoBits1, getBit(bitMatrix, 8, y, None));
    }

    // Read the top-right/bottom-left pattern including the 'Dark Module' from the bottom-left
    // part that has to be considered separately when looking for mirrored symbols.
    // See also FormatInformation::DecodeQR
    let dimension = bitMatrix.height();
    if dimension < 8 {
        return Err(Exceptions::FORMAT);
    }
    let mut formatInfoBits2 = 0;
    for y in ((dimension - 8)..=(dimension - 1)).rev() {
        // for (int y = dimension - 1; y >= dimension - 8; y--)
        AppendBit(&mut formatInfoBits2, getBit(bitMatrix, 8, y, None));
    }
    for x in (dimension - 8)..dimension {
        // for (int x = dimension - 8; x < dimension; x++)
        AppendBit(&mut formatInfoBits2, getBit(bitMatrix, x, 8, None));
    }

    Ok(FormatInformation::DecodeQR(
        formatInfoBits1 as u32,
        formatInfoBits2 as u32,
    ))
}

pub fn ReadQRCodewords(
    bitMatrix: &BitMatrix,
    version: VersionRef,
    formatInfo: &FormatInformation,
) -> Result<Vec<u8>> {
    let functionPattern: BitMatrix = version.buildFunctionPattern()?;
    let total_codewords = version.getTotalCodewords() as usize;
    let result = dispatch_qr_mask!(
        formatInfo.data_mask,
        read_qr_codewords_masked,
        bitMatrix,
        &functionPattern,
        formatInfo.isMirrored,
        total_codewords
    )?;
    if result.len() != total_codewords {
        return Err(Exceptions::FORMAT);
    }
    Ok(result)
}

fn read_qr_codewords_masked<const MASK: u8>(
    bitMatrix: &BitMatrix,
    functionPattern: &BitMatrix,
    mirrored: bool,
    capacity: usize,
) -> Vec<u8> {
    let mut result = Vec::with_capacity(capacity);
    let mut currentByte = 0;
    let mut readingUp = true;
    let mut bitsRead = 0;
    let dimension = bitMatrix.height();
    // Read columns in pairs, from right to left
    let mut x = (dimension as i32) - 1;
    while x > 0 {
        // for (int x = dimension - 1; x > 0; x -= 2) {
        // Skip whole column with vertical timing pattern.
        if x == 6 {
            x -= 1;
        }
        // Read alternatingly from bottom to top then top to bottom
        for row in 0..dimension {
            // for (int row = 0; row < dimension; row++) {
            let y = if readingUp { dimension - 1 - row } else { row };
            for col in 0..2 {
                // for (int col = 0; col < 2; col++) {
                let xx = (x - col) as u32;
                // Ignore bits covered by the function pattern
                if !functionPattern.get(xx, y) {
                    // Read a bit
                    AppendBit(
                        &mut currentByte,
                        get_data_mask_bit_const::<MASK>(xx, y)
                            != get_bit_direct(bitMatrix, xx, y, mirrored),
                    );
                    // If we've made a whole byte, save it off
                    bitsRead += 1;
                    if bitsRead % 8 == 0 {
                        result.push(std::mem::take(&mut currentByte) as u8);
                    }
                }
            }
        }
        readingUp = !readingUp; // switch directions

        x -= 2;
    }
    result
}

pub fn ReadMQRCodewords(
    bitMatrix: &BitMatrix,
    version: VersionRef,
    formatInfo: &FormatInformation,
) -> Result<Vec<u8>> {
    let functionPattern = version.buildFunctionPattern()?;
    let total_codewords = version.getTotalCodewords() as usize;

    // D3 in a Version M1 symbol, D11 in a Version M3-L symbol and D9
    // in a Version M3-M symbol is a 2x2 square 4-module block.
    // See ISO 18004:2006 6.7.3.
    let hasD4mBlock = version.getVersionNumber() % 2 == 1;
    let d4mBlockIndex = if version.getVersionNumber() == 1 {
        3
    } else if formatInfo.error_correction_level == ErrorCorrectionLevel::L {
        11
    } else {
        9
    };

    // Micro QR data masks 0..=3 map onto standard QR masks 1, 4, 6, 7.
    // Like `dispatch_qr_mask!`, the `_` arm is the only mask-range check.
    let result = match formatInfo.data_mask {
        0 => Ok(read_mqr_codewords_masked::<1>(
            bitMatrix,
            &functionPattern,
            formatInfo.isMirrored,
            hasD4mBlock,
            d4mBlockIndex,
            total_codewords,
        )),
        1 => Ok(read_mqr_codewords_masked::<4>(
            bitMatrix,
            &functionPattern,
            formatInfo.isMirrored,
            hasD4mBlock,
            d4mBlockIndex,
            total_codewords,
        )),
        2 => Ok(read_mqr_codewords_masked::<6>(
            bitMatrix,
            &functionPattern,
            formatInfo.isMirrored,
            hasD4mBlock,
            d4mBlockIndex,
            total_codewords,
        )),
        3 => Ok(read_mqr_codewords_masked::<7>(
            bitMatrix,
            &functionPattern,
            formatInfo.isMirrored,
            hasD4mBlock,
            d4mBlockIndex,
            total_codewords,
        )),
        _ => Err(mask_out_of_range()),
    }?;

    if result.len() != total_codewords {
        return Err(Exceptions::FORMAT);
    }

    Ok(result)
}

fn read_mqr_codewords_masked<const MASK: u8>(
    bitMatrix: &BitMatrix,
    functionPattern: &BitMatrix,
    mirrored: bool,
    hasD4mBlock: bool,
    d4mBlockIndex: usize,
    capacity: usize,
) -> Vec<u8> {
    let mut result = Vec::with_capacity(capacity);
    let mut currentByte = 0;
    let mut readingUp = true;
    let mut bitsRead = 0;
    let dimension = bitMatrix.height();
    // Read columns in pairs, from right to left
    let mut x = (dimension as i32) - 1;
    while x > 0 {
        // Read alternatingly from bottom to top then top to bottom
        for row in 0..dimension {
            let y = if readingUp { dimension - 1 - row } else { row };
            for col in 0..2 {
                let xx = (x - col) as u32;
                // Ignore bits covered by the function pattern
                if !functionPattern.get(xx, y) {
                    // Read a bit
                    AppendBit(
                        &mut currentByte,
                        get_data_mask_bit_const::<MASK>(xx, y)
                            != get_bit_direct(bitMatrix, xx, y, mirrored),
                    );
                    bitsRead += 1;
                    // If we've made a whole byte, save it off; save early if 2x2 data block.
                    if bitsRead == 8
                        || (bitsRead == 4 && hasD4mBlock && (result.len()) == d4mBlockIndex - 1)
                    {
                        result.push(std::mem::take(&mut currentByte) as u8);
                        bitsRead = 0;
                    }
                }
            }
        }
        readingUp = !readingUp; // switch directions

        x -= 2;
    }
    result
}

pub fn ReadQRCodewordsModel1(
    bitMatrix: &BitMatrix,
    version: VersionRef,
    formatInfo: &FormatInformation,
) -> Result<Vec<u8>> {
    let total_codewords = version.getTotalCodewords() as usize;
    let mut result = dispatch_qr_mask!(
        formatInfo.data_mask,
        read_qr_codewords_model1_masked,
        bitMatrix,
        formatInfo.isMirrored,
        total_codewords
    )?;

    if result.len() != total_codewords {
        return Err(Exceptions::FORMAT);
    }
    if let Some(first) = result.first_mut() {
        *first &= 0xf; // ignore corner
    }

    Ok(result)
}

fn read_qr_codewords_model1_masked<const MASK: u8>(
    bitMatrix: &BitMatrix,
    mirrored: bool,
    capacity: usize,
) -> Vec<u8> {
    let mut result = Vec::with_capacity(capacity);
    let dimension = bitMatrix.height();
    let columns = dimension / 4 + 1 + 2;
    for j in 0..columns {
        // for (int j = 0; j < columns; j++) {
        if j <= 1 {
            // vertical symbols on the right side
            let rows = (dimension - 8) / 4;
            for i in 0..rows {
                // for (int i = 0; i < rows; i++) {
                if j == 0 && i % 2 == 0 && i > 0 && i < rows - 1
                // extension
                {
                    continue;
                }
                let x = (dimension - 1) - (j * 2);
                let y = (dimension - 1) - (i * 4);
                let mut currentByte = 0;
                for b in 0..8 {
                    // for (int b = 0; b < 8; b++) {
                    AppendBit(
                        &mut currentByte,
                        get_data_mask_bit_const::<MASK>(x - b % 2, y - (b / 2))
                            != get_bit_direct(bitMatrix, x - b % 2, y - (b / 2), mirrored),
                    );
                }
                result.push(currentByte as u8);
            }
        } else if columns - j <= 4 {
            // vertical symbols on the left side
            let rows = (dimension - 16) / 4;
            for i in 0..rows {
                // for (int i = 0; i < rows; i++) {
                let x = (columns - j - 1) * 2 + 1 + (if columns - j == 4 { 1 } else { 0 }); // timing
                let y = (dimension - 1) - 8 - (i * 4);
                let mut currentByte = 0;
                for b in 0..8 {
                    // for (int b = 0; b < 8; b++) {
                    AppendBit(
                        &mut currentByte,
                        get_data_mask_bit_const::<MASK>(x - b % 2, y - (b / 2))
                            != get_bit_direct(bitMatrix, x - b % 2, y - (b / 2), mirrored),
                    );
                }
                result.push(currentByte as u8);
            }
        } else {
            // horizontal symbols
            let rows = dimension / 2;
            for i in 0..rows {
                // for (int i = 0; i < rows; i++) {
                if j == 2 && i >= rows - 4
                // alignment & finder
                {
                    continue;
                }
                if i == 0 && j % 2 == 1 && j + 1 != columns - 4
                // extension
                {
                    continue;
                }
                let x = (dimension - 1) - (2 * 2) - (j - 2) * 4;
                let y = (dimension - 1) - (i * 2) - (if i >= rows - 3 { 1 } else { 0 }); // timing
                let mut currentByte = 0;
                for b in 0..8 {
                    // for (int b = 0; b < 8; b++) {
                    AppendBit(
                        &mut currentByte,
                        get_data_mask_bit_const::<MASK>(x - b % 4, y - (b / 4))
                            != get_bit_direct(bitMatrix, x - b % 4, y - (b / 4), mirrored),
                    );
                }
                result.push(currentByte as u8);
            }
        }
    }
    result
}

pub fn ReadRMQRCodewords(
    bitMatrix: &BitMatrix,
    version: VersionRef,
    formatInfo: &FormatInformation,
) -> Result<Vec<u8>> {
    let functionPattern = version.buildFunctionPattern()?;
    let total_codewords = version.getTotalCodewords() as usize;
    let result = dispatch_qr_mask!(
        formatInfo.data_mask,
        read_rmqr_codewords_masked,
        bitMatrix,
        &functionPattern,
        formatInfo.isMirrored,
        total_codewords
    )?;
    if result.len() != total_codewords {
        return Err(Exceptions::FORMAT);
    }
    Ok(result)
}

fn read_rmqr_codewords_masked<const MASK: u8>(
    bitMatrix: &BitMatrix,
    functionPattern: &BitMatrix,
    mirrored: bool,
    capacity: usize,
) -> Vec<u8> {
    let mut result = Vec::with_capacity(capacity);
    let mut currentByte = 0;
    let mut readingUp = true;
    let mut bitsRead = 0;
    let width = bitMatrix.width();
    let height = bitMatrix.height();
    // Read columns in pairs, from right to left
    let mut x = width as i32 - 1 - 1;
    while x > 0 {
        // for (int x = width - 1 - 1; x > 0; x -= 2) { // Skip right edge alignment
        // Read alternatingly from bottom to top then top to bottom
        for row in 0..height {
            // for (int row = 0; row < height; row++) {
            let y = if readingUp { height - 1 - row } else { row };
            for col in 0..2 {
                // for (int col = 0; col < 2; col++) {
                let xx = x - col;
                // Ignore bits covered by the function pattern
                if !functionPattern.get(xx as u32, y) {
                    // Read a bit
                    AppendBit(
                        &mut currentByte,
                        get_data_mask_bit_const::<MASK>(xx as u32, y)
                            != get_bit_direct(bitMatrix, xx as u32, y, mirrored),
                    );
                    // If we've made a whole byte, save it off
                    bitsRead += 1;
                    if bitsRead % 8 == 0 {
                        // if (++bitsRead % 8 == 0){
                        result.push(currentByte as u8);
                        currentByte = 0;
                    }
                }
            }
        }
        readingUp = !readingUp; // switch directions

        x -= 2
    }
    result
}

pub fn ReadCodewords(
    bitMatrix: &BitMatrix,
    version: VersionRef,
    formatInfo: &FormatInformation,
) -> Result<Vec<u8>> {
    match version.qr_type {
        Type::Model1 => ReadQRCodewordsModel1(bitMatrix, version, formatInfo),
        Type::Model2 => ReadQRCodewords(bitMatrix, version, formatInfo),
        Type::Micro => ReadMQRCodewords(bitMatrix, version, formatInfo),
        Type::RectMicro => ReadRMQRCodewords(bitMatrix, version, formatInfo),
    }
}
