/*
 * Copyright 2020 Axel Waggershauser
 * Copyright 2024 Axel Waggershauser
 */
// SPDX-License-Identifier: Apache-2.0

// Ported from zxing-cpp: core/src/oned/ODDataBarLimitedReader.cpp, and the parts of
// core/src/oned/ODDataBarCommon.{h,cpp} it uses.

use crate::{
    BarcodeFormat, Binarizer, DecodeHints, Exceptions, RXingResult, RXingResultMetadataType,
    RXingResultMetadataValue, Reader,
    common::{BitArray, Result},
    oned::OneDReader,
    point,
};

use super::{DataCharacter, DataCharacterTrait, rss_utils};

/// Elements in a character: 7 bars and 7 spaces.
const CHAR_LEN: usize = 14;
/// Elements in a symbol, from the bar of the left guard to the bar of the right guard.
const SYMBOL_LEN: usize = 1 + 3 * CHAR_LEN + 2;

/// The 2D linkage flag of ISO/IEC 24724: added to the symbol value of the linear component of a
/// GS1 Composite symbol.
const LINKAGE_FLAG: u64 = 2_015_133_531_096;
/// The largest value a symbol carries: DataBar Limited only encodes GTINs whose indicator digit
/// is 0 or 1.
const MAX_VALUE: u64 = 1_999_999_999_999;

/// The 89 check characters, as bit strings of 18 modules in which the first element is ones.
const CHECK_CHARS: [u32; 89] = [
    0b10_10101010_11100010,
    0b10_10101010_01110010,
    0b10_10101010_00111010,
    0b10_10101001_01110010,
    0b10_10101001_00111010,
    0b10_10101000_10111010,
    0b10_10100101_01110010,
    0b10_10100101_00111010,
    0b10_10100100_10111010,
    0b10_10100010_10111010,
    0b10_10010101_01110010,
    0b10_10010101_00111010,
    0b10_10010100_10111010,
    0b10_10010010_10111010,
    0b10_10001010_10111010,
    0b10_01010101_01110010,
    0b10_01010101_00111010,
    0b10_01010100_10111010,
    0b10_01010010_10111010,
    0b10_01001010_10111010,
    0b10_00101010_10111010,
    0b10_10101011_01100010,
    0b10_10101011_00110010,
    0b10_10101011_00011010,
    0b10_10101001_10110010,
    0b10_10101001_10011010,
    0b10_10101000_11011010,
    0b10_10100101_10110010,
    0b10_10100101_10011010,
    0b10_10100100_11011010,
    0b10_10100010_11011010,
    0b10_10010101_10110010,
    0b10_10010101_10011010,
    0b10_10010100_11011010,
    0b10_10010010_11011010,
    0b10_10001010_11011010,
    0b10_01010101_10110010,
    0b10_01010101_10011010,
    0b10_01010100_11011010,
    0b10_01010010_11011010,
    0b10_01001010_11011010,
    0b10_00101010_11011010,
    0b10_10101011_10100010,
    0b10_10101011_10010010,
    0b10_10101001_11010010,
    0b10_10010101_11010010,
    0b10_01010101_11010010,
    0b10_10101101_01100010,
    0b10_10101101_00110010,
    0b10_10101101_00011010,
    0b10_10101100_10110010,
    0b10_10010110_10110010,
    0b10_10010110_10011010,
    0b10_10010110_01011010,
    0b10_10010011_01011010,
    0b10_10001011_01011010,
    0b10_01010110_10110010,
    0b10_01010110_10011010,
    0b10_01001011_01011010,
    0b10_10110101_01100010,
    0b10_10110101_00110010,
    0b10_10110101_00011010,
    0b10_10110100_10110010,
    0b10_10110100_10011010,
    0b10_10110010_10110010,
    0b10_01011010_10110010,
    0b10_01011010_10011010,
    0b10_01011010_01011010,
    0b10_01011001_01011010,
    0b10_01001101_01011010,
    0b10_00101101_01011010,
    0b10_11010101_01100010,
    0b10_11010101_00110010,
    0b10_11010101_00011010,
    0b10_11010100_10110010,
    0b10_11010100_10011010,
    0b10_11010100_01011010,
    0b10_11010010_10110010,
    0b10_11010010_10011010,
    0b10_11001010_10110010,
    0b11_01010101_00110010,
    0b11_01010101_00011010,
    0b11_01010100_10110010,
    0b11_01010100_10011010,
    0b11_01010100_01011010,
    0b11_01010010_10011010,
    0b11_01010010_01011010,
    0b11_01001010_10011010,
    0b11_01010101_10010010,
];

