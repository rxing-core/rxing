/*
 * Copyright 2021 ZXing authors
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

use std::{fmt, sync::Arc};

use crate::{
    Exceptions,
    common::{CharacterSet, ECIInput, Eci, MinimalECIInput, Result},
};

use super::{SymbolShapeHint, high_level_encoder};

const ISO_8859_1_ENCODER: CharacterSet = CharacterSet::ISO8859_1;

/// Encoder that encodes minimally
///
/// Algorithm:
///  Uses Dijkstra to produce mathematically minimal encodings that are in some cases smaller than
/// the results produced by the algorithm described in annex S in the specification ISO/IEC
/// 16022:200(E). The biggest improvment of this algorithm over that one is the case when the
/// algorithm enters the most inefficient mode, the B256 Mode:: The algorithm from the specification
/// algorithm will exit this mode only if it encounters digits so that arbitrarily inefficient
/// results can be produced if the postfix contains no digits.
///
/// Multi ECI support and ECI switching:
///  For multi language content the algorithm selects the most compact representation using ECI
/// modes. Note that unlike the compaction algorithm used for QR-Codes, this implementation operates
/// in two stages and therfore is not mathematically optimal. In the first stage, the input string
/// is encoded minimally as a stream of ECI character set selectors and bytes encoded in the
/// selected encoding. In this stage the algorithm might for example decide to encode ocurrences of
/// the characters "\u0150\u015C" (O-double-acute, S-circumflex) in UTF-8 by a single ECI or
/// alternatively by multiple ECIs that switch between IS0-8859-2 and ISO-8859-3 (e.g. in the case
/// that the input contains many * characters from ISO-8859-2 (Latin 2) and few from ISO-8859-3
/// (Latin 3)). In a second stage this stream of ECIs and bytes is minimally encoded using the
/// various Data Matrix encoding modes. While both stages encode mathematically minimally it is not
/// ensured that the result is mathematically minimal since the size growth for inserting an ECI in
/// the first stage can only be approximated as the first stage does not know in which mode the ECI
/// will occur in the second stage (may, or may not require an extra latch to ASCII depending on the
/// current mode). The reason for this shortcoming are difficulties in implementing it in a
/// straightforward and readable manner.
///
/// GS1 support
///  FNC1 delimiters can be encoded in the input string by using the FNC1 character specified in the
/// encoding function. When a FNC1 character is specified then a leading FNC1 will be encoded and
/// all ocurrences of delimiter characters while result in FNC1 codewords in the symbol.
///
/// Author: Alex Geller

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Mode {
    Ascii,
    C40,
    Text,
    X12,
    Edf,
    B256,
}

impl Mode {
    pub fn ordinal(&self) -> usize {
        match self {
            Mode::Ascii => 0,
            Mode::C40 => 1,
            Mode::Text => 2,
            Mode::X12 => 3,
            Mode::Edf => 4,
            Mode::B256 => 5,
        }
    }
}

const C40_SHIFT2_CHARS: [char; 27] = [
    '!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/', ':', ';', '<', '=',
    '>', '?', '@', '[', '\\', ']', '^', '_',
];

pub fn isExtendedASCII(ch: char, fnc1: Option<char>) -> bool {
    let is_fnc1 = if let Some(fnc1) = fnc1 {
        ch != fnc1
    } else {
        true
    };
    let code = ch as u32;
    is_fnc1 && (128..=255).contains(&code)
}

#[inline]
fn isInC40Shift1Set(ch: char) -> bool {
    (ch as u32) <= 31
}

fn isInC40Shift2Set(ch: char, fnc1: Option<char>) -> bool {
    for c40Shift2Char in C40_SHIFT2_CHARS {
        // for (char c40Shift2Char : C40_SHIFT2_CHARS) {
        if c40Shift2Char == ch {
            return true;
        }
    }
    if let Some(fnc1) = fnc1 {
        ch == fnc1
    } else {
        false
    }
    // return ch as u8 as i32 == fnc1;
}

fn isInTextShift1Set(ch: char) -> bool {
    isInC40Shift1Set(ch)
}

fn isInTextShift2Set(ch: char, fnc1: Option<char>) -> bool {
    isInC40Shift2Set(ch, fnc1)
}

/// Performs message encoding of a DataMatrix message
///
/// # Arguments
///
/// - `msg`: the message
///
/// Returns the encoded message (the char values range from 0 to 255).
pub fn encodeHighLevel(msg: &str) -> Result<String> {
    encodeHighLevelWithDetails(msg, None, None, SymbolShapeHint::FORCE_NONE)
}

/// Performs message encoding of a DataMatrix message
///
/// # Arguments
///
/// - `msg`: the message
/// - `priorityCharset`: The preferred `Charset`. When the value of the argument is null, the
///   algorithm chooses charsets that leads to a minimal representation. Otherwise the algorithm
///   will use the priority charset to encode any character in the input that can be encoded by
///   it if the charset is among the supported charsets.
/// - `fnc1`: denotes the character in the input that represents the FNC1 character or -1 if
///   this is not a GS1 bar code. If the value is not -1 then a FNC1 is also prepended.
/// - `shape`: requested shape.
///
/// Returns the encoded message (the char values range from 0 to 255).
pub fn encodeHighLevelWithDetails(
    msg: &str,
    priorityCharset: Option<CharacterSet>,
    fnc1: Option<char>,
    shape: SymbolShapeHint,
) -> Result<String> {
    let mut msg = msg;
    let mut macroId = 0;
    if msg.starts_with(high_level_encoder::MACRO_05_HEADER)
        && msg.ends_with(high_level_encoder::MACRO_TRAILER)
    {
        macroId = 5;
        // msg = msg.substring(high_level_encoder::MACRO_05_HEADER.len(), msg.len() - 2);
        // the header and the trailer are ASCII, so their byte lengths are also their character
        // lengths and both slice boundaries fall on character boundaries
        msg = &msg[high_level_encoder::MACRO_05_HEADER.len()
            ..(msg.len() - high_level_encoder::MACRO_TRAILER.len())];
    } else if msg.starts_with(high_level_encoder::MACRO_06_HEADER)
        && msg.ends_with(high_level_encoder::MACRO_TRAILER)
    {
        macroId = 6;
        // msg = msg.substring(high_level_encoder::MACRO_06_HEADER.len(), msg.len() - 2);
        msg = &msg[high_level_encoder::MACRO_06_HEADER.len()
            ..(msg.len() - high_level_encoder::MACRO_TRAILER.len())];
    }
    Ok(ISO_8859_1_ENCODER
        .decode(&encode(msg, priorityCharset, fnc1, shape, macroId)?)
        .expect("should decode"))
    // return new String(encode(msg, priorityCharset, fnc1, shape, macroId), StandardCharsets.ISO_8859_1);
}

/// Encodes input minimally and returns an array of the codewords
///
/// # Arguments
///
/// - `input`: The string to encode
/// - `priorityCharset`: The preferred `Charset`. When the value of the argument is null, the
///   algorithm chooses charsets that leads to a minimal representation. Otherwise the algorithm
///   will use the priority charset to encode any character in the input that can be encoded by
///   it if the charset is among the supported charsets.
/// - `fnc1`: denotes the character in the input that represents the FNC1 character or -1 if
///   this is not a GS1 bar code. If the value is not -1 then a FNC1 is also prepended.
/// - `shape`: requested shape.
/// - `macroId`: Prepends the specified macro function in case that a value of 5 or 6 is
///   specified.
///
/// Returns an array of bytes representing the codewords of a minimal encoding.
fn encode(
    input: &str,
    priorityCharset: Option<CharacterSet>,
    fnc1: Option<char>,
    shape: SymbolShapeHint,
    macroId: i32,
) -> Result<Vec<u8>> {
    Ok(encodeMinimally(Arc::new(Input::new(
        input,
        priorityCharset,
        fnc1,
        shape,
        macroId,
    )))?
    .getBytes()
    .to_vec())
}

fn addEdge(edges: &mut [[Option<Arc<Edge>>; 6]], edge: Arc<Edge>) -> Result<()> {
    let vertexIndex = (edge.fromPosition + edge.characterLength) as usize;
    let end_mode = edge.getEndMode()?.ordinal();
    if edges[vertexIndex][end_mode].is_none()
        || edges[vertexIndex][end_mode]
            .as_ref()
            .ok_or(Exceptions::ILLEGAL_STATE)?
            .cachedTotalSize
            > edge.cachedTotalSize
    {
        edges[vertexIndex][end_mode] = Some(edge);
    }
    Ok(())
}

/// Returns `(num_words, character_length)` in which the string starting at `from` can be encoded
/// in C40 (`C40 == true`) or Text (`C40 == false`) mode. The algorithm stops as soon as a
/// character encoding fills a C40 word completely (three values), or two values at the end of the
/// input (where the third value is filled with 0 / Shift 1).
fn get_number_of_c40_words<const C40: bool>(input: &Input, from: u32) -> Result<(u32, u32)> {
    let mut thirdsCount = 0;
    for i in (from as usize)..input.length() {
        if input.isECI(i as u32)? {
            return Ok((0, 0));
        }
        let ci = input.charAt(i)?;
        let is_native = if C40 {
            high_level_encoder::isNativeC40(ci)
        } else {
            high_level_encoder::isNativeText(ci)
        };
        if is_native {
            thirdsCount += 1; //native
        } else if !isExtendedASCII(ci, input.getFNC1Character()) {
            thirdsCount += 2; //shift
        } else {
            let asciiValue = ci as u8;
            let shifted_native = asciiValue >= 128
                && if C40 {
                    high_level_encoder::isNativeC40((asciiValue - 128) as char)
                } else {
                    high_level_encoder::isNativeText((asciiValue - 128) as char)
                };
            if shifted_native {
                thirdsCount += 3; // shift, Upper shift
            } else {
                thirdsCount += 4; // shift, Upper shift, shift
            }
        }

        if thirdsCount % 3 == 0 || ((thirdsCount - 2) % 3 == 0 && i + 1 == input.length()) {
            let char_len = i as u32 - from + 1;
            return Ok((((thirdsCount as f64) / 3.0).ceil() as u32, char_len));
        }
    }

    Ok((0, 0))
}

fn addEdges(
    input: Arc<Input>,
    edges: &mut [[Option<Arc<Edge>>; 6]],
    from: u32,
    previous: Option<Arc<Edge>>,
) -> Result<()> {
    if input.isECI(from)? {
        addEdge(
            edges,
            Arc::new(Edge::new(input, Mode::Ascii, from, 1, previous)?),
        )?;
        return Ok(());
    }

    let ch = input.charAt(from as usize)?;
    if previous.is_none() || previous.as_ref().unwrap().getEndMode()? != Mode::Edf {
        //not possible to unlatch a full EDF edge to something
        //else
        if high_level_encoder::isDigit(ch)
            && input.haveNCharacters(from as usize, 2)?
            && high_level_encoder::isDigit(input.charAt(from as usize + 1)?)
        {
            // two digits ASCII encoded
            addEdge(
                edges,
                Arc::new(Edge::new(
                    input.clone(),
                    Mode::Ascii,
                    from,
                    2,
                    previous.clone(),
                )?),
            )?;
        } else {
            // one ASCII encoded character or an extended character via Upper Shift
            addEdge(
                edges,
                Arc::new(Edge::new(
                    input.clone(),
                    Mode::Ascii,
                    from,
                    1,
                    previous.clone(),
                )?),
            )?;
        }

        let (c40_words, c40_len) = get_number_of_c40_words::<true>(&input, from)?;
        if c40_words > 0 {
            addEdge(
                edges,
                Arc::new(Edge::new(
                    input.clone(),
                    Mode::C40,
                    from,
                    c40_len,
                    previous.clone(),
                )?),
            )?;
        }
        let (text_words, text_len) = get_number_of_c40_words::<false>(&input, from)?;
        if text_words > 0 {
            addEdge(
                edges,
                Arc::new(Edge::new(
                    input.clone(),
                    Mode::Text,
                    from,
                    text_len,
                    previous.clone(),
                )?),
            )?;
        }

        if input.haveNCharacters(from as usize, 3)?
            && high_level_encoder::isNativeX12(input.charAt(from as usize)?)
            && high_level_encoder::isNativeX12(input.charAt(from as usize + 1)?)
            && high_level_encoder::isNativeX12(input.charAt(from as usize + 2)?)
        {
            addEdge(
                edges,
                Arc::new(Edge::new(
                    input.clone(),
                    Mode::X12,
                    from,
                    3,
                    previous.clone(),
                )?),
            )?;
        }

        addEdge(
            edges,
            Arc::new(Edge::new(
                input.clone(),
                Mode::B256,
                from,
                1,
                previous.clone(),
            )?),
        )?;
    }

    //We create 4 EDF edges,  with 1, 2 3 or 4 characters length. The fourth normally doesn't have a latch to ASCII
    //unless it is 2 characters away from the end of the input.
    let mut i: u32 = 0;
    while i < 3 {
        // for (i = 0; i < 3; i++) {
        let pos = from + i;
        if input.haveNCharacters(pos as usize, 1)?
            && high_level_encoder::isNativeEDIFACT(input.charAt(pos as usize)?)
        {
            addEdge(
                edges,
                Arc::new(Edge::new(
                    input.clone(),
                    Mode::Edf,
                    from,
                    i + 1,
                    previous.clone(),
                )?),
            )?;
        } else {
            break;
        }
        i += 1;
    }
    if i == 3
        && input.haveNCharacters(from as usize, 4)?
        && high_level_encoder::isNativeEDIFACT(input.charAt(from as usize + 3)?)
    {
        addEdge(
            edges,
            Arc::new(Edge::new(input, Mode::Edf, from, 4, previous)?),
        )?;
    }
    Ok(())
}

fn encodeMinimally(input: Arc<Input>) -> Result<RXingResult> {
    // @SuppressWarnings("checkstyle:lineLength")
    /* The minimal encoding is computed by Dijkstra. The acyclic graph is modeled as follows:
     * A vertex represents a combination of a position in the input and an encoding mode where position 0
     * denotes the position left of the first character, 1 the position left of the second character and so on.
     * Likewise the end vertices are located after the last character at position input.length().
     * For any position there might be up to six vertices, one for each of the encoding types ASCII, C40, TEXT, X12,
     * EDF and B256.
     *
     * As an example consider the input string "ABC123" then at position 0 there is only one vertex with the default
     * ASCII encodation. At position 3 there might be vertices for the types ASCII, C40, X12, EDF and B256.
     *
     * An edge leading to such a vertex encodes one or more of the characters left of the position that the vertex
     * represents. It encodes the characters in the encoding mode of the vertex that it ends on. In other words,
     * all edges leading to a particular vertex encode the same characters (the length of the suffix can vary) using the same
     * encoding Mode::
     * As an example consider the input string "ABC123" and the vertex (4,EDF). Possible edges leading to this vertex
     * are:
     *   (0,ASCII)  --EDF(ABC1)--> (4,EDF)
     *   (1,ASCII)  --EDF(BC1)-->  (4,EDF)
     *   (1,B256)   --EDF(BC1)-->  (4,EDF)
     *   (1,EDF)    --EDF(BC1)-->  (4,EDF)
     *   (2,ASCII)  --EDF(C1)-->   (4,EDF)
     *   (2,B256)   --EDF(C1)-->   (4,EDF)
     *   (2,EDF)    --EDF(C1)-->   (4,EDF)
     *   (3,ASCII)  --EDF(1)-->    (4,EDF)
     *   (3,B256)   --EDF(1)-->    (4,EDF)
     *   (3,EDF)    --EDF(1)-->    (4,EDF)
     *   (3,C40)    --EDF(1)-->    (4,EDF)
     *   (3,X12)    --EDF(1)-->    (4,EDF)
     *
     * The edges leading to a vertex are stored in such a way that there is a fast way to enumerate the edges ending
     * on a particular vertex.
     *
     * The algorithm processes the vertices in order of their position thereby performing the following:
     *
     * For every vertex at position i the algorithm enumerates the edges ending on the vertex and removes all but the
     * shortest from that list.
     * Then it processes the vertices for the position i+1. If i+1 == input.length() then the algorithm ends
     * and chooses the the edge with the smallest size from any of the edges leading to vertices at this position.
     * Otherwise the algorithm computes all possible outgoing edges for the vertices at the position i+1
     *
     * Examples:
     * The process is illustrated by showing the graph (edges) after each iteration from left to right over the input:
     * An edge is drawn as follows "(" + fromVertex + ") -- " + encodingMode + "(" + encodedInput + ") (" +
     * accumulatedSize + ") --> (" + toVertex + ")"
     *
     * Example 1 encoding the string "ABCDEFG":
     *
     *
     * Situation after adding edges to the start vertex (0,ASCII)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII)
     * (0,ASCII) B256(A) (3) --> (1,B256)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF)
     * (0,ASCII) C40(ABC) (3) --> (3,C40)
     * (0,ASCII) TEXT(ABC) (5) --> (3,TEXT)
     * (0,ASCII) X12(ABC) (3) --> (3,X12)
     * (0,ASCII) EDF(ABC) (4) --> (3,EDF)
     * (0,ASCII) EDF(ABCD) (4) --> (4,EDF)
     *
     * Situation after adding edges to vertices at position 1
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII)
     * (0,ASCII) B256(A) (3) --> (1,B256)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF)
     * (0,ASCII) C40(ABC) (3) --> (3,C40)
     * (0,ASCII) TEXT(ABC) (5) --> (3,TEXT)
     * (0,ASCII) X12(ABC) (3) --> (3,X12)
     * (0,ASCII) EDF(ABC) (4) --> (3,EDF)
     * (0,ASCII) EDF(ABCD) (4) --> (4,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) B256(B) (4) --> (2,B256)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) EDF(BC) (5) --> (3,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) C40(BCD) (4) --> (4,C40)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) TEXT(BCD) (6) --> (4,TEXT)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) X12(BCD) (4) --> (4,X12)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) EDF(BCD) (5) --> (4,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) EDF(BCDE) (5) --> (5,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) ASCII(B) (4) --> (2,ASCII)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256)
     * (0,ASCII) B256(A) (3) --> (1,B256) EDF(BC) (6) --> (3,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) C40(BCD) (5) --> (4,C40)
     * (0,ASCII) B256(A) (3) --> (1,B256) TEXT(BCD) (7) --> (4,TEXT)
     * (0,ASCII) B256(A) (3) --> (1,B256) X12(BCD) (5) --> (4,X12)
     * (0,ASCII) B256(A) (3) --> (1,B256) EDF(BCD) (6) --> (4,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) EDF(BCDE) (6) --> (5,EDF)
     *
     * Edge "(1,ASCII) ASCII(B) (2) --> (2,ASCII)" is minimal for the vertex (2,ASCII) so that edge "(1,B256) ASCII(B) (4) --> (2,ASCII)" is removed.
     * Edge "(1,B256) B256(B) (3) --> (2,B256)" is minimal for the vertext (2,B256) so that the edge "(1,ASCII) B256(B) (4) --> (2,B256)" is removed.
     *
     * Situation after adding edges to vertices at position 2
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII)
     * (0,ASCII) B256(A) (3) --> (1,B256)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF)
     * (0,ASCII) C40(ABC) (3) --> (3,C40)
     * (0,ASCII) TEXT(ABC) (5) --> (3,TEXT)
     * (0,ASCII) X12(ABC) (3) --> (3,X12)
     * (0,ASCII) EDF(ABC) (4) --> (3,EDF)
     * (0,ASCII) EDF(ABCD) (4) --> (4,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) EDF(BC) (5) --> (3,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) C40(BCD) (4) --> (4,C40)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) TEXT(BCD) (6) --> (4,TEXT)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) X12(BCD) (4) --> (4,X12)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) EDF(BCD) (5) --> (4,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) EDF(BCDE) (5) --> (5,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256)
     * (0,ASCII) B256(A) (3) --> (1,B256) EDF(BC) (6) --> (3,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) C40(BCD) (5) --> (4,C40)
     * (0,ASCII) B256(A) (3) --> (1,B256) TEXT(BCD) (7) --> (4,TEXT)
     * (0,ASCII) B256(A) (3) --> (1,B256) X12(BCD) (5) --> (4,X12)
     * (0,ASCII) B256(A) (3) --> (1,B256) EDF(BCD) (6) --> (4,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) EDF(BCDE) (6) --> (5,EDF)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF) ASCII(C) (5) --> (3,ASCII)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF) B256(C) (6) --> (3,B256)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF) EDF(CD) (7) --> (4,EDF)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF) C40(CDE) (6) --> (5,C40)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF) TEXT(CDE) (8) --> (5,TEXT)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF) X12(CDE) (6) --> (5,X12)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF) EDF(CDE) (7) --> (5,EDF)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF) EDF(CDEF) (7) --> (6,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) B256(C) (5) --> (3,B256)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) EDF(CD) (6) --> (4,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) C40(CDE) (5) --> (5,C40)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) TEXT(CDE) (7) --> (5,TEXT)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) X12(CDE) (5) --> (5,X12)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) EDF(CDE) (6) --> (5,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) EDF(CDEF) (6) --> (6,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) ASCII(C) (4) --> (3,ASCII)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) B256(C) (4) --> (3,B256)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) EDF(CD) (6) --> (4,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) C40(CDE) (5) --> (5,C40)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) TEXT(CDE) (7) --> (5,TEXT)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) X12(CDE) (5) --> (5,X12)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) EDF(CDE) (6) --> (5,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) EDF(CDEF) (6) --> (6,EDF)
     *
     * Edge "(2,ASCII) ASCII(C) (3) --> (3,ASCII)" is minimal for the vertex (3,ASCII) so that edges "(2,EDF) ASCII(C) (5) --> (3,ASCII)"
     * and "(2,B256) ASCII(C) (4) --> (3,ASCII)" can be removed.
     * Edge "(0,ASCII) EDF(ABC) (4) --> (3,EDF)" is minimal for the vertex (3,EDF) so that edges "(1,ASCII) EDF(BC) (5) --> (3,EDF)"
     * and "(1,B256) EDF(BC) (6) --> (3,EDF)" can be removed.
     * Edge "(2,B256) B256(C) (4) --> (3,B256)" is minimal for the vertex (3,B256) so that edges "(2,ASCII) B256(C) (5) --> (3,B256)"
     * and "(2,EDF) B256(C) (6) --> (3,B256)" can be removed.
     *
     * This continues for vertices 3 thru 7
     *
     * Situation after adding edges to vertices at position 7
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII)
     * (0,ASCII) B256(A) (3) --> (1,B256)
     * (0,ASCII) EDF(AB) (4) --> (2,EDF)
     * (0,ASCII) C40(ABC) (3) --> (3,C40)
     * (0,ASCII) TEXT(ABC) (5) --> (3,TEXT)
     * (0,ASCII) X12(ABC) (3) --> (3,X12)
     * (0,ASCII) EDF(ABC) (4) --> (3,EDF)
     * (0,ASCII) EDF(ABCD) (4) --> (4,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) C40(BCD) (4) --> (4,C40)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) TEXT(BCD) (6) --> (4,TEXT)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) X12(BCD) (4) --> (4,X12)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) EDF(BCDE) (5) --> (5,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256)
     * (0,ASCII) C40(ABC) (3) --> (3,C40) C40(DEF) (5) --> (6,C40)
     * (0,ASCII) X12(ABC) (3) --> (3,X12) X12(DEF) (5) --> (6,X12)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) C40(CDE) (5) --> (5,C40)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) TEXT(CDE) (7) --> (5,TEXT)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) X12(CDE) (5) --> (5,X12)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) EDF(CDEF) (6) --> (6,EDF)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) C40(BCD) (4) --> (4,C40) C40(EFG) (6) --> (7,C40)    //Solution 1
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) X12(BCD) (4) --> (4,X12) X12(EFG) (6) --> (7,X12)    //Solution 2
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) B256(C) (4) --> (3,B256)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII) ASCII(D) (4) --> (4,ASCII)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII) TEXT(DEF) (8) --> (6,TEXT)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII) EDF(DEFG) (7) --> (7,EDF)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) B256(C) (4) --> (3,B256) B256(D) (5) --> (4,B256)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII) ASCII(D) (4) --> (4,ASCII) ASCII(E) (5) --> (5,ASCII)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII) ASCII(D) (4) --> (4,ASCII) TEXT(EFG) (9) --> (7,TEXT)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) B256(C) (4) --> (3,B256) B256(D) (5) --> (4,B256) B256(E) (6) --> (5,B256)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII) ASCII(D) (4) --> (4,ASCII) ASCII(E) (5) --> (5,ASCII) ASCII(F) (6) --> (6,ASCII)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) B256(C) (4) --> (3,B256) B256(D) (5) --> (4,B256) B256(E) (6) --> (5,B256) B256(F) (7) --> (6,B256)
     * (0,ASCII) ASCII(A) (1) --> (1,ASCII) ASCII(B) (2) --> (2,ASCII) ASCII(C) (3) --> (3,ASCII) ASCII(D) (4) --> (4,ASCII) ASCII(E) (5) --> (5,ASCII) ASCII(F) (6) --> (6,ASCII) ASCII(G) (7) --> (7,ASCII)
     * (0,ASCII) B256(A) (3) --> (1,B256) B256(B) (3) --> (2,B256) B256(C) (4) --> (3,B256) B256(D) (5) --> (4,B256) B256(E) (6) --> (5,B256) B256(F) (7) --> (6,B256) B256(G) (8) --> (7,B256)
     *
     * Hence a minimal encoding of "ABCDEFG" is either ASCII(A),C40(BCDEFG) or ASCII(A), X12(BCDEFG) with a size of 5 bytes.
     */

    let inputLength = input.length();

    // Array that represents vertices. There is a vertex for every character and Mode::
    // The last dimension in the array below encodes the 6 modes ASCII, C40, TEXT, X12, EDF and B256
    let mut edges: Vec<[Option<Arc<Edge>>; 6]> = vec![[const { None }; 6]; inputLength + 1];
    addEdges(input.clone(), &mut edges, 0, None)?;

    for i in 1..=inputLength {
        for j in 0..6 {
            if edges[i][j].is_some() && i < inputLength {
                let edge = edges[i][j].clone();
                addEdges(input.clone(), &mut edges, i as u32, edge)?;
            }
        }
        //optimize memory by removing edges that have been passed.
        edges[i - 1].fill(None);
    }

    let mut minimalJ: i32 = -1;
    let mut minimalSize = i32::MAX;
    for (j, maybe_edge) in edges[inputLength].iter().enumerate() {
        if let Some(edge) = maybe_edge {
            let size = if (1..=3).contains(&j) {
                edge.cachedTotalSize + 1
            } else {
                edge.cachedTotalSize
            }; //C40, TEXT and X12 need an
            // extra unlatch at the end
            if (size as i32) < minimalSize {
                minimalSize = size as i32;
                minimalJ = j as i32;
            }
        }
    }

    if minimalJ < 0 {
        return Err(Exceptions::illegal_state_with(format!(
            "Internal error: failed to encode \"{input}\""
        )));
    }
    RXingResult::new(edges[inputLength][minimalJ as usize].clone())
}

