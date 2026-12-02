/*
 * Copyright 2007 ZXing authors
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

//! Abstract class representing the result of decoding a barcode, as more than
//! a String -- as some type of structured data. This might be a subclass which represents
//! a URL, or an e-mail address. `parseRXingResult(RXingResult)` will turn a raw
//! decoded string into the most appropriate type of structured representation.
//!
//! Thanks to Jeff Griffin for proposing rewrite of these classes that relies less
//! on exception-based mechanisms during parsing.
//!
//! Author: Sean Owen

// package com.google.zxing.client.result;

// import com.google.zxing.RXingResult;

// import java.io.UnsupportedEncodingException;
// import java.net.URLDecoder;
// import java.util.ArrayList;
// import java.util.HashMap;
// import java.util.List;
// import java.util.Map;
// import java.util.regex.Pattern;

use std::collections::HashMap;

use urlencoding::decode;

use crate::{RXingResult, common::Result, exceptions::Exceptions};

use super::{
    AddressBookAUResultParser, AddressBookDoCoMoResultParser, BizcardResultParser,
    BookmarkDoCoMoResultParser, EmailAddressResultParser, EmailDoCoMoResultParser,
    ExpandedProductResultParser, GeoResultParser, ISBNResultParser, ParsedClientResult,
    SMSMMSResultParser, SMSTOMMSTOResultParser, SMTPResultParser, TelResultParser,
    TextParsedRXingResult, URIResultParser, URLTOResultParser, VCardResultParser,
    VEventResultParser, VINResultParser, WifiResultParser,
};

#[cfg(feature = "oned")]
use super::ProductResultParser;

// pub trait RXingResultParser {
//     // const PARSERS: [&'static str; 20] = [
//     //     "BookmarkDoCoMoRXingResultParser",
//     //     "AddressBookDoCoMoRXingResultParser",
//     //     "EmailDoCoMoRXingResultParser",
//     //     "AddressBookAURXingResultParser",
//     //     "VCardRXingResultParser",
//     //     "BizcardRXingResultParser",
//     //     "VEventRXingResultParser",
//     //     "EmailAddressRXingResultParser",
//     //     "SMTPRXingResultParser",
//     //     "TelRXingResultParser",
//     //     "SMSMMSRXingResultParser",
//     //     "SMSTOMMSTORXingResultParser",
//     //     "GeoRXingResultParser",
//     //     "WifiRXingResultParser",
//     //     "URLTORXingResultParser",
//     //     "URIRXingResultParser",
//     //     "ISBNRXingResultParser",
//     //     "ProductRXingResultParser",
//     //     "ExpandedProductRXingResultParser",
//     //     "VINRXingResultParser",
//     // ];

//     /**
//      * Attempts to parse the raw {@link RXingResult}'s contents as a particular type
//      * of information (email, URL, etc.) and return a {@link ParsedRXingResult} encapsulating
//      * the result of parsing.
//      *
//      * @param theRXingResult the raw {@link RXingResult} to parse
//      * @return {@link ParsedRXingResult} encapsulating the parsing result
//      */
//     fn parse(&self, theRXingResult: &RXingResult) -> Option<ParsedClientResult>;
// }

/// A parser for [`parse_result_with_parsers`]: returns `Some` for text it recognizes, otherwise
/// `None`.
pub type ParserFunction = dyn Fn(&RXingResult) -> Option<ParsedClientResult>;

const AMPERSAND: &str = "&";
const EQUALS: &str = "=";
const BYTE_ORDER_MARK: &str = "\u{feff}";

// const EMPTY_STR_ARRAY: &'static str = "";

/// Returns the result's text without a leading byte order mark.
pub fn getMassagedText(result: &RXingResult) -> String {
    result
        .getText()
        .trim_start_matches(BYTE_ORDER_MARK)
        .to_owned()
    // if text.starts_with(BYTE_ORDER_MARK) {
    //     text = &text[1..];
    // }
    // text.to_owned()
}

