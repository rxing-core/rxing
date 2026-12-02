/*
 * Copyright 2014 ZXing authors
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

use regex::Regex;

use crate::{
    BarcodeFormat, RXingResult, client::result::VINParsedRXingResult, common::Result,
    exceptions::Exceptions,
};

use super::ParsedClientResult;

use std::sync::LazyLock;

static IOQ_MATCHER: LazyLock<Regex> = LazyLock::new(|| Regex::new(IOQ).unwrap());
static AZ09_MATCHER: LazyLock<Regex> = LazyLock::new(|| Regex::new(AZ09).unwrap());

/// Detects a result that is likely a vehicle identification number.
///
/// Author: Sean Owen
pub fn parse(result: &RXingResult) -> Option<ParsedClientResult> {
    if result.getBarcodeFormat() != &BarcodeFormat::CODE_39 {
        return None;
    }

    let raw_text_massaged = super::ResultParser::getMassagedText(result);
    let raw_text_res = raw_text_massaged.trim();
    let raw_text = IOQ_MATCHER.replace_all(raw_text_res, "").to_string();

    if !AZ09_MATCHER.is_match(&raw_text) {
        return None;
    }

    let check_cs = check_checksum(&raw_text).unwrap_or(false);
    if !check_cs {
        return None;
    }
    let wmi = &raw_text[..3];

    let country_code = country_code(wmi).unwrap_or("");
    let model_year = model_year(
        raw_text.chars().nth(9).unwrap_or('_'),
        raw_text.chars().next().unwrap_or('_'),
        raw_text.chars().nth(6).unwrap_or('_'),
        current_year(),
    );

    Some(ParsedClientResult::VINResult(VINParsedRXingResult::new(
        raw_text.to_owned(),
        wmi.to_owned(),
        raw_text[3..9].to_owned(),
        raw_text[9..17].to_owned(),
        country_code.to_owned(),
        raw_text[3..8].to_owned(),
        model_year?,
        raw_text.chars().nth(10)?,
        raw_text[11..].to_owned(),
    )))
}

const IOQ: &str = "[IOQ]";
const AZ09: &str = "^[A-Z0-9]{17}$";

fn check_checksum(vin: &str) -> Result<bool> {
    let mut sum = 0;
    for i in 0..vin.len() {
        sum += vin_position_weight(i + 1)? as u32
            * vin_char_value(vin.chars().nth(i).ok_or(Exceptions::ILLEGAL_ARGUMENT)?)?;
    }
    let check_to_char = vin.chars().nth(8).ok_or(Exceptions::ILLEGAL_ARGUMENT)?;
    let expected_check_char = check_char((sum % 11) as u8)?;
    Ok(check_to_char == expected_check_char)
}

fn vin_char_value(c: char) -> Result<u32> {
    match c {
        'A'..='I' => Ok((c as u8 as u32 - b'A' as u32) + 1),
        'J'..='R' => Ok((c as u8 as u32 - b'J' as u32) + 1),
        'S'..='Z' => Ok((c as u8 as u32 - b'S' as u32) + 2),
        '0'..='9' => Ok(c as u8 as u32 - b'0' as u32),
        _ => Err(Exceptions::illegal_argument_with("vin char out of range")),
    }
}

fn vin_position_weight(position: usize) -> Result<usize> {
    match position {
        1..=7 => Ok(9 - position),
        8 => Ok(10),
        9 => Ok(0),
        10..=17 => Ok(19 - position),
        _ => Err(Exceptions::illegal_argument_with(
            "vin position weight out of bounds",
        )),
    }
}

fn check_char(remainder: u8) -> Result<char> {
    match remainder {
        0..=9 => Ok((b'0' + remainder) as char),
        10 => Ok('X'),
        _ => Err(Exceptions::illegal_argument_with("remainder too high")),
    }
}

/// The model year coded by `code`, the VIN's 10th character, or `None` if it is not a year code.
///
/// The codes repeat every 30 years (A is 1980, 2010 and 2040). For North American VINs, whose
/// manufacturer ID starts with 1 to 5, the 7th character picks the cycle: a letter means 2010 to
/// 2039, a digit 1980 to 2009. Elsewhere the VIN does not say, so this takes the latest year that
/// is no later than `current_year + 1`, since a model year can run a year ahead.
fn model_year(code: char, wmi_first: char, seventh: char, current_year: u32) -> Option<u32> {
    let offset = match code {
        'A'..='H' => code as u32 - 'A' as u32,
        'J'..='N' => code as u32 - 'J' as u32 + 8,
        'P' => 13,
        'R'..='T' => code as u32 - 'R' as u32 + 14,
        'V'..='Y' => code as u32 - 'V' as u32 + 17,
        '1'..='9' => code as u32 - '1' as u32 + 21,
        _ => return None,
    };
    let first_cycle = 1980 + offset;
    if ('1'..='5').contains(&wmi_first) {
        return Some(if seventh.is_ascii_alphabetic() {
            first_cycle + 30
        } else {
            first_cycle
        });
    }
    let mut year = first_cycle;
    while year + 30 <= current_year + 1 {
        year += 30;
    }
    Some(year)
}

/// The current year in UTC, from the same clock as result timestamps.
fn current_year() -> u32 {
    use chrono::Datelike;
    let millis = crate::rxing_result::timestamp_now_millis();
    chrono::DateTime::from_timestamp_millis(millis.min(i64::MAX as u128) as i64)
        .map_or(2000, |now| now.year().max(0) as u32)
}

fn country_code(wmi: &str) -> Option<&'static str> {
    let c1 = wmi.chars().next()?;
    let c2 = wmi.chars().nth(1)?;
    match c1 {
        '1' | '4' | '5' => Some("US"),
        '2' => Some("CA"),
        '3' if ('A'..='W').contains(&c2) => Some("MX"),
        '9' if (('A'..='E').contains(&c2) || ('3'..='9').contains(&c2)) => Some("BR"),
        'J' if ('A'..='T').contains(&c2) => Some("JP"),
        'K' if ('L'..='R').contains(&c2) => Some("KR"),
        'L' => Some("CN"),
        'M' if ('A'..='E').contains(&c2) => Some("IN"),
        'S' if ('A'..='M').contains(&c2) => Some("GB"),
        'S' if ('N'..='T').contains(&c2) => Some("DE"),
        'V' if ('F'..='R').contains(&c2) => Some("FR"),
        'V' if ('S'..='W').contains(&c2) => Some("ES"),
        'W' => Some("DE"),
        'X' if (c2 == '0' || ('3'..='9').contains(&c2)) => Some("RU"),
        'Z' if ('A'..='R').contains(&c2) => Some("IT"),
        _ => None,
    }
}

#[cfg(test)]
mod model_year_tests {
    use super::{country_code, model_year};

    #[test]
    fn country_codes_are_iso_3166() {
        assert_eq!(country_code("KMH"), Some("KR"));
        assert_eq!(country_code("SAJ"), Some("GB"));
        assert_eq!(country_code("WVW"), Some("DE"));
    }

    #[test]
    fn north_american_vins_use_the_seventh_character() {
        // A digit in position 7 means 1980 to 2009, a letter 2010 to 2039.
        assert_eq!(model_year('K', '1', '9', 2026), Some(1989));
        assert_eq!(model_year('M', '5', 'E', 2026), Some(2021));
        assert_eq!(model_year('A', '1', 'A', 2026), Some(2010));
        assert_eq!(model_year('A', '1', '0', 2026), Some(1980));
        assert_eq!(model_year('9', '3', 'B', 2026), Some(2039));
    }

    #[test]
    fn other_vins_take_the_latest_year_up_to_next_year() {
        assert_eq!(model_year('T', 'W', '1', 2026), Some(2026));
        assert_eq!(model_year('V', 'W', '1', 2026), Some(2027));
        assert_eq!(model_year('W', 'W', '1', 2026), Some(1998));
        assert_eq!(model_year('T', 'W', '1', 2020), Some(1996));
        assert_eq!(model_year('1', 'L', 'C', 2026), Some(2001));
    }

    #[test]
    fn invalid_year_codes_are_rejected() {
        for code in ['I', 'O', 'Q', 'U', 'Z', '0', '_'] {
            assert_eq!(model_year(code, '1', '9', 2026), None);
        }
    }
}