const ALL_CODEWORD_CAPACITIES: [u32; 28] = [
    3, 5, 8, 10, 12, 16, 18, 22, 30, 32, 36, 44, 49, 62, 86, 114, 144, 174, 204, 280, 368, 456,
    576, 696, 816, 1050, 1304, 1558,
];
const SQUARE_CODEWORD_CAPACITIES: [u32; 24] = [
    3, 5, 8, 12, 18, 22, 30, 36, 44, 62, 86, 114, 144, 174, 204, 280, 368, 456, 576, 696, 816,
    1050, 1304, 1558,
];
const RECTANGULAR_CODEWORD_CAPACITIES: [u32; 6] = [5, 10, 16, 22, 32, 49];

struct Edge {
    input: Arc<Input>,
    mode: Mode, //the mode at the start of this edge.
    fromPosition: u32,
    characterLength: u32,
    previous: Option<Arc<Edge>>,
    cachedTotalSize: u32,
}
impl Edge {
    fn new(
        input: Arc<Input>,
        mode: Mode,
        fromPosition: u32,
        characterLength: u32,
        previous: Option<Arc<Edge>>,
    ) -> Result<Self> {
        if fromPosition + characterLength > input.length() as u32 {
            return Err(Exceptions::FORMAT);
        }

        let mut size = if let Some(previous) = previous.clone() {
            previous.cachedTotalSize
        } else if input.getFNC1Character().is_some() {
            1
        } else {
            0
        };

        let previousMode = Self::getPreviousMode(previous.clone())?;

        /*
         * Switching modes
         * ASCII -> C40: latch 230
         * ASCII -> TEXT: latch 239
         * ASCII -> X12: latch 238
         * ASCII -> EDF: latch 240
         * ASCII -> B256: latch 231
         * C40 -> ASCII: word(c1,c2,c3), 254
         * TEXT -> ASCII: word(c1,c2,c3), 254
         * X12 -> ASCII: word(c1,c2,c3), 254
         * EDIFACT -> ASCII: Unlatch character,0,0,0 or c1,Unlatch character,0,0 or c1,c2,Unlatch character,0 or
         * c1,c2,c3,Unlatch character
         * B256 -> ASCII: without latch after n bytes
         */
        match mode {
            Mode::Ascii => {
                size += 1;
                if input.isECI(fromPosition)?
                    || isExtendedASCII(
                        input.charAt(fromPosition as usize)?,
                        input.getFNC1Character(),
                    )
                {
                    size += 1;
                }
                if previousMode == Mode::C40
                    || previousMode == Mode::Text
                    || previousMode == Mode::X12
                {
                    size += 1; // unlatch 254 to ASCII
                }
            }
            Mode::B256 => {
                size += 1;
                if previousMode != Mode::B256 || Self::getB256Size(mode, previous.clone()) == 250 {
                    size += 1; //byte count
                }
                // } else if Self::getB256Size(mode, previous.clone()) == 250 {
                //     size += 1; //extra byte count
                // }
                if previousMode == Mode::Ascii {
                    size += 1; //latch to B256
                } else if previousMode == Mode::C40
                    || previousMode == Mode::Text
                    || previousMode == Mode::X12
                {
                    size += 2; //unlatch to ASCII, latch to B256
                }
            }
            Mode::C40 | Mode::Text | Mode::X12 => {
                if mode == Mode::X12 {
                    size += 2;
                } else if mode == Mode::C40 {
                    size += get_number_of_c40_words::<true>(&input, fromPosition)?.0 * 2;
                } else {
                    size += get_number_of_c40_words::<false>(&input, fromPosition)?.0 * 2;
                }

                if previousMode == Mode::Ascii || previousMode == Mode::B256 {
                    size += 1; //additional byte for latch from ASCII to this mode
                } else if previousMode != mode
                    && (previousMode == Mode::C40
                        || previousMode == Mode::Text
                        || previousMode == Mode::X12)
                {
                    size += 2; //unlatch 254 to ASCII followed by latch to this mode
                }
            }
            Mode::Edf => {
                size += 3;
                if previousMode == Mode::Ascii || previousMode == Mode::B256 {
                    size += 1; //additional byte for latch from ASCII to this mode
                } else if previousMode == Mode::C40
                    || previousMode == Mode::Text
                    || previousMode == Mode::X12
                {
                    size += 2; //unlatch 254 to ASCII followed by latch to this mode
                }
            }
        }
        Ok(Self {
            input,
            mode,
            fromPosition,
            characterLength,
            previous,
            cachedTotalSize: size,
        })
        // cachedTotalSize = size;
    }

