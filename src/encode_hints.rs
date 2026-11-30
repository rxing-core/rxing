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

#![allow(deprecated)]

use crate::Dimension;

#[cfg(feature = "pdf417")]
use crate::pdf417::encoder::Dimensions;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Names an encode hint, as the key of an
/// [`EncodingHintDictionary`](crate::EncodingHintDictionary).
///
/// Each key matches one field of [`EncodeHints`], which documents what the hint does.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum EncodeHintType {
    /// Error correction level.
    ///
    /// Key for [`EncodeHints::ErrorCorrection`]; see there for details.
    ERROR_CORRECTION,

    /// Character set used to encode the content, such as `"UTF-8"` or `"Shift_JIS"`.
    ///
    /// Key for [`EncodeHints::CharacterSet`]; see there for details.
    CHARACTER_SET,

    /// Forces a square or rectangular Data Matrix symbol.
    ///
    /// Key for [`EncodeHints::DataMatrixShape`]; see there for details.
    DATA_MATRIX_SHAPE,

    /// Set to `true` to encode Data Matrix with the minimal (most compact) encoder.
    ///
    /// Key for [`EncodeHints::DataMatrixCompact`]; see there for details.
    DATA_MATRIX_COMPACT,

    /// Smallest Data Matrix symbol size to use, in modules.
    ///
    /// Key for [`EncodeHints::MinSize`]; see there for details.
    #[deprecated]
    MIN_SIZE,

    /// Largest Data Matrix symbol size to use, in modules.
    ///
    /// Key for [`EncodeHints::MaxSize`]; see there for details.
    #[deprecated]
    MAX_SIZE,

    /// Quiet zone around the symbol, as a string holding a non-negative integer.
    ///
    /// Key for [`EncodeHints::Margin`]; see there for details.
    MARGIN,

    /// `"true"` to produce compact PDF417, which leaves out the right row indicator and shortens
    /// the stop pattern.
    ///
    /// Key for [`EncodeHints::Pdf417Compact`]; see there for details.
    PDF417_COMPACT,

    /// PDF417 compaction mode: `"0"` = auto (default), `"1"` = text, `"2"` = byte, `"3"` = numeric.
    ///
    /// Key for [`EncodeHints::Pdf417Compaction`]; see there for details.
    PDF417_COMPACTION,

    /// Minimum and maximum number of columns and rows for a PDF417 symbol.
    ///
    /// Key for [`EncodeHints::Pdf417Dimensions`]; see there for details.
    PDF417_DIMENSIONS,

    /// `"true"` to insert ECIs automatically when encoding PDF417.
    ///
    /// Key for [`EncodeHints::Pdf417AutoEci`]; see there for details.
    PDF417_AUTO_ECI,

    /// Number of layers in the Aztec symbol.
    ///
    /// Key for [`EncodeHints::AztecLayers`]; see there for details.
    AZTEC_LAYERS,

    /// Exact QR Code version to use, `"1"` to `"40"`, as a string.
    ///
    /// Key for [`EncodeHints::QrVersion`]; see there for details.
    QR_VERSION,

    /// QR Code mask pattern to use, `"0"` to `"7"`, as a string.
    ///
    /// Key for [`EncodeHints::QrMaskPattern`]; see there for details.
    QR_MASK_PATTERN,

    /// `"true"` to encode QR Code content with the minimal (most compact) encoder, which mixes
    /// modes and character sets to make the smallest symbol.
    ///
    /// Key for [`EncodeHints::QrCompact`]; see there for details.
    QR_COMPACT,

    /// Set to `true` to encode the content as GS1 data.
    ///
    /// Key for [`EncodeHints::Gs1Format`]; see there for details.
    GS1_FORMAT,

    /// Forces Code 128 to use one code set: `"A"`, `"B"` or `"C"`.
    ///
    /// Key for [`EncodeHints::ForceCodeSet`]; see there for details.
    FORCE_CODE_SET,

    /// Set to `true` to force C40 encodation for Data Matrix.
    ///
    /// Key for [`EncodeHints::ForceC40`]; see there for details.
    FORCE_C40,

    /// Set to `true` to encode Code 128 with the minimal encoder, which can make slightly smaller
    /// symbols.
    ///
    /// Key for [`EncodeHints::Code128Compact`]; see there for details.
    CODE128_COMPACT,

    /// Set to `true` if the content is Telepen numeric data (pairs of digits) instead of ASCII.
    ///
    /// Key for [`EncodeHints::TelepenAsNumeric`]; see there for details.
    TELEPEN_AS_NUMERIC,
}