/**
 * Decodes GS1 DataBar Limited, formerly RSS Limited. See ISO/IEC 24724:2011.
 *
 * Like the RSS-14 reader, it reports a symbol only once it has read it on two rows.
 */
#[derive(Default)]
pub struct RSSLimitedReader {
    /// The widths of the spaces and bars of the current row.
    runs: Vec<u32>,
    /// The values read so far, each with the number of rows it was read on.
    candidates: Vec<(u64, u32)>,
}

impl RSSLimitedReader {
    pub const fn new() -> Self {
        Self {
            runs: Vec::new(),
            candidates: Vec::new(),
        }
    }
}

impl OneDReader for RSSLimitedReader {
    fn decode_row(
        &mut self,
        row_number: u32,
        row: &BitArray,
        _hints: &DecodeHints,
    ) -> Result<RXingResult> {
        record_runs(row, &mut self.runs);
        let symbol = find_symbol(&self.runs).ok_or(Exceptions::NOT_FOUND)?;

        let count = match self
            .candidates
            .iter_mut()
            .find(|(value, _)| *value == symbol.value)
        {
            Some((_, count)) => {
                *count += 1;
                *count
            }
            None => {
                self.candidates.push((symbol.value, 1));
                1
            }
        };
        if count < 2 {
            return Err(Exceptions::NOT_FOUND);
        }

        let mut result = RXingResult::new(
            &gtin_text(symbol.value),
            Vec::new(),
            vec![
                point(symbol.x_start as f32, row_number as f32),
                point(symbol.x_stop as f32, row_number as f32),
            ],
            BarcodeFormat::RSS_LIMITED,
        );
        result.putMetadata(
            RXingResultMetadataType::SYMBOLOGY_IDENTIFIER,
            RXingResultMetadataValue::SymbologyIdentifier("]e0".to_owned()),
        );

        Ok(result)
    }
}

impl Reader for RSSLimitedReader {
    fn decode<B: Binarizer>(&mut self, image: &mut crate::BinaryBitmap<B>) -> Result<RXingResult> {
        self.decode_with_hints(image, &DecodeHints::default())
    }

    // Note that we don't try rotation without the try harder flag, even if rotation was supported.
    fn decode_with_hints<B: Binarizer>(
        &mut self,
        image: &mut crate::BinaryBitmap<B>,
        hints: &DecodeHints,
    ) -> Result<RXingResult> {
        if let Ok(res) = self._do_decode(image, hints) {
            return Ok(res);
        }
        if !(hints.TryHarder.unwrap_or(false) && image.is_rotate_supported()) {
            return Err(Exceptions::NOT_FOUND);
        }

        let mut rotated_image = image.rotate_counter_clockwise();
        let mut result = self._do_decode(&mut rotated_image, hints)?;
        // Record that we found it rotated 90 degrees CCW / 270 degrees CW, plus the 180 degrees
        // _do_decode() records when it read the row reversed.
        let orientation = match result
            .getRXingResultMetadata()
            .get(&RXingResultMetadataType::ORIENTATION)
        {
            Some(RXingResultMetadataValue::Orientation(orientation)) => (270 + orientation) % 360,
            _ => 270,
        };
        result.putMetadata(
            RXingResultMetadataType::ORIENTATION,
            RXingResultMetadataValue::Orientation(orientation),
        );
        let height = rotated_image.get_height();
        for point in result.getPointsMut() {
            std::mem::swap(&mut point.x, &mut point.y);
            point.x = height as f32 - point.x - 1.0;
        }

        Ok(result)
    }

