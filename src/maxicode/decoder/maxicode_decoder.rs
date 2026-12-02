/*
 * Copyright 2011 ZXing authors
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

//! The main class which implements MaxiCode decoding -- as opposed to locating and extracting
//! the MaxiCode from an image.
//!
//! Author: Manuel Kasten

use std::sync::LazyLock;

use crate::{
    DecodeHints, Exceptions,
    common::{
        BitMatrix, DecoderRXingResult, Result,
        reedsolomon::{PredefinedGenericGF, ReedSolomonDecoder},
    },
};

use super::{BitMatrixParser, decoded_bit_stream_parser};

const ALL: u8 = 0;
const EVEN: u8 = 1;
const ODD: u8 = 2;

static RS_DECODER: LazyLock<ReedSolomonDecoder> =
    LazyLock::new(|| ReedSolomonDecoder::new(PredefinedGenericGF::MaxicodeField64.into()));

pub fn decode(bits: &BitMatrix) -> Result<DecoderRXingResult> {
    decode_with_hints(bits, &DecodeHints::default())
}

pub fn decode_with_hints(bits: &BitMatrix, _hints: &DecodeHints) -> Result<DecoderRXingResult> {
    let parser = BitMatrixParser::new(bits);
    let mut codewords = parser.readCodewords();

    correct_errors::<0, 10, 10, 20, ALL>(&mut codewords)?;
    let mode = codewords[0] & 0x0F;
    let datawords_len = match mode {
        2..=4 => {
            correct_errors::<20, 84, 40, 62, EVEN>(&mut codewords)?;
            correct_errors::<20, 84, 40, 62, ODD>(&mut codewords)?;
            94
        }
        5 => {
            correct_errors::<20, 68, 56, 62, EVEN>(&mut codewords)?;
            correct_errors::<20, 68, 56, 62, ODD>(&mut codewords)?;
            78
        }
        _ => return Err(Exceptions::NOT_FOUND),
    };

    let mut datawords = [0u8; 94];
    datawords[0..10].copy_from_slice(&codewords[0..10]);
    datawords[10..datawords_len].copy_from_slice(&codewords[20..datawords_len + 10]);

    decoded_bit_stream_parser::decode(&datawords[..datawords_len], mode)
}

/// Number of codewords in a MaxiCode symbol, as returned by `BitMatrixParser::readCodewords`.
const NUM_CODEWORDS: usize = 144;

/// Runs Reed-Solomon correction over one MaxiCode error-correction block in place.
///
/// The block spans `DATA + EC` codewords starting at `START`. In `EVEN`/`ODD` mode only every
/// other codeword (starting at `START` or `START + 1`) belongs to the block. `BUF_LEN` is the
/// number of codewords in the block; it must be passed explicitly because stable Rust cannot
/// size an array from `(DATA + EC) / step`, but it is checked against the other parameters at
/// compile time, as is the block fitting inside the symbol.
fn correct_errors<
    const START: usize,
    const DATA: usize,
    const EC: usize,
    const BUF_LEN: usize,
    const MODE: u8,
>(
    codeword_bytes: &mut [u8; NUM_CODEWORDS],
) -> Result<()> {
    const {
        assert!(MODE <= ODD, "MaxiCode EC mode must be ALL, EVEN, or ODD");
        let step = if MODE == ALL { 1 } else { 2 };
        let offset = if MODE == ODD { 1 } else { 0 };
        assert!(
            DATA.is_multiple_of(step) && EC.is_multiple_of(step),
            "data and EC counts must split evenly between EVEN and ODD"
        );
        assert!(
            (DATA + EC) / step == BUF_LEN,
            "BUF_LEN must equal (DATA + EC) / step"
        );
        assert!(BUF_LEN > 0, "an EC block must contain codewords");
        assert!(
            START + offset + (BUF_LEN - 1) * step < NUM_CODEWORDS,
            "EC block must lie inside the symbol"
        );
    }
    let step: usize = if MODE == ALL { 1 } else { 2 };
    let offset: usize = if MODE == ODD { 1 } else { 0 };

    // First read into a stack array of ints
    let mut codewords_ints = [0i32; BUF_LEN];
    for (j, slot) in codewords_ints.iter_mut().enumerate() {
        *slot = codeword_bytes[START + offset + j * step] as i32;
    }

    RS_DECODER.decode(&mut codewords_ints, (EC / step) as i32)?;

    // Copy back into array of bytes -- only need to worry about the bytes that were data
    // We don't care about errors in the error-correction codewords
    for (j, &cw) in codewords_ints[..DATA / step].iter().enumerate() {
        codeword_bytes[START + offset + j * step] = cw as u8;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::reedsolomon::ReedSolomonEncoder;

    /// Returns `data` followed by `ec` Reed-Solomon check codewords over MaxiCode's GF(64).
    fn rs_block(data: &[i32], ec: usize) -> Vec<i32> {
        let mut block = data.to_vec();
        block.resize(data.len() + ec, 0);
        ReedSolomonEncoder::new(PredefinedGenericGF::MaxicodeField64.into())
            .unwrap()
            .encode(&mut block, ec)
            .unwrap();
        block
    }

    /// Writes `block` into `codewords` at `start + offset + j * step`, mirroring the layout that
    /// `correct_errors` reads.
    fn place(
        codewords: &mut [u8; NUM_CODEWORDS],
        start: usize,
        step: usize,
        offset: usize,
        block: &[i32],
    ) {
        for (j, &cw) in block.iter().enumerate() {
            codewords[start + offset + j * step] = cw as u8;
        }
    }

    fn data(len: usize, seed: i32) -> Vec<i32> {
        (0..len as i32).map(|i| (i * 7 + seed) % 64).collect()
    }

    #[test]
    fn primary_block_corrects_contiguous_codewords() {
        let block = rs_block(&data(10, 3), 10);
        let mut codewords = [0u8; NUM_CODEWORDS];
        place(&mut codewords, 0, 1, 0, &block);
        // Codewords outside the primary block must not be read or written.
        codewords[20..].fill(0x2A);
        let expected = codewords;

        codewords[1] ^= 0x15;
        codewords[7] ^= 0x01;
        codewords[15] ^= 0x3F; // an EC codeword

        correct_errors::<0, 10, 10, 20, ALL>(&mut codewords).unwrap();
        assert_eq!(codewords[..10], expected[..10], "data codewords restored");
        assert_eq!(codewords[20..], expected[20..], "secondary area untouched");
        // Only data codewords are copied back, so the corrupted EC codeword is left as-is.
        assert_eq!(codewords[15], expected[15] ^ 0x3F);
    }

    /// Runs the EVEN then ODD secondary-block corrections for one mode's block sizes and checks
    /// that each pass touches only its own interleaved positions.
    fn check_interleaved<const DATA: usize, const EC: usize>(
        even: impl Fn(&mut [u8; NUM_CODEWORDS]) -> Result<()>,
        odd: impl Fn(&mut [u8; NUM_CODEWORDS]) -> Result<()>,
    ) {
        let even_block = rs_block(&data(DATA / 2, 5), EC / 2);
        let odd_block = rs_block(&data(DATA / 2, 11), EC / 2);
        let mut codewords = [0u8; NUM_CODEWORDS];
        codewords[..20].fill(0x11);
        place(&mut codewords, 20, 2, 0, &even_block);
        place(&mut codewords, 20, 2, 1, &odd_block);
        let expected = codewords;

        let even_bad = 20 + 2 * 3; // even data codeword #3
        let odd_bad = 20 + 1 + 2 * 9; // odd data codeword #9
        codewords[even_bad] ^= 0x21;
        codewords[odd_bad] ^= 0x0C;

        even(&mut codewords).unwrap();
        assert_eq!(
            codewords[even_bad], expected[even_bad],
            "EVEN pass fixes even codeword"
        );
        assert_eq!(
            codewords[odd_bad],
            expected[odd_bad] ^ 0x0C,
            "EVEN pass leaves odd codewords alone"
        );

        odd(&mut codewords).unwrap();
        assert_eq!(
            codewords, expected,
            "both passes together restore every codeword"
        );
    }

    #[test]
    fn secondary_blocks_modes_2_to_4_are_interleaved() {
        check_interleaved::<84, 40>(
            correct_errors::<20, 84, 40, 62, EVEN>,
            correct_errors::<20, 84, 40, 62, ODD>,
        );
    }

    #[test]
    fn secondary_blocks_mode_5_are_interleaved() {
        check_interleaved::<68, 56>(
            correct_errors::<20, 68, 56, 62, EVEN>,
            correct_errors::<20, 68, 56, 62, ODD>,
        );
    }

    #[test]
    fn too_many_errors_is_an_error() {
        let block = rs_block(&data(10, 3), 10);
        let mut codewords = [0u8; NUM_CODEWORDS];
        place(&mut codewords, 0, 1, 0, &block);
        // Ten EC codewords correct at most five errors.
        for cw in codewords.iter_mut().take(8) {
            *cw ^= 0x2B;
        }
        assert!(correct_errors::<0, 10, 10, 20, ALL>(&mut codewords).is_err());
    }
}