/// Tries each of `parsers` in turn and returns the first result. If none matches, falls back to
/// [`parseRXingResult`].
pub fn parse_result_with_parsers(
    the_rxing_result: &RXingResult,
    parsers: &[&ParserFunction],
) -> ParsedClientResult {
    for parser in parsers {
        let result = parser(the_rxing_result);
        if let Some(res) = result {
            return res;
        }
    }
    parseRXingResult(the_rxing_result)
}

/// Runs `parser` alone on the result.
pub fn parse_result_with_parser<F: Fn(&RXingResult) -> Option<ParsedClientResult>>(
    the_rxing_result: &RXingResult,
    parser: F,
) -> Option<ParsedClientResult> {
    parser(the_rxing_result)
}

/// Parses a decoded barcode's text into structured data.
///
/// Recognizes, in this order: `MEBKM:` bookmarks, `MECARD:` contacts, `MATMSG:` emails, KDDI AU
/// address books, vCards, `BIZCARD:` contacts, iCalendar events, email addresses and `mailto:`,
/// `smtp:`, `tel:`, `sms:`/`mms:`, `smsto:`/`mmsto:`, `geo:` and `WIFI:` strings, `URLTO:` and
/// other URIs, ISBNs, UPC/EAN product codes, RSS Expanded product data, and VINs. Anything else
/// becomes [`ParsedClientResult::TextResult`]. Some parsers also check the barcode format, such as
/// ISBNs, which must come from an EAN-13 barcode.
pub fn parseRXingResult(the_rxing_result: &RXingResult) -> ParsedClientResult {
    let PARSERS: &[&ParserFunction] = &[
        &BookmarkDoCoMoResultParser::parse,
        &AddressBookDoCoMoResultParser::parse,
        &EmailDoCoMoResultParser::parse,
        &AddressBookAUResultParser::parse,
        &VCardResultParser::parse,
        &BizcardResultParser::parse,
        &VEventResultParser::parse,
        &EmailAddressResultParser::parse,
        &SMTPResultParser::parse,
        &TelResultParser::parse,
        &SMSMMSResultParser::parse,
        &SMSTOMMSTOResultParser::parse,
        &GeoResultParser::parse,
        &WifiResultParser::parse,
        &URLTOResultParser::parse,
        &URIResultParser::parse,
        &ISBNResultParser::parse,
        #[cfg(feature = "oned")]
        &ProductResultParser::parse,
        &ExpandedProductResultParser::parse,
        &VINResultParser::parse,
    ];

    for parser in PARSERS {
        let result = parser(the_rxing_result);
        if let Some(res) = result {
            return res;
        }
    }
    //   ParsedRXingResult result = parser.parse(theRXingResult);
    //   if (result != null) {
    //     return result;
    //   }
    // }

    ParsedClientResult::TextResult(TextParsedRXingResult::new(
        the_rxing_result.getText().to_owned(),
        String::default(),
    ))
}

/// Appends `value` to `result` on a new line, unless `value` is empty.
pub fn maybe_append_string(value: &str, result: &mut String) {
    if !value.is_empty() {
        if !result.is_empty() {
            result.push('\n');
        }
        result.push_str(value);
    }
}

/// Appends each non-empty string of `value` to `result`, one per line.
pub fn maybe_append_multiple(value: &[String], result: &mut String) {
    for s in value {
        // for (String s : value) {
        if !s.is_empty() {
            if !result.is_empty() {
                result.push('\n');
            }
            result.push_str(s);
        }
    }
}

/// Wraps a single value in a one-element `Vec`.
#[inline(always)]
pub fn maybeWrap(value: Option<String>) -> Option<Vec<String>> {
    value.map(|v| vec![v])
}

/// Removes backslash escapes: each `\\x` becomes `x`.
pub fn unescapeBackslash(escaped: &str) -> String {
    let Some(backslash) = escaped.find('\\') else {
        return escaped.to_owned();
    };
    let mut unescaped = String::with_capacity(escaped.len());
    unescaped.push_str(&escaped[..backslash]);
    let mut nextIsEscaped = false;
    for c in escaped[backslash..].chars() {
        if nextIsEscaped || c != '\\' {
            unescaped.push(c);
            nextIsEscaped = false;
        } else {
            nextIsEscaped = true;
        }
    }

    unescaped
}

