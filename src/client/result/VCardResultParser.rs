/*
 * Copyright 2008 ZXing authors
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

use std::convert::TryFrom;

use regex::Regex;

use once_cell::sync::Lazy;

use crate::{RXingResult, common::CharacterSet};

use uriparse::URI;

use super::{AddressBookParsedRXingResult, ParsedClientResult, ResultParser};

static BEGIN_VCARD: Lazy<Regex> = Lazy::new(|| Regex::new("(?i:BEGIN:VCARD)").unwrap());
static VCARD_LIKE_DATE: Lazy<Regex> = Lazy::new(|| Regex::new("\\d{4}-?\\d{2}-?\\d{2}").unwrap());
static CR_LF_SPACE_TAB: Lazy<Regex> = Lazy::new(|| Regex::new("\r\n[ \t]").unwrap());
static NEWLINE_ESCAPE: Lazy<Regex> = Lazy::new(|| Regex::new("\\\\[nN]").unwrap());
static VCARD_ESCAPE: Lazy<Regex> = Lazy::new(|| Regex::new("\\\\([,;\\\\])").unwrap());
static EQUALS: Lazy<Regex> = Lazy::new(|| Regex::new("=").unwrap());
static SEMICOLON_OR_COMMA: Lazy<Regex> = Lazy::new(|| Regex::new("[;,]").unwrap());

const SEMICOLON: &str = ";";
const COMMA: &str = ",";

fn replace_unescaped_semicolons(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b';' && (i == 0 || bytes[i - 1] != b'\\') {
            out.push('\n');
            while i < bytes.len() && bytes[i] == b';' {
                i += 1;
            }
        } else if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/**
 * Parses contact information formatted according to the VCard (2.1) format. This is not a complete
 * implementation but should parse information as commonly encoded in 2D barcodes.
 *
 * @author Sean Owen
 */
pub fn parse(result: &RXingResult) -> Option<ParsedClientResult> {
    // Although we should insist on the raw text ending with "END:VCARD", there's no reason
    // to throw out everything else we parsed just because this was omitted. In fact, Eclair
    // is doing just that, and we can't parse its contacts without this leniency.
    let rawText = ResultParser::getMassagedText(result);

    // let semicolon_comma_regex = Regex::new(SEMICOLON_OR_COMMA).unwrap();

    // let rg = Regex::new(BEGIN_VCARD).unwrap();
    let mtch = BEGIN_VCARD.find(&rawText)?;
    // Matcher m = BEGIN_VCARD.matcher(rawText);
    if mtch.start() != 0 {
        return None;
    }

    let names: Vec<Vec<String>> =
        if let Some(m) = matchVCardPrefixedField("FN", &rawText, true, false) {
            m
        } else {
            // If no display names found, look for regular name fields and format them
            let mut n = matchVCardPrefixedField("N", &rawText, true, false).unwrap_or_default();
            formatNames(&mut n);
            n
        };
    // if names == null {

    // }
    let nicknames = if let Some(nicknameString) =
        matchSingleVCardPrefixedField("NICKNAME", &rawText, true, false)
        && let Some(val) = nicknameString.last()
    {
        val.split(COMMA)
            .map(|x| x.to_owned())
            .collect::<Vec<String>>()
    } else {
        Vec::new()
    };
    let phoneNumbers = matchVCardPrefixedField("TEL", &rawText, true, false);
    let emails = matchVCardPrefixedField("EMAIL", &rawText, true, false);
    let note = matchSingleVCardPrefixedField("NOTE", &rawText, false, false);
    let addresses = matchVCardPrefixedField("ADR", &rawText, true, true);
    let org = matchSingleVCardPrefixedField("ORG", &rawText, true, true);
    let birthday =
        if let Some(bday_array) = matchSingleVCardPrefixedField("BDAY", &rawText, true, false) {
            if bday_array.last().is_some_and(|v| isLikeVCardDate(v)) {
                bday_array
            } else {
                vec![String::default()]
            }
        } else {
            vec![String::default()]
        };
    let title = matchSingleVCardPrefixedField("TITLE", &rawText, true, false);
    let urls = matchVCardPrefixedField("URL", &rawText, true, false);
    let instantMessenger = matchSingleVCardPrefixedField("IMPP", &rawText, true, false);
    let geoString = matchSingleVCardPrefixedField("GEO", &rawText, true, false);
    let geo = if let Some(geo_string) = geoString
        && let Some(val) = geo_string.last()
    {
        SEMICOLON_OR_COMMA
            .split(val)
            .map(|x| x.to_owned())
            .collect()
    } else {
        Vec::new()
    };
    // if geo.len() != 2 {
    //   geo = null;
    // }
    if let Ok(adb) = AddressBookParsedRXingResult::with_details(
        toPrimaryValues(Some(names)),
        nicknames,
        String::default(),
        toPrimaryValues(phoneNumbers.clone()),
        toTypes(phoneNumbers),
        toPrimaryValues(emails.clone()),
        toTypes(emails),
        toPrimaryValue(instantMessenger),
        toPrimaryValue(note),
        toPrimaryValues(addresses.clone()),
        toTypes(addresses),
        toPrimaryValue(org),
        toPrimaryValue(Some(birthday)),
        toPrimaryValue(title),
        toPrimaryValues(urls),
        geo,
    ) {
        Some(ParsedClientResult::AddressBookResult(adb))
    } else {
        None
    }
}