    // does not count beyond 250
    pub fn getB256Size(mode: Mode, previous: Option<Arc<Edge>>) -> u32 {
        if mode != Mode::B256 {
            return 0;
        }
        let mut cnt = 1;
        let mut current = previous;
        while current.is_some() && current.as_ref().unwrap().mode == Mode::B256 && cnt <= 250 {
            cnt += 1;
            current.clone_from(&current.clone().as_ref().unwrap().previous);
        }
        // let cnt = 0;
        // Edge current = this;
        // while (current != null && current.mode == Mode::B256 && cnt <= 250) {
        //   cnt+=1;
        //   current = current.previous;
        // }
        cnt
    }

    pub fn getPreviousStartMode(previous: Option<Arc<Edge>>) -> Mode {
        if let Some(prev) = previous {
            prev.mode
        } else {
            Mode::Ascii
        }
        // if previous.is_none() { Mode::ASCII} else {previous.as_ref().unwrap().mode}
    }

    pub fn getPreviousMode(previous: Option<Arc<Edge>>) -> Result<Mode> {
        if let Some(prev) = previous {
            prev.getEndMode()
        } else {
            Ok(Mode::Ascii)
        }
        // return  previous == null ? Mode::ASCII : previous.getEndMode();
    }

    /// Returns `Mode::ASCII` in case that:
    /// - Mode is EDIFACT and characterLength is less than 4 or the remaining characters can be
    ///   encoded in at most 2 ASCII bytes.
    /// - Mode is C40, TEXT or X12 and the remaining characters can be encoded in at most 1 ASCII
    ///   byte.
    ///
    /// Returns mode in all other cases.
    pub fn getEndMode(&self) -> Result<Mode> {
        let mode = self.mode;
        if mode == Mode::Edf {
            if self.characterLength < 4 {
                return Ok(Mode::Ascii);
            }
            let lastASCII = Self::getLastASCII(self)?; // see 5.2.8.2 EDIFACT encodation Rules
            if lastASCII > 0
                && self.getCodewordsRemaining(self.cachedTotalSize + lastASCII) <= 2 - lastASCII
            {
                return Ok(Mode::Ascii);
            }
        }
        if mode == Mode::C40 || mode == Mode::Text || mode == Mode::X12 {
            // see 5.2.5.2 C40 encodation rules and 5.2.7.2 ANSI X12 encodation rules
            if self.fromPosition + self.characterLength >= self.input.length() as u32
                && self.getCodewordsRemaining(self.cachedTotalSize) == 0
            {
                return Ok(Mode::Ascii);
            }
            let lastASCII = Self::getLastASCII(self)?;
            if lastASCII == 1 && self.getCodewordsRemaining(self.cachedTotalSize + 1) == 0 {
                return Ok(Mode::Ascii);
            }
        }

        Ok(mode)
    }