    fn reset(&mut self) {
        self.candidates.clear();
    }
}

/// A symbol found in a row: its value without the check digit, and its first and last pixel.
struct Symbol {
    value: u64,
    x_start: u32,
    x_stop: u32,
}

/// Fills `runs` with the widths of the alternating spaces and bars of `row`, laid out like
/// zxing-cpp's `PatternRow`: it starts and ends with a space, 0 wide when the row starts or ends
/// with a bar, so bars sit at odd indices.
fn record_runs(row: &BitArray, runs: &mut Vec<u32>) {
    runs.clear();
    let size = row.get_size();
    let mut position = 0;
    let mut is_bar = false;
    while position < size {
        let next = if is_bar {
            row.getNextUnset(position)
        } else {
            row.getNextSet(position)
        };
        runs.push((next - position) as u32);
        position = next;
        is_bar = !is_bar;
    }
    if !is_bar {
        // the last run was a bar, or the row is empty
        runs.push(0);
    }
}

/// Returns the first symbol in `runs`, from left to right.
fn find_symbol(runs: &[u32]) -> Option<Symbol> {
    // `start` is the index of the left guard bar
    let mut start = 1;
    while start + SYMBOL_LEN <= runs.len() {
        if let Some(symbol) = decode_symbol_at(runs, start) {
            return Some(symbol);
        }
        start += 2;
    }
    None
}

fn decode_symbol_at(runs: &[u32], start: usize) -> Option<Symbol> {
    let symbol = &runs[start..start + SYMBOL_LEN];
    // The spaces before and after the symbol, unless it starts at the first bar or ends at the
    // last bar of the row.
    let space_before = (start > 1).then(|| runs[start - 1]);
    let space_after = (start + SYMBOL_LEN + 1 < runs.len()).then(|| runs[start + SYMBOL_LEN]);

    if !is_guard(symbol[27], symbol[43]) {
        return None;
    }
    let space_size = (symbol[27] + symbol[43]) / 2;
    if space_before.is_some_and(|space| space < space_size)
        || space_after.is_some_and(|space| space < 4 * space_size)
    {
        return None;
    }
    let min_bar = symbol[0].min(symbol[28]).min(symbol[44]);
    let max_bar = symbol[0].max(symbol[28]).max(symbol[44]);
    if max_bar > min_bar * 4 / 3 + 1 {
        return None;
    }

    let left_view = &symbol[1..1 + CHAR_LEN];
    let check_view = &symbol[1 + CHAR_LEN..1 + 2 * CHAR_LEN];
    let right_view = &symbol[1 + 2 * CHAR_LEN..1 + 3 * CHAR_LEN];
    let left_width = left_view.iter().sum();
    let check_width = check_view.iter().sum();
    let right_width = right_view.iter().sum();
    if !has_26_to_18_ratio(left_width, check_width) || !has_26_to_18_ratio(right_width, check_width)
    {
        return None;
    }

    let module_size = f64::from(left_width + check_width + right_width) / f64::from(26 + 18 + 26);
    if space_before.is_some_and(|space| f64::from(space) < module_size)
        || space_after.is_some_and(|space| f64::from(space) < 5.0 * module_size)
    {
        return None;
    }

    let checksum = check_character(check_view)?;
    let left = read_data_character(left_view)?;
    let right = read_data_character(right_view)?;
    if (left.getChecksumPortion() + 20 * right.getChecksumPortion()) % 89 != checksum {
        return None;
    }

    Some(Symbol {
        value: symbol_value(&left, &right)?,
        x_start: runs[..start].iter().sum(),
        x_stop: runs[..start + SYMBOL_LEN]
            .iter()
            .sum::<u32>()
            .saturating_sub(1),
    })
}