pub fn matchVCardPrefixedField(
    prefix: &str,
    rawText: &str,
    trim: bool,
    parseFieldDivider: bool,
) -> Option<Vec<Vec<String>>> {
    let mut matches: Vec<Vec<String>> = Vec::new();
    let mut i = 0_usize;
    let max = rawText.len();
    let raw_bytes = rawText.as_bytes();

    // At start or after newline, match prefix, followed by optional metadata
    // (led by ;) ultimately ending in colon
    let escaped_prefix = regex::escape(prefix);
    let matcher_primary =
        Regex::new(&format!("(?:^|\\n)(?i:{escaped_prefix})(?:;([^:]*))?:")).ok()?;

    while i < max {
        let cap_text = &rawText[i..];
        let Some(matcher) = matcher_primary.captures(cap_text) else {
            break;
        };
        i += matcher.get(0)?.end(); // group 0 = whole pattern; end(0) is past final colon

        let metadataString = matcher.get(1); // group 1 = metadata substring
        let mut metadata: Vec<String> = Vec::new();
        let mut quotedPrintable = false;
        let mut quotedPrintableCharset = "";
        let mut valueType = "";
        if let Some(mds) = metadataString {
            for metadatum in mds.as_str().split(SEMICOLON) {
                metadata.push(metadatum.to_owned());

                let metadatumTokens = EQUALS.splitn(metadatum, 2).collect::<Vec<&str>>();
                if metadatumTokens.len() > 1 {
                    let key = metadatumTokens[0];
                    let value = metadatumTokens[1];
                    if key.eq_ignore_ascii_case("ENCODING")
                        && value.eq_ignore_ascii_case("QUOTED-PRINTABLE")
                    {
                        quotedPrintable = true;
                    } else if key.eq_ignore_ascii_case("CHARSET") {
                        quotedPrintableCharset = value;
                    } else if key.eq_ignore_ascii_case("VALUE") {
                        valueType = value;
                    }
                }
            }
        }

        let matchStart = i; // Found the start of a match here
        let mut found_newline = false;
        while let Some(pos) = rawText[i..].find('\n') {
            // Really, end in \r\n
            i += pos;
            if i + 1 < max && (raw_bytes[i + 1] == b' ' || raw_bytes[i + 1] == b'\t') {
                i += 2; // Skip \n and continuation whitespace
            } else if quotedPrintable
                && ((i >= 1 && raw_bytes[i - 1] == b'=')
                    || (i >= 2 && raw_bytes[i - 2] == b'='))
            {
                i += 1; // Skip \n
            } else {
                found_newline = true;
                break;
            }
        }

        if !found_newline {
            i = max;
        }

        let mut match_end = i;
        if match_end > matchStart && raw_bytes[match_end - 1] == b'\r' {
            match_end -= 1; // Back up over \r, which really should be there
        }

        if match_end > matchStart {
            let mut element = rawText[matchStart..match_end].to_owned();
            if trim {
                element = element.trim().to_owned();
            }

            if quotedPrintable {
                element = decodeQuotedPrintable(&element, quotedPrintableCharset);
                if parseFieldDivider {
                    element = replace_unescaped_semicolons(&element).trim().to_owned();
                }
            } else {
                if parseFieldDivider {
                    element = replace_unescaped_semicolons(&element).trim().to_owned();
                }
                element = CR_LF_SPACE_TAB
                    .replace_all(&element, "")
                    .into_owned();
                element = NEWLINE_ESCAPE
                    .replace_all(&element, "\n")
                    .into_owned();
                element = VCARD_ESCAPE.replace_all(&element, "$1").into_owned();
            }
            // Only handle VALUE=uri specially
            if valueType.eq_ignore_ascii_case("uri")
                && let Ok(uri) = URI::try_from(element.as_str())
            {
                // Don't actually support dereferencing URIs, but use scheme-specific part not URI
                // as value, to support tel: and mailto:
                element = uri.path().to_string();
            }
            metadata.push(element);
            matches.push(metadata);
        }
    }
    if matches.is_empty() {
        None
    } else {
        Some(matches)
    }
}