    pub fn getMode(&self) -> Mode {
        self.mode
    }

    /// Peeks ahead and returns 1 if the postfix consists of exactly two digits, 2 if the postfix
    /// consists of exactly two consecutive digits and a non extended character or of 4 digits.
    /// Returns 0 in any other case
    pub fn getLastASCII(&self) -> Result<u32> {
        let length = self.input.length() as u32;
        let from = self.fromPosition + self.characterLength;
        if length - from > 4 || from >= length {
            return Ok(0);
        }
        if length - from == 1 {
            if isExtendedASCII(
                self.input.charAt(from as usize)?,
                self.input.getFNC1Character(),
            ) {
                return Ok(0);
            }
            return Ok(1);
        }
        if length - from == 2 {
            if isExtendedASCII(
                self.input.charAt(from as usize)?,
                self.input.getFNC1Character(),
            ) || isExtendedASCII(
                self.input.charAt(from as usize + 1)?,
                self.input.getFNC1Character(),
            ) {
                return Ok(0);
            }
            if high_level_encoder::isDigit(self.input.charAt(from as usize)?)
                && high_level_encoder::isDigit(self.input.charAt(from as usize + 1)?)
            {
                return Ok(1);
            }
            return Ok(2);
        }
        if length - from == 3 {
            if high_level_encoder::isDigit(self.input.charAt(from as usize)?)
                && high_level_encoder::isDigit(self.input.charAt(from as usize + 1)?)
                && !isExtendedASCII(
                    self.input.charAt(from as usize + 2)?,
                    self.input.getFNC1Character(),
                )
            {
                return Ok(2);
            }
            if high_level_encoder::isDigit(self.input.charAt(from as usize + 1)?)
                && high_level_encoder::isDigit(self.input.charAt(from as usize + 2)?)
                && !isExtendedASCII(
                    self.input.charAt(from as usize)?,
                    self.input.getFNC1Character(),
                )
            {
                return Ok(2);
            }
            return Ok(0);
        }
        if high_level_encoder::isDigit(self.input.charAt(from as usize)?)
            && high_level_encoder::isDigit(self.input.charAt(from as usize + 1)?)
            && high_level_encoder::isDigit(self.input.charAt(from as usize + 2)?)
            && high_level_encoder::isDigit(self.input.charAt(from as usize + 3)?)
        {
            return Ok(2);
        }

        Ok(0)
    }

