/*
 * Copyright 2022 ZXing authors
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

// package com.google.zxing.common;

// import com.google.zxing.FormatException;

// import java.nio.charset.Charset;
// import java.nio.charset.StandardCharsets;

use std::{
    collections::HashSet,
    fmt::{self},
};

use crate::DecodeHints;

use super::{CharacterSet, Eci, string_utils};

/**
 * Class that converts a sequence of ECIs and bytes into a string
 *
 * @author Alex Geller
 */
#[derive(Default, PartialEq, Eq, Debug, Clone)]
pub struct ECIStringBuilder {
    pub has_eci: bool,
    eci_result: Option<String>,
    bytes: Vec<u8>,
    pub(crate) eci_positions: Vec<(Eci, usize, usize)>, // (Eci, start, end)
    pub symbology: SymbologyIdentifier,
    eci_list: HashSet<Eci>,
    character_set_hint: Option<String>,
    positions_before_eci: Vec<(Eci, usize, usize)>, // (Eci, start, end) before the first ECI
}

impl ECIStringBuilder {
    pub fn with_capacity(initial_capacity: usize) -> Self {
        Self {
            eci_result: None,
            bytes: Vec::with_capacity(initial_capacity),
            eci_positions: Vec::default(),
            has_eci: false,
            symbology: SymbologyIdentifier::default(),
            eci_list: HashSet::default(),
            character_set_hint: None,
            positions_before_eci: Vec::default(),
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /**
     * Appends {@code value} as a byte value
     *
     * @param value character whose lowest byte is to be appended
     */
    pub fn append_char(&mut self, value: char) {
        self.eci_result = None;
        self.bytes.push(value as u8);
    }

    /**
     * Appends {@code value} as a byte value
     *
     * @param value byte to append
     */
    pub fn append_byte(&mut self, value: u8) {
        self.eci_result = None;
        self.bytes.push(value)
    }

    pub fn append_bytes(&mut self, value: &[u8]) {
        self.eci_result = None;
        self.bytes.extend_from_slice(value)
    }

    /**
     * Appends the characters in {@code value} as bytes values
     *
     * @param value string to append
     */
    pub fn append_string(&mut self, value: &str) {
        if !value.is_ascii() {
            self.append_eci(Eci::UTF8);
        }
        self.eci_result = None;
        self.bytes.extend_from_slice(value.as_bytes());
    }

    /**
     * Append the string repesentation of {@code value} (short for {@code append(String.valueOf(value))})
     *
     * @param value int to append as a string
     */
    pub fn append(&mut self, value: i32) {
        self.append_string(&format!("{value}"));
    }

    /**
     * Appends ECI value to output.
     *
     * @param value ECI value to append, as an int
     * @throws FormatException on invalid ECI value
     */
    pub fn append_eci(&mut self, eci: Eci) {
        self.eci_result = None;

        if !self.has_eci && eci != Eci::ISO8859_1 {
            self.has_eci = true;
        }

        if self.has_eci {
            if let Some(last) = self.eci_positions.last_mut() {
                last.2 = self.bytes.len()
            }

            self.eci_positions.push((eci, self.bytes.len(), 0));

            self.eci_list.insert(eci);

            if self.eci_list.len() == 1 && (self.eci_list.contains(&Eci::Unknown)) {
                self.has_eci = false;
                self.eci_positions.clear();
            }
        }
    }

    /// Sets the character set name (as in `DecodeHints::CharacterSet`) that byte segments
    /// without an ECI are decoded with, instead of guessing it.
    #[cfg(feature = "qrcode")]
    pub(crate) fn set_character_set_hint(&mut self, character_set: Option<String>) {
        self.eci_result = None;
        self.character_set_hint = character_set;
    }

    /// Change the current encoding characterset, finding an eci to do so
    pub fn switch_encoding(&mut self, charset: CharacterSet, is_eci: bool) {
        //self.append_eci(Eci::from(charset))
        if is_eci && !self.has_eci {
            // Keep the segments before the first ECI: their byte data takes the CharacterSet hint
            if let Some(last) = self.eci_positions.last_mut() {
                last.2 = self.bytes.len()
            }
            self.positions_before_eci = std::mem::take(&mut self.eci_positions);
        }
        if is_eci || !self.has_eci
        //{self.eci_positions.push_back({eci, Size(bytes)});}
        {
            // self.append_eci(Eci::from(charset))
            if let Some(last) = self.eci_positions.last_mut() {
                last.2 = self.bytes.len()
            }

            self.eci_positions
                .push((Eci::from(charset), self.bytes.len(), 0));
        }

        self.has_eci |= is_eci;
    }

    /// Finishes encoding anything in the buffer using the current ECI and resets.
    ///
    /// This function can panic
    pub fn encodeCurrentBytesIfAny(&self) -> String {
        let mut encoded_string = String::with_capacity(self.bytes.len());
        // First encode the first set
        let (_eci, end, _) =
            *self
                .eci_positions
                .first()
                .unwrap_or(&(Eci::ISO8859_1, self.bytes.len(), 0));

        encoded_string.push_str(&self.encode_before_first_eci(end));

        if end == self.bytes.len() {
            return encoded_string;
        }

        // If there are more sets, encode each of them in turn
        for (eci, eci_start, eci_end) in &self.eci_positions {
            // let (_,end) = *self.eci_positions.first().unwrap_or(&(*eci, self.bytes.len()));
            let end = if *eci_end == 0 {
                self.bytes.len()
            } else {
                *eci_end
            };
            encoded_string.push_str(
                &self
                    .encode_segment(&self.bytes[*eci_start..end], *eci)
                    .unwrap_or_default(),
            );
        }

        // Return the result
        encoded_string
    }

    /// Encodes the bytes before the first ECI as ISO-8859-1, except byte segments, which take the
    /// CharacterSet hint if it names a known character set.
    fn encode_before_first_eci(&self, end: usize) -> String {
        let hint = self
            .character_set_hint
            .as_deref()
            .and_then(CharacterSet::get_character_set_by_name);
        let mut encoded_string = String::with_capacity(end);
        let mut start = 0;
        if let Some(hint) = hint {
            for &(eci, segment_start, segment_end) in &self.positions_before_eci {
                if eci != Eci::Unknown || segment_start >= segment_end || segment_end > end {
                    continue;
                }
                encoded_string.push_str(
                    &self
                        .encode_segment(&self.bytes[start..segment_start], Eci::ISO8859_1)
                        .unwrap_or_default(),
                );
                let segment = &self.bytes[segment_start..segment_end];
                match hint.decode(segment) {
                    Ok(text) => encoded_string.push_str(&text),
                    Err(_) => encoded_string.extend(segment.iter().map(|&b| char::from(b))),
                }
                start = segment_end;
            }
        }
        encoded_string.push_str(
            &self
                .encode_segment(&self.bytes[start..end], Eci::ISO8859_1)
                .unwrap_or_default(),
        );
        encoded_string
    }

    fn encode_segment(&self, bytes: &[u8], eci: Eci) -> Option<String> {
        let mut not_encoded_yet = true;
        let mut encoded_string = String::with_capacity(bytes.len());
        if ![Eci::Binary, Eci::Unknown].contains(&eci) {
            if bytes.is_empty() {
                return None;
            }
            // Bytes that do not decode (malformed, or a character set this build has no tables
            // for) fall through to the raw-byte fallback below rather than being dropped.
            if let Ok(decoded) = CharacterSet::from(eci).decode(bytes) {
                encoded_string.push_str(&decoded);
                not_encoded_yet = false;
            }
        } else if eci == Eci::Unknown {
            /*  // This probably should never be used, it's here just in case I don't understand what's
                // going on.
            let cs = CharacterSet::from(Eci::ISO8859_1);
            if let Ok(enc_str) = cs.decode(bytes) {
                encoded_string.push_str(&enc_str);
                    not_encoded_yet = false;
            }

            else */
            // The hint covers byte segments without an ECI. Under an ECI rxing does not know
            // (has_eci), and for a name rxing does not know, guess as before.
            let hints = DecodeHints {
                CharacterSet: self.character_set_hint.clone().filter(|_| !self.has_eci),
                ..Default::default()
            };
            if let Some(found_encoding) = string_utils::guessCharset(bytes, &hints)
                .or_else(|| string_utils::guessCharset(bytes, &DecodeHints::default()))
                && let Ok(found_encoded_str) = found_encoding.decode(bytes)
            {
                encoded_string.push_str(&found_encoded_str);
                not_encoded_yet = false;
            }
        }

        if not_encoded_yet {
            for byte in bytes {
                encoded_string.push(char::from(*byte))
            }
        }

        if encoded_string.is_empty() {
            None
        } else {
            Some(encoded_string)
        }
    }

    /**
     * Appends the characters from {@code value} (unlike all other append methods of this class who append bytes)
     *
     * @param value characters to append
     */
    pub fn appendCharacters(&mut self, value: &str) {
        self.append_string(value);
    }

    /**
     * Short for {@code toString().length()} (if possible, use {@link #isEmpty()} instead)
     *
     * @return length of string representation in characters
     */
    pub fn len(&mut self) -> usize {
        self.bytes.len()
    }

    /// Reserve an additional number of bytes for storage
    pub fn reserve(&mut self, additional: usize) {
        self.bytes.reserve(additional);
    }

    /**
     * @return true iff nothing has been appended
     */
    pub fn is_empty(&mut self) -> bool {
        self.bytes.is_empty()
    }

    pub fn build_result(mut self) -> Self {
        self.eci_result = Some(self.encodeCurrentBytesIfAny());

        self
    }

    // pub fn list_ecis(&self) -> HashSet<Eci> {
    //     let mut hs = HashSet::new();
    //     self.eci_positions.iter().for_each(|pos| {
    //         hs.insert(pos.0);
    //     });
    //     hs
    // }
}

impl fmt::Display for ECIStringBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(res) = &self.eci_result {
            write!(f, "{res}")
        } else {
            write!(f, "{}", self.encodeCurrentBytesIfAny())
        }
    }
}