/// One encode hint with its value. Pass it to [`EncodeHints::with`], or store it in an
/// [`EncodingHintDictionary`](crate::EncodingHintDictionary).
///
/// Each variant sets one field of [`EncodeHints`], which documents what the hint does.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum EncodeHintValue {
    /// Error correction level.
    ///
    /// Sets [`EncodeHints::ErrorCorrection`]; see there for details.
    ErrorCorrection(String),

    /// Character set used to encode the content, such as `"UTF-8"` or `"Shift_JIS"`.
    ///
    /// Sets [`EncodeHints::CharacterSet`]; see there for details.
    CharacterSet(String),

    /// Forces a square or rectangular Data Matrix symbol.
    ///
    /// Sets [`EncodeHints::DataMatrixShape`]; see there for details.
    #[cfg(feature = "datamatrix")]
    DataMatrixShape(crate::datamatrix::encoder::SymbolShapeHint),

    /// Set to `true` to encode Data Matrix with the minimal (most compact) encoder.
    ///
    /// Sets [`EncodeHints::DataMatrixCompact`]; see there for details.
    DataMatrixCompact(bool),

    /// Smallest Data Matrix symbol size to use, in modules.
    ///
    /// Sets [`EncodeHints::MinSize`]; see there for details.
    #[deprecated]
    MinSize(Dimension),

    /// Largest Data Matrix symbol size to use, in modules.
    ///
    /// Sets [`EncodeHints::MaxSize`]; see there for details.
    #[deprecated]
    MaxSize(Dimension),

    /// Quiet zone around the symbol, as a string holding a non-negative integer.
    ///
    /// Sets [`EncodeHints::Margin`]; see there for details.
    Margin(String),

    /// `"true"` to produce compact PDF417, which leaves out the right row indicator and shortens
    /// the stop pattern.
    ///
    /// Sets [`EncodeHints::Pdf417Compact`]; see there for details.
    Pdf417Compact(String),

    /// PDF417 compaction mode: `"0"` = auto (default), `"1"` = text, `"2"` = byte, `"3"` = numeric.
    ///
    /// Sets [`EncodeHints::Pdf417Compaction`]; see there for details.
    Pdf417Compaction(String),

    /// Minimum and maximum number of columns and rows for a PDF417 symbol.
    ///
    /// Sets [`EncodeHints::Pdf417Dimensions`]; see there for details.
    #[cfg(feature = "pdf417")]
    Pdf417Dimensions(Dimensions),

    /// `"true"` to insert ECIs automatically when encoding PDF417.
    ///
    /// Sets [`EncodeHints::Pdf417AutoEci`]; see there for details.
    Pdf417AutoEci(String),

    /// Number of layers in the Aztec symbol.
    ///
    /// Sets [`EncodeHints::AztecLayers`]; see there for details.
    AztecLayers(i32),

    /// Exact QR Code version to use, `"1"` to `"40"`, as a string.
    ///
    /// Sets [`EncodeHints::QrVersion`]; see there for details.
    QrVersion(String),

    /// QR Code mask pattern to use, `"0"` to `"7"`, as a string.
    ///
    /// Sets [`EncodeHints::QrMaskPattern`]; see there for details.
    QrMaskPattern(String),

    /// `"true"` to encode QR Code content with the minimal (most compact) encoder, which mixes
    /// modes and character sets to make the smallest symbol.
    ///
    /// Sets [`EncodeHints::QrCompact`]; see there for details.
    QrCompact(String),

    /// Set to `true` to encode the content as GS1 data.
    ///
    /// Sets [`EncodeHints::Gs1Format`]; see there for details.
    Gs1Format(bool),

    /// Forces Code 128 to use one code set: `"A"`, `"B"` or `"C"`.
    ///
    /// Sets [`EncodeHints::ForceCodeSet`]; see there for details.
    ForceCodeSet(String),

    /// Set to `true` to force C40 encodation for Data Matrix.
    ///
    /// Sets [`EncodeHints::ForceC40`]; see there for details.
    ForceC40(bool),

    /// Set to `true` to encode Code 128 with the minimal encoder, which can make slightly smaller
    /// symbols.
    ///
    /// Sets [`EncodeHints::Code128Compact`]; see there for details.
    Code128Compact(bool),

    /// Set to `true` if the content is Telepen numeric data (pairs of digits) instead of ASCII.
    ///
    /// Sets [`EncodeHints::TelepenAsNumeric`]; see there for details.
    TelepenAsNumeric(bool),
}