/// Returns the value of a hexadecimal digit, or `None` if `c` is not one.
#[inline(always)]
pub fn parseHexDigit(c: char) -> Option<u32> {
    c.to_digit(16)
}

/// Returns `true` if `value` is exactly `length` ASCII digits.
#[inline(always)]
pub fn isStringOfDigits(value: &str, length: usize) -> bool {
    !value.is_empty()
        && length > 0
        && value.len() == length
        && value.bytes().all(|b| b.is_ascii_digit())
}

/// Returns `true` if the `length` bytes of `value` starting at `offset` are all ASCII digits.
pub fn isSubstringOfDigits(value: &str, offset: usize, length: usize) -> bool {
    if value.is_empty() || length == 0 {
        return false;
    }
    let Some(max) = offset.checked_add(length) else {
        return false;
    };
    let Some(sub) = value.get(offset..max) else {
        return false;
    };
    sub.len() == length && sub.bytes().all(|b| b.is_ascii_digit())
}

/// Parses the query of a URI (`?a=1&b=2`) into a map, URL-decoding the values. Returns `None` if
/// there is no `?`.
pub fn parseNameValuePairs(uri: &str) -> Option<HashMap<String, String>> {
    let paramStart = uri.find('?')?;
    let mut result = HashMap::with_capacity(3);

    let sub_str = &uri[paramStart + 1..];
    for keyValue in sub_str.split(AMPERSAND) {
        appendKeyValue(keyValue, &mut result);
    }
    Some(result)
}

/// Adds one `key=value` pair to `result`, URL-decoding the value. Ignores text without `=`.
pub fn appendKeyValue(keyValue: &str, result: &mut HashMap<String, String>) {
    if let Some((key, value)) = keyValue.split_once(EQUALS) {
        let p_value = urlDecode(value).unwrap_or_default();
        result.insert(key.to_owned(), p_value);
    }
}

/// Decodes `%`-escapes in `encoded`. Returns `Exceptions::ILLEGAL_STATE` if the result is not
/// valid UTF-8.
pub fn urlDecode(encoded: &str) -> Result<String> {
    if let Ok(decoded) = decode(encoded) {
        Ok(decoded.to_string())
    } else {
        Err(Exceptions::illegal_state_with(
            "UnsupportedEncodingException",
        ))
    }
}

/// Finds every field in `rawText` that starts with `prefix` and ends at an unescaped `endChar`,
/// removing backslash escapes and, with `trim`, surrounding whitespace. Empty values are skipped.
/// Returns `None` if there are none.
pub fn matchPrefixedField(
    prefix: &str,
    rawText: &str,
    endChar: char,
    trim: bool,
) -> Option<Vec<String>> {
    let mut matches = Vec::new();
    let mut i = 0;
    let max = rawText.len();
    let end_char_len = endChar.len_utf8();
    while i < max {
        i = if let Some(loc) = rawText[i..].find(prefix) {
            loc + i
        } else {
            break;
        };
        i += prefix.len(); // Skip past this prefix we found to start
        let start = i; // Found the start of a match here
        let mut more = true;
        while more {
            if let Some(next_index) = rawText[i..].find(endChar) {
                i += next_index;
            } else {
                // No terminating end character? uh, done. Set i such that loop terminates and break
                i = max;
                more = false;
                continue;
            }

            if !countPrecedingBackslashes(rawText, i).is_multiple_of(2) {
                // semicolon was escaped (odd count of preceding backslashes) so continue
                i += end_char_len;
            } else {
                // found a match
                let mut element = unescapeBackslash(&rawText[start..i]);
                if trim {
                    element = element.trim().to_owned();
                }
                if !element.is_empty() {
                    matches.push(element);
                }
                i += end_char_len;
                more = false;
            }
        }
    }
    if matches.is_empty() {
        return None;
    }

    Some(matches)
}