    /// Returns the capacity in codewords of the smallest symbol that has enough capacity to fit the
    /// given minimal number of codewords.
    pub fn getMinSymbolSize(&self, minimum: u32) -> u32 {
        match self.input.getShapeHint() {
            SymbolShapeHint::FORCE_SQUARE => {
                for capacity in SQUARE_CODEWORD_CAPACITIES {
                    // for (int capacity : squareCodewordCapacities) {
                    if capacity >= minimum {
                        return capacity;
                    }
                }
            }
            SymbolShapeHint::FORCE_RECTANGLE => {
                for capacity in RECTANGULAR_CODEWORD_CAPACITIES {
                    // for (int capacity : rectangularCodewordCapacities) {
                    if capacity >= minimum {
                        return capacity;
                    }
                }
            }
            _ => {}
        }
        for capacity in ALL_CODEWORD_CAPACITIES {
            // for (int capacity : allCodewordCapacities) {
            if capacity >= minimum {
                return capacity;
            }
        }

        ALL_CODEWORD_CAPACITIES[ALL_CODEWORD_CAPACITIES.len() - 1]
    }

    /// Returns the remaining capacity in codewords of the smallest symbol that has enough capacity
    /// to fit the given minimal number of codewords.
    pub fn getCodewordsRemaining(&self, minimum: u32) -> u32 {
        Self::getMinSymbolSize(self, minimum).saturating_sub(minimum)
    }