/// Hints that control how a [`Writer`](crate::Writer) builds a barcode.
///
/// Every hint is optional, and writers ignore hints that do not apply to their format.
/// Boolean hints are only active when set to `Some(true)`. Several hints take their value as
/// a string, for compatibility with ZXing; each hint documents the values it accepts.
///
/// ```
/// use rxing::{EncodeHintValue, EncodeHints};
///
/// let hints = EncodeHints::default()
///     .with(EncodeHintValue::ErrorCorrection("H".to_owned()))
///     .with(EncodeHintValue::Margin("2".to_owned()));
/// assert_eq!(hints.Margin.as_deref(), Some("2"));
/// ```
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone)]
pub struct EncodeHints {
    /// Error correction level. The value is a string whose meaning depends on the format:
    ///
    /// - QR Code: `"L"`, `"M"`, `"Q"` or `"H"`, or the 2-bit format value (`"0"` = M,
    ///   `"1"` = L, `"2"` = H, `"3"` = Q). Defaults to L. An invalid value returns an error.
    /// - Aztec: the minimum percentage of error correction codewords, such as `"33"`. Defaults
    ///   to 33; at least 25 is recommended. A value that does not parse uses 23.
    /// - PDF417: a level from `"0"` to `"8"`. Defaults to 2. A value that does not parse is
    ///   ignored.
    ///
    /// Other formats ignore this hint.
    pub ErrorCorrection: Option<String>,

    /// Character set used to encode the content, such as `"UTF-8"` or `"Shift_JIS"`.
    ///
    /// - QR Code: sets the byte-mode encoding and adds an ECI when needed. An unknown name
    ///   returns an error.
    /// - Aztec and PDF417: encodes the text in this character set with an ECI. For Aztec,
    ///   ISO-8859-1 adds no ECI.
    /// - Data Matrix: only used with [`DataMatrixCompact`](Self::DataMatrixCompact), where it
    ///   is tried before the other character sets.
    ///
    /// Other formats ignore this hint.
    pub CharacterSet: Option<String>,

    /// Forces a square or rectangular Data Matrix symbol. Defaults to
    /// `SymbolShapeHint::FORCE_NONE`, which picks whichever shape fits.
    /// Requires the `datamatrix` feature.
    #[cfg(feature = "datamatrix")]
    pub DataMatrixShape: Option<crate::datamatrix::encoder::SymbolShapeHint>,

    /// Set to `true` to encode Data Matrix with the minimal (most compact) encoder.
    ///
    /// This mode can also encode characters outside ISO-8859-1, using ECIs and the most compact
    /// character set for them. Some scanners do not support less common character sets such as
    /// cp-1256 (Arabic); set [`CharacterSet`](Self::CharacterSet) to `"UTF-8"` to force UTF-8.
    /// With [`Gs1Format`](Self::Gs1Format), the GS character (ASCII 29) in the content marks
    /// FNC1 positions.
    ///
    /// Takes precedence over [`ForceC40`](Self::ForceC40), [`MinSize`](Self::MinSize) and
    /// [`MaxSize`](Self::MaxSize) during encoding.
    pub DataMatrixCompact: Option<bool>,

    /// Smallest Data Matrix symbol size to use, in modules. Only the Data Matrix writer uses
    /// this hint.
    ///
    /// Deprecated: kept for compatibility with ZXing.
    #[deprecated]
    pub MinSize: Option<Dimension>,

    /// Largest Data Matrix symbol size to use, in modules. Only the Data Matrix writer uses
    /// this hint.
    ///
    /// Deprecated: kept for compatibility with ZXing.
    #[deprecated]
    pub MaxSize: Option<Dimension>,