fn is_guard(a: u32, b: u32) -> bool {
    let (a, b) = (i64::from(a), i64::from(b));
    a > b * 3 / 4 - 2 && a < b * 5 / 4 + 2
}

fn has_26_to_18_ratio(v26: u32, v18: u32) -> bool {
    let (v26, v18) = (f64::from(v26), f64::from(v18));
    let expected = v18 / 18.0 * 26.0;
    v26 + 1.5 * v26 / 26.0 > expected && v26 - 1.5 * v26 / 26.0 < expected
}

/// The widths, in modules, of the elements of a character `mods` modules wide, derived from the
/// distances between similar edges, which depend less on the threshold between bars and spaces.
///
/// To make these distances unambiguous, ISO/IEC 24724 has either the odd or the even elements
/// include one that is a single module wide; in a DataBar Limited character it is an even one
/// (the 2nd, 4th, ... element). See https://github.com/zxing-cpp/zxing-cpp/issues/935.
fn normalized_pattern_from_e2e(view: &[u32], mods: i32) -> Option<[i32; CHAR_LEN]> {
    let width = view.iter().sum::<u32>();
    if width == 0 {
        return None;
    }
    let module_size = f64::from(width) / f64::from(mods);

    let mut widths = [0; CHAR_LEN];
    // first assume that the first element is 1 module wide
    widths[0] = 1;
    let mut sum = widths[0];
    for i in 0..CHAR_LEN - 2 {
        let e2e = (f64::from(view[i] + view[i + 1]) / module_size + 0.5) as i32;
        widths[i + 1] = e2e - widths[i];
        sum += widths[i + 1];
    }
    // the last element makes the character `mods` modules wide
    widths[CHAR_LEN - 1] = mods - sum;

    // readjust so that the narrowest even element is 1 module wide
    let min_even = widths.iter().skip(1).step_by(2).copied().min().unwrap_or(1);
    if min_even > 1 {
        for i in (0..CHAR_LEN).step_by(2) {
            widths[i] += min_even - 1;
            widths[i + 1] -= min_even - 1;
        }
    }

    Some(widths)
}

/// The checksum the check character encodes: its index in `CHECK_CHARS`.
fn check_character(view: &[u32]) -> Option<u32> {
    let widths = normalized_pattern_from_e2e(view, 18)?;
    if widths.iter().any(|&width| width < 1) {
        return None;
    }
    let pattern = widths
        .iter()
        .enumerate()
        .fold(0_u32, |pattern, (i, &width)| {
            let width = width as u32;
            let ones = if i % 2 == 0 { (1 << width) - 1 } else { 0 };
            (pattern << width) | ones
        });

    CHECK_CHARS
        .iter()
        .position(|&check| check == pattern)
        .map(|index| index as u32)
}

fn read_data_character(view: &[u32]) -> Option<DataCharacter> {
    const G_SUM: [u32; 7] = [0, 183064, 820064, 1000776, 1491021, 1979845, 1996939];
    const T_EVEN: [u32; 7] = [28, 728, 6454, 203, 2408, 1, 16632];
    const ODD_SUM: [u32; 7] = [17, 13, 9, 15, 11, 19, 7];
    const ODD_WIDEST: [u32; 7] = [6, 5, 3, 5, 4, 8, 1];

    let widths = normalized_pattern_from_e2e(view, 26)?;
    // A data character whose elements do not fit the widths ISO/IEC 24724 allows cannot be
    // valid; rejecting it here also keeps the arithmetic below in range.
    if widths.iter().any(|&width| width < 1) {
        return None;
    }
    let widths = widths.map(|width| width as u32);

    let checksum = widths
        .iter()
        .rev()
        .fold(0, |checksum, &width| 3 * checksum + width);

    let mut odd = [0; 7];
    let mut even = [0; 7];
    for (i, &width) in widths.iter().enumerate() {
        if i % 2 == 0 {
            odd[i / 2] = width;
        } else {
            even[i / 2] = width;
        }
    }

    let odd_sum: u32 = odd.iter().sum();
    let group = ODD_SUM.iter().position(|&sum| sum == odd_sum)?;
    let odd_widest = ODD_WIDEST[group];
    let even_widest = 9 - odd_widest;
    if odd.iter().any(|&width| width > odd_widest) || even.iter().any(|&width| width > even_widest)
    {
        return None;
    }
    let odd_value = rss_utils::getRSSvalue(&odd, odd_widest, false);
    let even_value = rss_utils::getRSSvalue(&even, even_widest, true);

    Some(DataCharacter::new(
        odd_value * T_EVEN[group] + even_value + G_SUM[group],
        checksum,
    ))
}