    pub fn setC40Word(bytes: &mut [u8], offset: u32, c1: u32, c2: u32, c3: u32) {
        let val16 = (1600 * (c1 & 0xff)) + (40 * (c2 & 0xff)) + (c3 & 0xff) + 1;
        bytes[offset as usize] = (val16 / 256) as u8;
        bytes[offset as usize + 1] = (val16 % 256) as u8;
    }

    fn getX12Value(c: char) -> u32 {
        let c = c as u32;
        if c == 13 {
            0
        } else if c == 42 {
            1
        } else if c == 62 {
            2
        } else if c == 32 {
            3
        } else if (48..=57).contains(&c) {
            c - 44
        } else if (65..=90).contains(&c) {
            c - 51
        } else {
            c
        }
    }

    fn get_x12_word(&self) -> Result<[u8; 2]> {
        debug_assert_eq!(self.characterLength, 3);
        let mut result = [0u8; 2];
        let base = self.fromPosition as usize;
        Self::setC40Word(
            &mut result,
            0,
            Self::getX12Value(self.input.charAt(base)?),
            Self::getX12Value(self.input.charAt(base + 1)?),
            Self::getX12Value(self.input.charAt(base + 2)?),
        );
        Ok(result)
    }

    fn get_shift_value<const C40: bool>(c: char, fnc1: Option<char>) -> u32 {
        let in_shift1 = if C40 {
            isInC40Shift1Set(c)
        } else {
            isInTextShift1Set(c)
        };
        if in_shift1 {
            0
        } else {
            let in_shift2 = if C40 {
                isInC40Shift2Set(c, fnc1)
            } else {
                isInTextShift2Set(c, fnc1)
            };
            if in_shift2 { 1 } else { 2 }
        }
    }

    fn get_c40_value<const C40: bool>(setIndex: u32, c: char, fnc1: Option<char>) -> u32 {
        if let Some(fnc1_char) = fnc1
            && c == fnc1_char
        {
            assert!(setIndex == 2);
            return 27;
        }
        if C40 {
            let c = c as u32;
            if c <= 31 {
                c
            } else if c == 32 {
                3
            } else if c <= 47 {
                c - 33
            } else if c <= 57 {
                c - 44
            } else if c <= 64 {
                c - 43
            } else if c <= 90 {
                c - 51
            } else if c <= 95 {
                c - 69
            } else if c <= 127 {
                c - 96
            } else {
                c
            }
        } else {
            let c = c as u32;
            if c == 0 {
                0
            } else if setIndex == 0 && c <= 3 {
                c - 1
            } else if
            //is this a bug in the spec?
            setIndex == 1 && c <= 31 {
                c
            } else if c == 32 {
                3
            } else if (33..=47).contains(&c) {
                c - 33
            } else if (48..=57).contains(&c) {
                c - 44
            } else if (58..=64).contains(&c) {
                c - 43
            } else if (65..=90).contains(&c) {
                c - 64
            } else if (91..=95).contains(&c) {
                c - 69
            } else if c == 96 {
                0
            } else if (97..=122).contains(&c) {
                c - 83
            } else if (123..=127).contains(&c) {
                c - 96
            } else {
                c
            }
        }
    }

    fn get_c40_words<const C40: bool>(&self, fnc1: Option<char>) -> Result<Vec<u8>> {
        let mut c40Values: Vec<u8> = Vec::new();
        let fromPosition = self.fromPosition as usize;
        for i in 0..self.characterLength as usize {
            let ci = self.input.charAt(fromPosition + i)?;
            let is_native = if C40 {
                high_level_encoder::isNativeC40(ci)
            } else {
                high_level_encoder::isNativeText(ci)
            };
            if is_native {
                c40Values.push(Self::get_c40_value::<C40>(0, ci, fnc1) as u8);
            } else if !isExtendedASCII(ci, fnc1) {
                let shiftValue = Self::get_shift_value::<C40>(ci, fnc1);
                c40Values.push(shiftValue as u8); //Shift[123]
                c40Values.push(Self::get_c40_value::<C40>(shiftValue, ci, fnc1) as u8);
            } else {
                let asciiValue = (ci as u8 - 128) as char;
                let shifted_native = if C40 {
                    high_level_encoder::isNativeC40(asciiValue)
                } else {
                    high_level_encoder::isNativeText(asciiValue)
                };
                if shifted_native {
                    c40Values.push(1); //Shift 2
                    c40Values.push(30); //Upper Shift
                    c40Values.push(Self::get_c40_value::<C40>(0, asciiValue, fnc1) as u8);
                } else {
                    c40Values.push(1); //Shift 2
                    c40Values.push(30); //Upper Shift
                    let shiftValue = Self::get_shift_value::<C40>(asciiValue, fnc1);
                    c40Values.push(shiftValue as u8); // Shift[123]
                    c40Values.push(Self::get_c40_value::<C40>(shiftValue, asciiValue, fnc1) as u8);
                }
            }
        }

        if !c40Values.len().is_multiple_of(3) {
            assert!(
                (c40Values.len() - 2).is_multiple_of(3)
                    && fromPosition + self.characterLength as usize == self.input.length()
            );
            c40Values.push(0); // pad with 0 (Shift 1)
        }

        let mut result = vec![0u8; c40Values.len() / 3 * 2];
        let mut byteIndex = 0;
        let mut i = 0;
        while i < c40Values.len() {
            Self::setC40Word(
                &mut result,
                byteIndex,
                c40Values[i] as u32,
                c40Values[i + 1] as u32,
                c40Values[i + 2] as u32,
            );
            byteIndex += 2;

            i += 3;
        }

        Ok(result)
    }