    /// Quiet zone around the symbol, as a string holding a non-negative integer.
    ///
    /// - 1D formats: blank modules on the left and right. Defaults to 10, or 9 for EAN/UPC.
    /// - QR Code: modules on every side. Defaults to 4.
    /// - PDF417: pixels on every side. Defaults to 30.
    /// - Aztec and Data Matrix: modules on every side. Defaults to 0.
    ///
    /// A value that does not parse returns an error, except for PDF417, which ignores it.
    pub Margin: Option<String>,

    /// `"true"` to produce compact PDF417, which leaves out the right row indicator and
    /// shortens the stop pattern. A value that does not parse is ignored.
    pub Pdf417Compact: Option<String>,

    /// PDF417 compaction mode: `"0"` = auto (default), `"1"` = text, `"2"` = byte,
    /// `"3"` = numeric. Any other value returns an error.
    pub Pdf417Compaction: Option<String>,

    /// Minimum and maximum number of columns and rows for a PDF417 symbol.
    /// Requires the `pdf417` feature.
    #[cfg(feature = "pdf417")]
    pub Pdf417Dimensions: Option<Dimensions>,

    /// `"true"` to insert ECIs automatically when encoding PDF417.
    ///
    /// Characters outside ISO-8859-1 are then encoded in the most compact character set. Some
    /// scanners do not support less common character sets such as cp-1256 (Arabic); set
    /// [`CharacterSet`](Self::CharacterSet) to `"UTF-8"` to force UTF-8. A value that does not
    /// parse is ignored.
    pub Pdf417AutoEci: Option<String>,

    /// Number of layers in the Aztec symbol.
    ///
    /// `-1` to `-4` makes a compact Aztec code with that many layers, `1` to `32` makes a full
    /// Aztec code, and `0` (the default) uses the fewest layers that fit the content.
    pub AztecLayers: Option<i32>,

    /// Exact QR Code version to use, `"1"` to `"40"`, as a string.
    ///
    /// Encoding fails if the content does not fit in that version, or if the value is not a
    /// valid version.
    pub QrVersion: Option<String>,

    /// QR Code mask pattern to use, `"0"` to `"7"`, as a string. By default the encoder picks
    /// the best pattern. A value that does not parse or is out of range is ignored.
    pub QrMaskPattern: Option<String>,

    /// `"true"` to encode QR Code content with the minimal (most compact) encoder, which mixes
    /// modes and character sets to make the smallest symbol.
    ///
    /// Characters outside ISO-8859-1 are then encoded in the most compact character set. Some
    /// scanners do not support less common character sets such as cp-1256 (Arabic); set
    /// [`CharacterSet`](Self::CharacterSet) to `"UTF-8"` to force UTF-8. A value that does not
    /// parse is treated as `false`.
    pub QrCompact: Option<String>,

    /// Set to `true` to encode the content as GS1 data.
    ///
    /// - QR Code: adds the FNC1-in-first-position mode indicator.
    /// - Data Matrix: only with [`DataMatrixCompact`](Self::DataMatrixCompact); adds a leading
    ///   FNC1, and the GS character (ASCII 29) in the content marks the other FNC1 positions.
    ///
    /// Other formats ignore this hint. For GS1-128, put the FNC1 characters in the Code 128
    /// content yourself.
    pub Gs1Format: Option<bool>,

    /// Forces Code 128 to use one code set: `"A"`, `"B"` or `"C"`. Any other value returns an
    /// error. Takes precedence over [`Code128Compact`](Self::Code128Compact).
    pub ForceCodeSet: Option<String>,

    /// Set to `true` to force C40 encodation for Data Matrix. Ignored when
    /// [`DataMatrixCompact`](Self::DataMatrixCompact) is set.
    pub ForceC40: Option<bool>,

    /// Set to `true` to encode Code 128 with the minimal encoder, which can make slightly
    /// smaller symbols. Ignored when [`ForceCodeSet`](Self::ForceCodeSet) is set.
    pub Code128Compact: Option<bool>,

    /// Set to `true` if the content is Telepen numeric data (pairs of digits) instead of ASCII.
    /// The writer converts it to Telepen's numeric form. Only the Telepen writer uses this hint.
    pub TelepenAsNumeric: Option<bool>,
}

