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

//package com.google.zxing;

#[cfg(feature = "pdf417")]
use std::sync::Arc;

#[cfg(feature = "pdf417")]
use crate::pdf417::PDF417RXingResultMetadata;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A kind of metadata about a decoded barcode, used as the key in
/// [`RXingResult::getRXingResultMetadata`](crate::RXingResult::getRXingResultMetadata).
///
/// Each key is stored with the [`RXingResultMetadataValue`] variant of the same name, and a
/// result only holds the keys its reader had something to say about.
///
/// Author: Sean Owen
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Eq, PartialEq, Hash, Debug, Clone)]
pub enum RXingResultMetadataType {
    /// Application-specific metadata, as a `String`. Data Matrix uses it to pass on extra decoder
    /// output.
    OTHER,

    /// Approximate orientation of the barcode in the image, in degrees clockwise from upright, in
    /// the range 0 to 359. For example, a 1D barcode read top to bottom has orientation 90. Set by
    /// the 1D, PDF417 and MaxiCode readers.
    ORIENTATION,

    /// The raw bytes of each byte-mode segment, in order. 2D formats can carry binary data in byte
    /// mode; [`RXingResult::getRawBytes`](crate::RXingResult::getRawBytes) gives all of the
    /// symbol's bytes, while this gives the byte-mode segments alone.
    BYTE_SEGMENTS,

    /// The error correction level the symbol uses, as a string whose form depends on the format,
    /// such as `"L"` to `"H"` for QR Code.
    ERROR_CORRECTION_LEVEL,

    /// For some periodicals, the issue number, from a 2-digit UPC/EAN extension.
    ISSUE_NUMBER,

    /// For some products, the suggested retail price, formatted with its currency symbol, from a
    /// 5-digit UPC/EAN extension.
    SUGGESTED_PRICE,

    /// For EAN-13 and UPC-A products, the likely country of manufacture as an ISO country code,
    /// from the GS1 prefix. Some prefixes map to several countries, such as `"US/CA"`.
    POSSIBLE_COUNTRY,

    /// The text of a UPC/EAN 2- or 5-digit extension found next to the main barcode.
    UPC_EAN_EXTENSION,

    /// PDF417 Macro data, such as the segment index and file ID of a symbol that is one part of a
    /// larger message. Requires the `pdf417` feature.
    #[cfg(feature = "pdf417")]
    PDF417_EXTRA_METADATA,

    /// For a symbol that is one part of a structured append message, its position: the zero-based
    /// index in the high 4 bits and the total count minus one in the low 4 bits.
    STRUCTURED_APPEND_SEQUENCE,

    /// For a symbol that is one part of a structured append message, the parity value shared by
    /// every part, used to check that they belong together.
    STRUCTURED_APPEND_PARITY,

    /// The AIM symbology identifier, such as `"]Q1"` for QR Code. Under the GS1 specification, it
    /// may have to replace a leading FNC1 or GS character when prepended to the barcode content.
    SYMBOLOGY_IDENTIFIER,

    /// `true` if the symbol was read mirrored (flipped). Set by the Data Matrix reader, only when
    /// the symbol is mirrored.
    IS_MIRRORED,

    /// What kind of content the symbol holds, when it is not plain text: `"GS1"` for GS1 data, or
    /// `"UnknownECI"` when it uses an ECI that rxing does not recognize. Set by the Data Matrix
    /// reader.
    CONTENT_TYPE,

    /// `true` if the barcode was found in the inverted image (light bars on a dark background). Set
    /// by `MultiFormatReader` and `MultiUseMultiFormatReader` when the
    /// [`AlsoInverted`](crate::DecodeHints::AlsoInverted) hint is set.
    IS_INVERTED,

    /// Set by [`FilteredImageReader`](crate::FilteredImageReader): `true` if the barcode was read
    /// only after a morphological close of the image.
    FILTERED_CLOSED,

    /// Set by [`FilteredImageReader`](crate::FilteredImageReader): the `(width, height)` in pixels
    /// of the rescaled copy of the image that decoded.
    FILTERED_RESOLUTION,

    /// `true` if the symbol is a reader initialization (programming) symbol, meant to configure the
    /// reader rather than carry data for the application. Set by the Aztec reader.
    READER_INIT,
}