impl std::ops::AddAssign<u8> for ECIStringBuilder {
    fn add_assign(&mut self, rhs: u8) {
        self.append_byte(rhs)
    }
}

impl std::ops::AddAssign<String> for ECIStringBuilder {
    fn add_assign(&mut self, rhs: String) {
        self.append_string(&rhs)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ContentType {
    Text,
    Binary,
    Mixed,
    GS1,
    ISO15434,
    UnknownECI,
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum AIFlag {
    None,
    GS1,
    AIM,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct SymbologyIdentifier {
    //char code = 0, modifier = 0, eciModifierOffset = 0;
    pub code: u8,
    pub modifier: u8,
    pub eciModifierOffset: u8,
    pub aiFlag: AIFlag,
    // AIFlag aiFlag = AIFlag::None;

    // std::string toString(bool hasECI = false) const
    // {
    // 	return code ? ']' + std::string(1, code) + static_cast<char>(modifier + eciModifierOffset * hasECI) : std::string();
    // }
}

impl Default for SymbologyIdentifier {
    fn default() -> Self {
        Self {
            code: 0,
            modifier: 0,
            eciModifierOffset: 0,
            aiFlag: AIFlag::None,
        }
    }
}

impl std::io::Write for ECIStringBuilder {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if buf.len() == 1 {
            self.append_byte(buf[0]);
        } else {
            self.append_bytes(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segment_that_does_not_decode_is_kept_as_latin_1() {
        let mut b = ECIStringBuilder::with_capacity(16);
        b.append_bytes(b"before ");
        b.append_eci(Eci::UTF8);
        b.append_bytes(b"a\xFFb");
        b.append_eci(Eci::ISO8859_1);
        b.append_bytes(b" after");
        assert_eq!(b.to_string(), "before a\u{FF}b after");
    }
}