/// The GTIN, without its check digit, that two data characters encode.
fn symbol_value(left: &DataCharacter, right: &DataCharacter) -> Option<u64> {
    let mut value = 2_013_571 * u64::from(left.getValue()) + u64::from(right.getValue());
    // In the linear component of a GS1 Composite symbol, the 2D linkage flag is added to the
    // value (ISO/IEC 24724:2011, 6.2.3).
    if value >= LINKAGE_FLAG {
        value -= LINKAGE_FLAG;
    }
    (value <= MAX_VALUE).then_some(value)
}

/// The 14-digit GTIN: the 13 digits of `value` and their GS1 check digit.
fn gtin_text(value: u64) -> String {
    let mut text = format!("{value:013}");
    let sum: u32 = text
        .bytes()
        .enumerate()
        .map(|(i, digit)| u32::from(digit - b'0') * if i % 2 == 0 { 3 } else { 1 })
        .sum();
    text.push(char::from(b'0' + ((10 - sum % 10) % 10) as u8));
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value_of(left: u32, right: u32) -> Option<u64> {
        symbol_value(&DataCharacter::new(left, 0), &DataCharacter::new(right, 0))
    }

    #[test]
    fn two_characters_encode_a_gtin_without_its_check_digit() {
        // 2013571 * 471436 + 858564 = 949270716520
        assert_eq!(value_of(471_436, 858_564), Some(949_270_716_520));
        assert_eq!(gtin_text(949_270_716_520), "09492707165204");
        assert_eq!(gtin_text(950_600_013_435), "09506000134352");
        assert_eq!(gtin_text(1), "00000000000017");
    }

    #[test]
    fn the_linkage_flag_is_taken_off_the_value() {
        // 2013571 * 1472212 + 858564 = LINKAGE_FLAG + 949270716520
        assert_eq!(value_of(1_472_212, 858_564), Some(949_270_716_520));
    }

    #[test]
    fn values_beyond_indicator_digit_1_are_rejected() {
        // 2013571 * 993260 + 468539 = MAX_VALUE
        assert_eq!(value_of(993_260, 468_539), Some(MAX_VALUE));
        assert_eq!(gtin_text(MAX_VALUE), "19999999999991");
        assert_eq!(value_of(993_260, 468_540), None);
        // 2013571 * 1994036 + 468540 = LINKAGE_FLAG + MAX_VALUE + 1
        assert_eq!(value_of(1_994_036, 468_540), None);
    }

    #[test]
    fn runs_start_and_end_with_a_space() {
        // bars at 0..2, 4 and 9: ##..#....#
        let mut row = BitArray::with_size(10);
        for i in [0, 1, 4, 9] {
            row.set(i);
        }
        let mut runs = Vec::new();

        record_runs(&row, &mut runs);
        assert_eq!(runs, vec![0, 2, 2, 1, 4, 1, 0]);

        record_runs(&BitArray::with_size(5), &mut runs);
        assert_eq!(runs, vec![5]);
    }
}