    fn get_edf_bytes(&self) -> Result<[u8; 3]> {
        debug_assert!((1..=4).contains(&self.characterLength));
        let mut pos = self.fromPosition as usize;
        let endPos = (self.fromPosition as usize + self.characterLength as usize - 1)
            .min(self.input.length() - 1);
        let mut edfValues = [0u32; 4];
        for edfValue in &mut edfValues {
            if pos <= endPos {
                *edfValue = self.input.charAt(pos)? as u32 & 0x3f;
                pos += 1;
            } else {
                *edfValue = if pos == endPos + 1 { 0x1f } else { 0 };
            }
        }
        let val24 =
            (edfValues[0] << 18) | (edfValues[1] << 12) | (edfValues[2] << 6) | edfValues[3];
        Ok([
            ((val24 >> 16) & 0xff) as u8,
            ((val24 >> 8) & 0xff) as u8,
            (val24 & 0xff) as u8,
        ])
    }

    fn get_latch_bytes(&self) -> Result<SmallBytes<2>> {
        let prev_mode = Self::getPreviousMode(self.previous.clone())?;
        match prev_mode {
            Mode::Ascii | Mode::B256 => {
                //after B256 ends (via length) we are back to ASCII
                match self.mode {
                    Mode::B256 => return Ok(SmallBytes::from_1(231)),
                    Mode::C40 => return Ok(SmallBytes::from_1(230)),
                    Mode::Text => return Ok(SmallBytes::from_1(239)),
                    Mode::X12 => return Ok(SmallBytes::from_1(238)),
                    Mode::Edf => return Ok(SmallBytes::from_1(240)),
                    _ => {}
                }
            }
            Mode::C40 | Mode::Text | Mode::X12 if self.mode != prev_mode => match self.mode {
                Mode::Ascii => return Ok(SmallBytes::from_1(254)),
                Mode::B256 => return Ok(SmallBytes::from_2(254, 231)),
                Mode::C40 => return Ok(SmallBytes::from_2(254, 230)),
                Mode::Text => return Ok(SmallBytes::from_2(254, 239)),
                Mode::X12 => return Ok(SmallBytes::from_2(254, 238)),
                Mode::Edf => return Ok(SmallBytes::from_2(254, 240)),
            },
            Mode::C40 | Mode::Text | Mode::X12 => {}
            Mode::Edf => assert!(self.mode == Mode::Edf), //The rightmost EDIFACT edge always contains an unlatch character
        }

        Ok(SmallBytes::empty())
    }

    // Important: The function does not emit the length bytes (one or two) in case of B256 encoding
    fn prepend_data_bytes(&self, into: &mut Vec<u8>) -> Result<usize> {
        match self.mode {
            Mode::Ascii => {
                if self.input.isECI(self.fromPosition)? {
                    let bytes = [
                        241u8,
                        (self.input.getECIValue(self.fromPosition as usize)? as u32 + 1) as u8,
                    ];
                    Ok(RXingResult::prepend(&bytes, into))
                } else if isExtendedASCII(
                    self.input.charAt(self.fromPosition as usize)?,
                    self.input.getFNC1Character(),
                ) {
                    let bytes = [
                        235u8,
                        (self.input.charAt(self.fromPosition as usize)? as u32 - 127) as u8,
                    ];
                    Ok(RXingResult::prepend(&bytes, into))
                } else if self.characterLength == 2 {
                    let byte =
                        ((self.input.charAt(self.fromPosition as usize)? as u32 - b'0' as u32) * 10
                            + self.input.charAt(self.fromPosition as usize + 1)? as u32
                            - b'0' as u32
                            + 130) as u8;
                    Ok(RXingResult::prepend(&[byte], into))
                } else if self.input.isFNC1(self.fromPosition as usize)? {
                    Ok(RXingResult::prepend(&[232], into))
                } else {
                    let byte = (self.input.charAt(self.fromPosition as usize)? as u32 + 1) as u8;
                    Ok(RXingResult::prepend(&[byte], into))
                }
            }
            Mode::B256 => {
                let byte = self.input.charAt(self.fromPosition as usize)? as u8;
                Ok(RXingResult::prepend(&[byte], into))
            }
            Mode::C40 => {
                let bytes = self.get_c40_words::<true>(self.input.getFNC1Character())?;
                Ok(RXingResult::prepend(&bytes, into))
            }
            Mode::Text => {
                let bytes = self.get_c40_words::<false>(self.input.getFNC1Character())?;
                Ok(RXingResult::prepend(&bytes, into))
            }
            Mode::X12 => {
                let bytes = self.get_x12_word()?;
                Ok(RXingResult::prepend(&bytes, into))
            }
            Mode::Edf => {
                let bytes = self.get_edf_bytes()?;
                Ok(RXingResult::prepend(&bytes, into))
            }
        }
    }
}

#[derive(Copy, Clone)]
struct SmallBytes<const CAP: usize> {
    buf: [u8; CAP],
    len: usize,
}

impl<const CAP: usize> SmallBytes<CAP> {
    #[inline]
    const fn empty() -> Self {
        Self {
            buf: [0; CAP],
            len: 0,
        }
    }

    #[inline]
    const fn from_1(b0: u8) -> Self {
        const {
            assert!(CAP >= 1);
        }
        let mut buf = [0; CAP];
        buf[0] = b0;
        Self { buf, len: 1 }
    }

    #[inline]
    const fn from_2(b0: u8, b1: u8) -> Self {
        const {
            assert!(CAP >= 2);
        }
        let mut buf = [0; CAP];
        buf[0] = b0;
        buf[1] = b1;
        Self { buf, len: 2 }
    }