/// Counts the backslashes immediately before byte offset `pos` in `s`.
pub fn countPrecedingBackslashes(s: &str, pos: usize) -> u32 {
    let end = pos.min(s.len());
    s.as_bytes()[..end]
        .iter()
        .rev()
        .take_while(|&&b| b == b'\\')
        .count() as u32
}

/// Like [`matchPrefixedField`], returning only the first match.
pub fn matchSinglePrefixedField(
    prefix: &str,
    rawText: &str,
    endChar: char,
    trim: bool,
) -> Option<String> {
    let matches = matchPrefixedField(prefix, rawText, endChar, trim);
    matches.map(|m| m[0].clone())
    // return matches == null ? null : matches[0];
}

/// Finds every DoCoMo-style field (`PREFIX:value;`) with the given prefix, trimmed.
pub fn match_docomo_prefixed_field(prefix: &str, raw_text: &str) -> Option<Vec<String>> {
    matchPrefixedField(prefix, raw_text, ';', true)
}

/// Finds the first DoCoMo-style field (`PREFIX:value;`) with the given prefix.
pub fn match_single_docomo_prefixed_field(
    prefix: &str,
    raw_text: &str,
    trim: bool,
) -> Option<String> {
    matchSinglePrefixedField(prefix, raw_text, ';', trim)
}

#[cfg(test)]
mod tests {
    use crate::{
        RXingResult,
        client::result::{
            OtherParsedResult, ParsedClientResult, ParsedRXingResult, TextParsedRXingResult,
        },
    };

    use super::parse_result_with_parser;

    #[test]
    fn test_single_parser() {
        let result: RXingResult = RXingResult::new(
            "text",
            vec![12, 23, 54, 23],
            Vec::new(),
            crate::BarcodeFormat::EAN_13,
        );
        let p_res = parse_result_with_parser(&result, |_| {
            Some(ParsedClientResult::TextResult(TextParsedRXingResult::new(
                String::from("parsed with parser"),
                String::from("en/us"),
            )))
        })
        .unwrap();
        assert_eq!(p_res.to_string(), "parsed with parser");
    }

    #[test]
    fn test_other_parser() {
        let result: RXingResult = RXingResult::new(
            "text",
            vec![12, 23, 54, 23],
            Vec::new(),
            crate::BarcodeFormat::EAN_13,
        );
        let p_res = parse_result_with_parser(&result, |v| {
            Some(ParsedClientResult::Other(OtherParsedResult::new(
                v.getRawBytes().to_vec(),
            )))
        })
        .unwrap();

        assert_eq!(p_res.getDisplayRXingResult(), "[12, 23, 54, 23]");

        if let ParsedClientResult::Other(opr) = p_res {
            if let Some(d) = opr.get_data().downcast_ref::<Vec<u8>>() {
                assert_eq!(d, result.getRawBytes());
            } else {
                dbg!(opr.get_data().downcast_ref::<Vec<u8>>());
                panic!("did not get vec<u8>");
            }
        } else {
            panic!("did not get ParsedClientResult::Other");
        }
    }