fn decodeQuotedPrintable(value: &str, charset: &str) -> String {
    let cached_value: Vec<char> = value.chars().collect();
    let length = cached_value.len();
    let mut result = String::with_capacity(value.len());
    let mut fragmentBuffer: Vec<u8> = Vec::new();
    let mut i = 0;

    while i < length {
        let c = cached_value[i];
        if c == '\r' || c == '\n' {
            i += 1;
            continue;
        }
        if c == '=' && i + 2 < length {
            let nextChar = cached_value[i + 1];
            if nextChar != '\r' && nextChar != '\n' {
                let nextNextChar = cached_value[i + 2];
                if let (Some(firstDigit), Some(secondDigit)) = (
                    ResultParser::parseHexDigit(nextChar),
                    ResultParser::parseHexDigit(nextNextChar),
                ) {
                    fragmentBuffer.push(((firstDigit << 4) + secondDigit) as u8);
                } // else ignore it, assume it was incorrectly encoded
                i += 2;
            }
            i += 1;
            continue;
        }
        maybeAppendFragment(&mut fragmentBuffer, charset, &mut result);
        result.push(c);
        i += 1;
    }
    maybeAppendFragment(&mut fragmentBuffer, charset, &mut result);

    result
}

fn maybeAppendFragment(fragmentBuffer: &mut Vec<u8>, charset: &str, result: &mut String) {
    if !fragmentBuffer.is_empty() {
        let fragmentBytes = fragmentBuffer.clone();
        let fragment;
        if charset.is_empty() {
            fragment = String::from_utf8(fragmentBytes).unwrap_or_else(|_| String::default());
            // fragment = new String(fragmentBytes, StandardCharsets.UTF_8);
        } else if let Some(enc) = CharacterSet::get_character_set_by_name(charset) {
            fragment = if let Ok(encoded_result) = enc.decode(&fragmentBytes) {
                encoded_result
            } else {
                String::from_utf8(fragmentBytes).unwrap_or_else(|_| String::default())
            }
        } else {
            fragment = String::from_utf8(fragmentBytes).unwrap_or_else(|_| String::default())
        }
        fragmentBuffer.clear();
        result.push_str(&fragment);
    }
}

pub fn matchSingleVCardPrefixedField(
    prefix: &str,
    rawText: &str,
    trim: bool,
    parseFieldDivider: bool,
) -> Option<Vec<String>> {
    let values = matchVCardPrefixedField(prefix, rawText, trim, parseFieldDivider)?;
    if values.is_empty() {
        return None;
    }
    Some(values.first()?.clone())
    // return values == null || values.isEmpty() ? null : values.get(0);
}