    #[inline]
    fn as_slice(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

struct RXingResult {
    bytes: Vec<u8>,
}
impl RXingResult {
    pub fn new(solution: Option<Arc<Edge>>) -> Result<Self> {
        let solution = if let Some(edge) = solution {
            edge
        } else {
            return Err(Exceptions::ILLEGAL_ARGUMENT);
        };
        let input = solution.input.clone();
        let mut size = 0;
        let mut bytesAL = Vec::new(); //new ArrayList<>();
        let mut randomizePostfixLength = Vec::new(); //new ArrayList<>();
        let mut randomizeLengths = Vec::new(); //new ArrayList<>();
        if (solution.mode == Mode::C40 || solution.mode == Mode::Text || solution.mode == Mode::X12)
            && solution.getEndMode()? != Mode::Ascii
        {
            size += Self::prepend(&[254], &mut bytesAL);
        }
        let mut hold_current = Some(solution.clone());
        while let Some(current) = hold_current {
            size += current.prepend_data_bytes(&mut bytesAL)?;

            if current.previous.is_none()
                || Edge::getPreviousStartMode(current.previous.clone()) != current.getMode()
            {
                if current.getMode() == Mode::B256 {
                    if size <= 249 {
                        bytesAL.insert(0, size as u8);
                        size += 1;
                    } else {
                        bytesAL.insert(0, (size % 250) as u8);
                        bytesAL.insert(0, (size / 250 + 249) as u8);
                        size += 2;
                    }
                    randomizePostfixLength.push(bytesAL.len());
                    randomizeLengths.push(size);
                }
                let latch = current.get_latch_bytes()?;
                Self::prepend(latch.as_slice(), &mut bytesAL);
                size = 0;
            }

            hold_current = current.previous.clone();
        }
        if input.getMacroId() == 5 {
            _ = Self::prepend(&[236], &mut bytesAL);
        } else if input.getMacroId() == 6 {
            _ = Self::prepend(&[237], &mut bytesAL);
        }

        if input.getFNC1Character().is_some() {
            _ = Self::prepend(&[232], &mut bytesAL);
        }
        for i in 0..randomizePostfixLength.len() {
            // for (int i = 0; i < randomizePostfixLength.size(); i++) {
            let bytes_al_len = bytesAL.len() as u32;
            Self::applyRandomPattern(
                &mut bytesAL,
                bytes_al_len - *randomizePostfixLength.get(i).unwrap() as u32,
                *randomizeLengths.get(i).unwrap() as u32,
            );
        }
        //add padding
        let capacity = solution.getMinSymbolSize(bytesAL.len() as u32);
        if bytesAL.len() < capacity as usize {
            bytesAL.push(129);
        }
        while bytesAL.len() < capacity as usize {
            bytesAL.push(Self::randomize253State(bytesAL.len() as u32 + 1) as u8);
        }

        Ok(Self { bytes: bytesAL })
    }

    pub fn prepend(bytes: &[u8], into: &mut Vec<u8>) -> usize {
        into.splice(0..0, bytes.iter().copied());
        bytes.len()
    }

    #[inline]
    fn randomize253State(codewordPosition: u32) -> u32 {
        let pseudoRandom = ((149 * codewordPosition) % 253) + 1;
        let tempVariable = 129 + pseudoRandom;
        if tempVariable <= 254 {
            tempVariable
        } else {
            tempVariable - 254
        }
    }

    pub fn applyRandomPattern(bytesAL: &mut [u8], startPosition: u32, length: u32) {
        for i in 0..length as usize {
            //See "B.1 253-state algorithm
            let Pad_codeword_position = startPosition as usize + i;
            let Pad_codeword_value = bytesAL.get(Pad_codeword_position).unwrap_or(&0);
            let pseudo_random_number = ((149 * (Pad_codeword_position + 1)) % 255) + 1;
            let temp_variable: u16 = *Pad_codeword_value as u16 + pseudo_random_number as u16;
            bytesAL[Pad_codeword_position] = if temp_variable <= 255 {
                temp_variable as u8
            } else {
                (temp_variable - 256) as u8
            };
        }
    }

    pub fn getBytes(&self) -> &[u8] {
        &self.bytes
    }
}

struct Input {
    shape: SymbolShapeHint,
    macroId: i32,
    internal: MinimalECIInput,
}

impl Input {
    pub fn new(
        stringToEncode: &str,
        priorityCharset: Option<CharacterSet>,
        fnc1: Option<char>,
        shape: SymbolShapeHint,
        macroId: i32,
    ) -> Self {
        let z = fnc1.unwrap_or_default().to_string();
        let v = if fnc1.is_some() {
            Some(z.as_str())
        } else {
            None
        };
        Self {
            shape,
            macroId,
            internal: MinimalECIInput::new(stringToEncode, priorityCharset, v),
        }
    }

    pub fn getMacroId(&self) -> i32 {
        self.macroId
    }

    pub fn getShapeHint(&self) -> SymbolShapeHint {
        self.shape
    }

    pub fn length(&self) -> usize {
        self.internal.length()
    }
    pub fn isECI(&self, index: u32) -> Result<bool> {
        self.internal.isECI(index)
    }
    pub fn charAt(&self, index: usize) -> Result<char> {
        self.internal.charAt(index)
    }
    pub fn getFNC1Character(&self) -> Option<char> {
        if self.internal.getFNC1Character() == 1000 {
            None
        } else {
            Some(self.internal.getFNC1Character() as u8 as char)
        }
    }
    fn haveNCharacters(&self, index: usize, n: usize) -> Result<bool> {
        self.internal.haveNCharacters(index, n)
    }
    fn isFNC1(&self, index: usize) -> Result<bool> {
        self.internal.isFNC1(index)
    }
    fn getECIValue(&self, index: usize) -> Result<Eci> {
        self.internal.getECIValue(index)
    }
}

impl fmt::Display for Input {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.internal.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_bytes_holds_zero_one_or_two_bytes() {
        assert_eq!(SmallBytes::<2>::empty().as_slice(), &[] as &[u8]);
        assert_eq!(SmallBytes::<2>::from_1(230).as_slice(), &[230]);
        assert_eq!(SmallBytes::<2>::from_2(254, 231).as_slice(), &[254, 231]);
    }

    /// Messages aimed at the different fixed-size byte builders (`get_c40_words`, `get_x12_word`,
    /// `get_edf_bytes`, latch bytes, ...). Which mode the encoder picks is not asserted, only
    /// that the output decodes back to the input.
    const MESSAGES: &[&str] = &[
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123",
        "abcdefghijklmnopqrstuvwxyz0123",
        "ABC>DEF*GHI\rJKL MNO>PQR*STU\r",
        "ABC.DEF/GHI@JKL-MNO?PQR=STU:VWX",
        "A.B.C.D.E.F.G.H",                         // EDIFACT runs of 1-4 characters
        "AIMAIMAIM\u{00c4}\u{00d6}\u{00dc}AIMAIM", // upper-shift inside C40
        "aimaimaim\u{00e4}\u{00f6}\u{00fc}aimaim", // upper-shift inside Text
        "\u{00ab}\u{00e4}\u{00f6}\u{00fc}\u{00e9}\u{00e0}\u{00e1}-",
        "0123456789012345678901234567890",
        "ABCDE fghij KLMNO pqrst 12345 ABCDE fghij", // ASCII, Text and EDIFACT latches
    ];

    #[cfg(feature = "decoders")]
    #[test]
    fn minimal_encodings_round_trip_through_the_decoder() {
        use crate::datamatrix::decoder::decoded_bit_stream_parser;

        for &msg in MESSAGES {
            let encoded = encodeHighLevel(msg).expect("encode");
            let bytes: Vec<u8> = encoded.chars().map(|c| c as u8).collect();
            let decoded = decoded_bit_stream_parser::decode(&bytes, false).expect("decode");
            assert_eq!(decoded.getText(), msg, "codewords {bytes:?}");
        }
    }

    #[test]
    fn c40_and_text_word_counts() {
        let input = |s: &str| Input::new(s, None, None, SymbolShapeHint::FORCE_NONE, -1);
        // Three native characters fill one word.
        assert_eq!(
            get_number_of_c40_words::<true>(&input("ABC"), 0),
            Ok((1, 3))
        );
        assert_eq!(
            get_number_of_c40_words::<false>(&input("abc"), 0),
            Ok((1, 3))
        );
        // Lowercase is shifted in C40 (2 values each) and uppercase in Text: "aB" is
        // shift+a, B in C40 (3 values) and a, shift+B in Text (3 values).
        assert_eq!(get_number_of_c40_words::<true>(&input("aB"), 0), Ok((1, 2)));
        assert_eq!(
            get_number_of_c40_words::<false>(&input("aB"), 0),
            Ok((1, 2))
        );
        // Two values at the end of the input are allowed (padded with Shift 1).
        assert_eq!(get_number_of_c40_words::<true>(&input("AB"), 0), Ok((1, 2)));
        // A single native value can neither fill a word nor end the input on two values.
        assert_eq!(get_number_of_c40_words::<true>(&input("A"), 0), Ok((0, 0)));
        // Starting mid-input.
        assert_eq!(
            get_number_of_c40_words::<true>(&input("xxABC"), 2),
            Ok((1, 3))
        );
    }
}