impl From<String> for RXingResultMetadataType {
    fn from(in_str: String) -> Self {
        match in_str.to_uppercase().as_str() {
            "OTHER" => RXingResultMetadataType::OTHER,
            "ORIENTATION" => RXingResultMetadataType::ORIENTATION,
            "BYTE_SEGMENTS" | "BYTESEGMENTS" => RXingResultMetadataType::BYTE_SEGMENTS,
            "ERROR_CORRECTION_LEVEL" | "ERRORCORRECTIONLEVEL" | "ECLEVEL" => {
                RXingResultMetadataType::ERROR_CORRECTION_LEVEL
            }
            "ISSUE_NUMBER" | "ISSUENUMBER" => RXingResultMetadataType::ISSUE_NUMBER,
            "SUGGESTED_PRICE" | "SUGGESTEDPRICE" => RXingResultMetadataType::SUGGESTED_PRICE,
            "POSSIBLE_COUNTRY" | "POSSIBLECOUNTRY" => RXingResultMetadataType::POSSIBLE_COUNTRY,
            "UPC_EAN_EXTENSION" | "UPCEANEXTENSION" => RXingResultMetadataType::UPC_EAN_EXTENSION,
            #[cfg(feature = "pdf417")]
            "PDF417_EXTRA_METADATA" | "PDF417EXTRAMETADATA" => {
                RXingResultMetadataType::PDF417_EXTRA_METADATA
            }
            "STRUCTURED_APPEND_SEQUENCE" | "STRUCTUREDAPPENDSEQUENCE" => {
                RXingResultMetadataType::STRUCTURED_APPEND_SEQUENCE
            }
            "STRUCTURED_APPEND_PARITY" | "STRUCTUREDAPPENDPARITY" => {
                RXingResultMetadataType::STRUCTURED_APPEND_PARITY
            }
            "SYMBOLOGY_IDENTIFIER" | "SYMBOLOGYIDENTIFIER" => {
                RXingResultMetadataType::SYMBOLOGY_IDENTIFIER
            }
            "IS_MIRRORED" | "ISMIRRORED" => RXingResultMetadataType::IS_MIRRORED,
            "CONTENT_TYPE" | "CONTENTTYPE" => RXingResultMetadataType::CONTENT_TYPE,
            "IS_INVERTED" | "ISINVERTED" => RXingResultMetadataType::IS_INVERTED,
            "FILTERED_CLOSED" => RXingResultMetadataType::FILTERED_CLOSED,
            "FILTERED_RESOLUTION" => RXingResultMetadataType::FILTERED_RESOLUTION,
            "READER_INIT" | "READERINIT" => RXingResultMetadataType::READER_INIT,
            _ => RXingResultMetadataType::OTHER,
        }
    }
}

/// The value of one piece of result metadata. Each variant goes with the
/// [`RXingResultMetadataType`] key of the same name, which documents it.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum RXingResultMetadataValue {
    /// The value for [`RXingResultMetadataType::OTHER`].
    OTHER(String),

    /// The value for [`RXingResultMetadataType::ORIENTATION`].
    Orientation(i32),

    /// The value for [`RXingResultMetadataType::BYTE_SEGMENTS`].
    ByteSegments(Vec<Vec<u8>>),

    /// The value for [`RXingResultMetadataType::ERROR_CORRECTION_LEVEL`].
    ErrorCorrectionLevel(String),

    /// The value for [`RXingResultMetadataType::ISSUE_NUMBER`].
    IssueNumber(i32),

    /// The value for [`RXingResultMetadataType::SUGGESTED_PRICE`].
    SuggestedPrice(String),

    /// The value for [`RXingResultMetadataType::POSSIBLE_COUNTRY`].
    PossibleCountry(String),

    /// The value for [`RXingResultMetadataType::UPC_EAN_EXTENSION`].
    UpcEanExtension(String),

    /// The value for [`RXingResultMetadataType::PDF417_EXTRA_METADATA`].
    #[cfg(feature = "pdf417")]
    Pdf417ExtraMetadata(Arc<PDF417RXingResultMetadata>),

    /// The value for [`RXingResultMetadataType::STRUCTURED_APPEND_SEQUENCE`].
    StructuredAppendSequence(i32),

    /// The value for [`RXingResultMetadataType::STRUCTURED_APPEND_PARITY`].
    StructuredAppendParity(i32),

    /// The value for [`RXingResultMetadataType::SYMBOLOGY_IDENTIFIER`].
    SymbologyIdentifier(String),

    /// The value for [`RXingResultMetadataType::IS_MIRRORED`].
    IsMirrored(bool),

    /// The value for [`RXingResultMetadataType::CONTENT_TYPE`].
    ContentType(String),

    /// The value for [`RXingResultMetadataType::IS_INVERTED`].
    IsInverted(bool),

    /// The value for [`RXingResultMetadataType::FILTERED_CLOSED`].
    FilteredClosed(bool),

    /// The value for [`RXingResultMetadataType::FILTERED_RESOLUTION`].
    FilteredResolution((usize, usize)),

    /// The value for [`RXingResultMetadataType::READER_INIT`].
    ReaderInit(bool),
}