fn toPrimaryValue(list: Option<Vec<String>>) -> String {
    list.and_then(|mut l| l.pop()).unwrap_or_default()
}

fn toPrimaryValues(lists: Option<Vec<Vec<String>>>) -> Vec<String> {
    let local_lists = lists.unwrap_or_default();
    if local_lists.is_empty() {
        return Vec::new();
    }
    let mut result = Vec::with_capacity(local_lists.len()); // new ArrayList<>(lists.size());
    for list in local_lists {
        // for (List<String> list : lists) {
        let position = if list.len() > 1 { list.len() - 1 } else { 0 };
        if let Some(value) = list.get(position)
            && !value.is_empty()
        {
            result.push(value.clone());
        }
    }

    result
}

fn toTypes(lists: Option<Vec<Vec<String>>>) -> Vec<String> {
    let local_lists = lists.unwrap_or_default();
    if local_lists.is_empty() {
        return Vec::new();
    }
    let mut result = Vec::with_capacity(local_lists.len()); //new ArrayList<>(lists.size());
    for list in local_lists {
        // for (List<String> list : lists) {
        if let Some(value) = list.first()
            && !value.is_empty()
        {
            let mut v_type = String::new();
            let final_value = list.last().unwrap_or(&String::default()).clone();
            if !final_value.is_empty() {
                for i in 0..list.len() - 1 {
                    // for (int i = 1; i < list.size(); i++) {
                    let metadatum = list.get(i).unwrap_or(&String::default()).clone();
                    if let Some(equals) = metadatum.find('=') {
                        if "TYPE" == (metadatum[0..equals]).to_uppercase() {
                            metadatum[equals + 1..].clone_into(&mut v_type);
                            break;
                        }
                    } else {
                        // if (equals < 0) {
                        // take the whole thing as a usable label
                        metadatum.clone_into(&mut v_type);
                        break;
                    }
                }
                result.push(v_type);
            }
        }
    }

    result
}

fn isLikeVCardDate(value: &str) -> bool {
    // let rg = Regex::new(VCARD_LIKE_DATE).unwrap();
    let matches = if let Some(mtch) = VCARD_LIKE_DATE.find(value) {
        mtch.start() == 0 && mtch.end() == value.len()
    } else {
        false
    };

    value.is_empty() || matches
}

/**
 * Formats name fields of the form "Public;John;Q.;Reverend;III" into a form like
 * "Reverend John Q. Public III".
 *
 * @param names name values to format, in place
 */
fn formatNames(names: &mut Vec<Vec<String>>) {
    for list in names {
        let Some(name_slot) = list.last_mut() else {
            continue;
        };
        let name = name_slot.clone();

        let mut components = vec![String::default(); 5];
        let mut start = 0;
        let mut end = 0;
        let mut componentIndex = 0;
        while componentIndex < components.len() - 1 && end < name.len() {
            end = if let Some(pos) = name[start..].find(';') {
                pos + start
            } else {
                break;
            };
            name[start..end].clone_into(&mut components[componentIndex]);
            componentIndex += 1;
            start = end + 1;
        }
        name[start..].clone_into(&mut components[componentIndex]);
        let mut newName = String::with_capacity(100);
        maybeAppendComponent(&components, 3, &mut newName);
        maybeAppendComponent(&components, 1, &mut newName);
        maybeAppendComponent(&components, 2, &mut newName);
        maybeAppendComponent(&components, 0, &mut newName);
        maybeAppendComponent(&components, 4, &mut newName);
        newName.trim().clone_into(name_slot);
    }
}

fn maybeAppendComponent(components: &[String], i: usize, newName: &mut String) {
    if !components[i].is_empty() {
        if !newName.is_empty() {
            newName.push(' ');
        }
        newName.push_str(&components[i]);
    }
}