/// Builds [`EncodeHints`] from a dictionary of hint values. The keys are ignored; each value
/// sets the field it names.
impl From<super::EncodingHintDictionary> for EncodeHints {
    fn from(value: super::EncodingHintDictionary) -> Self {
        let mut new_self = Self::default();

        for (_, v) in value.into_iter() {
            match v {
                EncodeHintValue::ErrorCorrection(v) => new_self.ErrorCorrection = Some(v),
                EncodeHintValue::CharacterSet(v) => new_self.CharacterSet = Some(v),
                #[cfg(feature = "datamatrix")]
                EncodeHintValue::DataMatrixShape(v) => new_self.DataMatrixShape = Some(v),
                EncodeHintValue::DataMatrixCompact(v) => new_self.DataMatrixCompact = Some(v),
                EncodeHintValue::MinSize(v) => new_self.MinSize = Some(v),
                EncodeHintValue::MaxSize(v) => new_self.MaxSize = Some(v),
                EncodeHintValue::Margin(v) => new_self.Margin = Some(v),
                EncodeHintValue::Pdf417Compact(v) => new_self.Pdf417Compact = Some(v),
                EncodeHintValue::Pdf417Compaction(v) => new_self.Pdf417Compaction = Some(v),
                #[cfg(feature = "pdf417")]
                EncodeHintValue::Pdf417Dimensions(v) => new_self.Pdf417Dimensions = Some(v),
                EncodeHintValue::Pdf417AutoEci(v) => new_self.Pdf417AutoEci = Some(v),
                EncodeHintValue::AztecLayers(v) => new_self.AztecLayers = Some(v),
                EncodeHintValue::QrVersion(v) => new_self.QrVersion = Some(v),
                EncodeHintValue::QrMaskPattern(v) => new_self.QrMaskPattern = Some(v),
                EncodeHintValue::QrCompact(v) => new_self.QrCompact = Some(v),
                EncodeHintValue::Gs1Format(v) => new_self.Gs1Format = Some(v),
                EncodeHintValue::ForceCodeSet(v) => new_self.ForceCodeSet = Some(v),
                EncodeHintValue::ForceC40(v) => new_self.ForceC40 = Some(v),
                EncodeHintValue::Code128Compact(v) => new_self.Code128Compact = Some(v),
                EncodeHintValue::TelepenAsNumeric(v) => new_self.TelepenAsNumeric = Some(v),
            }
        }

        new_self
    }
}

impl EncodeHints {
    /// Returns these hints with `hint` set, replacing any earlier value for the same hint.
    pub fn with(mut self, hint: EncodeHintValue) -> Self {
        match hint {
            EncodeHintValue::ErrorCorrection(v) => self.ErrorCorrection = Some(v),
            EncodeHintValue::CharacterSet(v) => self.CharacterSet = Some(v),
            #[cfg(feature = "datamatrix")]
            EncodeHintValue::DataMatrixShape(v) => self.DataMatrixShape = Some(v),
            EncodeHintValue::DataMatrixCompact(v) => self.DataMatrixCompact = Some(v),
            EncodeHintValue::MinSize(v) => self.MinSize = Some(v),
            EncodeHintValue::MaxSize(v) => self.MaxSize = Some(v),
            EncodeHintValue::Margin(v) => self.Margin = Some(v),
            EncodeHintValue::Pdf417Compact(v) => self.Pdf417Compact = Some(v),
            EncodeHintValue::Pdf417Compaction(v) => self.Pdf417Compaction = Some(v),
            #[cfg(feature = "pdf417")]
            EncodeHintValue::Pdf417Dimensions(v) => self.Pdf417Dimensions = Some(v),
            EncodeHintValue::Pdf417AutoEci(v) => self.Pdf417AutoEci = Some(v),
            EncodeHintValue::AztecLayers(v) => self.AztecLayers = Some(v),
            EncodeHintValue::QrVersion(v) => self.QrVersion = Some(v),
            EncodeHintValue::QrMaskPattern(v) => self.QrMaskPattern = Some(v),
            EncodeHintValue::QrCompact(v) => self.QrCompact = Some(v),
            EncodeHintValue::Gs1Format(v) => self.Gs1Format = Some(v),
            EncodeHintValue::ForceCodeSet(v) => self.ForceCodeSet = Some(v),
            EncodeHintValue::ForceC40(v) => self.ForceC40 = Some(v),
            EncodeHintValue::Code128Compact(v) => self.Code128Compact = Some(v),
            EncodeHintValue::TelepenAsNumeric(v) => self.TelepenAsNumeric = Some(v),
        };
        self
    }
}