    #[test]
    fn test_client_parser_utf8_and_edge_cases() {
        // Send + Sync bound on ParsedClientResult / OtherParsedResult
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ParsedClientResult>();

        // UTF-8 in matchPrefixedField & unescapeBackslash
        assert_eq!(super::unescapeBackslash("héllo\\;world"), "héllo;world");
        assert_eq!(
            super::matchPrefixedField("S:", "S:café\\;bar;P:pw;", ';', false),
            Some(vec!["café;bar".to_string()])
        );
        assert!(super::isStringOfDigits("12345", 5));
        assert!(!super::isStringOfDigits("1234a", 5));
        assert!(!super::isStringOfDigits("12345", 4));

        // appendKeyValue preserves '=' in value
        let pairs = super::parseNameValuePairs("sms:123?body=a=b=c&subject=hi").unwrap();
        assert_eq!(pairs.get("body").map(String::as_str), Some("a=b=c"));

        // VCard UTF-8 quoted-printable, '=' in N, metadata on NOTE, and no trailing newline
        let vcard = RXingResult::new(
            "BEGIN:VCARD\r\nN:a=b;c\r\nNOTE;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:café=21\r\nTITLE:CEO",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::QR_CODE,
        );
        let parsed = super::parseRXingResult(&vcard);
        if let ParsedClientResult::AddressBookResult(ab) = parsed {
            assert_eq!(ab.getNames(), &vec!["c a=b".to_string()]);
            assert_eq!(ab.getNote(), "café!");
            assert_eq!(ab.getTitle(), "CEO");
        } else {
            panic!("expected AddressBookResult, got {parsed:?}");
        }

        // VEvent ATTENDEE with parameters and duration overflow safety
        let vevent = RXingResult::new(
            "BEGIN:VEVENT\r\nDTSTART:20200101T000000Z\r\nATTENDEE;CN=Bob:mailto:bob@example.org\r\nEND:VEVENT",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::QR_CODE,
        );
        if let ParsedClientResult::CalendarEventResult(ev) = super::parseRXingResult(&vevent) {
            assert_eq!(ev.getAttendees(), &vec!["bob@example.org".to_string()]);
            assert_eq!(ev, ev); // reflexive Eq even when lat/lon are NaN
        } else {
            panic!("expected CalendarEventResult");
        }
        let vevent_overflow = RXingResult::new(
            "BEGIN:VEVENT\r\nDTSTART:20200101T000000Z\r\nDURATION:P99999999999999W\r\nEND:VEVENT",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::QR_CODE,
        );
        assert_eq!(
            super::parseRXingResult(&vevent_overflow).getType(),
            crate::client::result::ParsedRXingResultType::Text
        );

        // ExpandedProduct unclosed '(' and multi-byte UTF-8 must not panic
        let bad_ep = RXingResult::new(
            "(01",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::RSS_EXPANDED,
        );
        assert_eq!(
            super::parseRXingResult(&bad_ep).getType(),
            crate::client::result::ParsedRXingResultType::Text
        );
        let utf8_ep = RXingResult::new(
            "(3930)€1234",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::RSS_EXPANDED,
        );
        let _ = super::parseRXingResult(&utf8_ep);

        // SMS with 3 recipients and mixed vias, plus SMSTO without bogus ;via=
        let sms = RXingResult::new(
            "sms:+111;via=999,+222,+333",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::QR_CODE,
        );
        if let ParsedClientResult::SMSResult(s) = super::parseRXingResult(&sms) {
            assert_eq!(s.getNumbers(), &vec!["+111", "+222", "+333"]);
            assert_eq!(s.getSMSURI(), "sms:+111;via=999,+222,+333");
        } else {
            panic!("expected SMSResult");
        }
        let smsto = RXingResult::new(
            "smsto:+111:hello",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::QR_CODE,
        );
        if let ParsedClientResult::SMSResult(s) = super::parseRXingResult(&smsto) {
            assert_eq!(s.getSMSURI(), "sms:+111?body=hello");
        } else {
            panic!("expected SMSResult");
        }

        // Geo anchored & preserves query case
        let url_with_geo = RXingResult::new(
            "https://example.com/?q=geo:1,2",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::QR_CODE,
        );
        assert_eq!(
            super::parseRXingResult(&url_with_geo).getType(),
            crate::client::result::ParsedRXingResultType::Uri
        );
        let geo_case = RXingResult::new(
            "GEO:1,2?q=MixedCase",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::QR_CODE,
        );
        if let ParsedClientResult::GeoResult(g) = super::parseRXingResult(&geo_case) {
            assert_eq!(g.getQuery(), "q=MixedCase");
        } else {
            panic!("expected GeoResult");
        }

        // Wifi uppercase H:TRUE
        let wifi = RXingResult::new(
            "WIFI:S:MyNet;T:WPA;P:secret;H:TRUE;;",
            Vec::new(),
            Vec::new(),
            crate::BarcodeFormat::QR_CODE,
        );
        if let ParsedClientResult::WiFiResult(w) = super::parseRXingResult(&wifi) {
            assert!(w.isHidden());
        } else {
            panic!("expected WiFiResult");
        }
    }
}
