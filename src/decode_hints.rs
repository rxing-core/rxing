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

//package com.google.zxing;

use std::collections::{HashMap, HashSet};

use crate::{BarcodeFormat, PointCallback};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Names a decode hint, as the key of a [`DecodingHintDictionary`](crate::DecodingHintDictionary).
///
/// Each key matches one field of [`DecodeHints`], which documents what the hint does.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Eq, PartialEq, Hash, Debug, Clone, Copy)]
pub enum DecodeHintType {
    /// Free-form, application-specific value.
    ///
    /// Key for [`DecodeHints::Other`]; see there for details.
    OTHER,

    /// Set to `true` when the image contains only the barcode: unrotated, unskewed and with nothing
    /// else in the frame, such as a symbol produced by an encoder.
    ///
    /// Key for [`DecodeHints::PureBarcode`]; see there for details.
    PURE_BARCODE,

    /// Only look for these barcode formats.
    ///
    /// Key for [`DecodeHints::PossibleFormats`]; see there for details.
    POSSIBLE_FORMATS,

    /// Set to `true` to spend more time looking for a barcode, favoring accuracy over speed.
    ///
    /// Key for [`DecodeHints::TryHarder`]; see there for details.
    TRY_HARDER,

    /// Character set for QR Code byte-mode segments that have no ECI, such as `"UTF-8"` or
    /// `"Shift_JIS"`.
    ///
    /// Key for [`DecodeHints::CharacterSet`]; see there for details.
    CHARACTER_SET,

    /// Result lengths, in characters, that the ITF reader accepts.
    ///
    /// Key for [`DecodeHints::AllowedLengths`]; see there for details.
    ALLOWED_LENGTHS,

    /// Set to `true` if Code 39 symbols end in a check digit.
    ///
    /// Key for [`DecodeHints::AssumeCode39CheckDigit`]; see there for details.
    ASSUME_CODE_39_CHECK_DIGIT,

    /// Set to `true` to read Code 128 symbols as GS1-128.
    ///
    /// Key for [`DecodeHints::AssumeGs1`]; see there for details.
    ASSUME_GS1,

    /// Set to `true` to keep the Codabar start and stop characters (`A`, `B`, `C` or `D`) in the
    /// result text.
    ///
    /// Key for [`DecodeHints::ReturnCodabarStartEnd`]; see there for details.
    RETURN_CODABAR_START_END,

    /// Called with each candidate point found during detection, such as QR Code finder patterns, so
    /// a UI can draw them while scanning.
    ///
    /// Key for [`DecodeHints::NeedResultPointCallback`]; see there for details.
    NEED_RESULT_POINT_CALLBACK,

    /// Required UPC/EAN extension lengths: `[2]`, `[5]` or `[2, 5]`.
    ///
    /// Key for [`DecodeHints::AllowedEanExtensions`]; see there for details.
    ALLOWED_EAN_EXTENSIONS,

    /// Set to `true` to try again with the image inverted (light bars on a dark background) when
    /// the normal image fails to decode.
    ///
    /// Key for [`DecodeHints::AlsoInverted`]; see there for details.
    ALSO_INVERTED,

    /// Set to `true` to interpret QR Code text strictly per ISO/IEC 18004.
    ///
    /// Key for [`DecodeHints::QrAssumeSpecConformInput`]; see there for details.
    QR_ASSUME_SPEC_CONFORM_INPUT,

    /// Set to `true` to return Telepen results in numeric form (digit pairs) instead of ASCII.
    ///
    /// Key for [`DecodeHints::TelepenAsNumeric`]; see there for details.
    TELEPEN_AS_NUMERIC,

    /// Smallest module size, in pixels, that a QR Code finder pattern may have.
    ///
    /// Key for [`DecodeHints::MinimumModuleSize`]; see there for details.
    MINIMUM_MODULE_SIZE,

    /// Set to `true` to make `FilteredImageReader` try its downscaled layers smallest first, ending
    /// with the full-resolution image.
    ///
    /// Key for [`DecodeHints::ReversePyramidLayers`]; see there for details.
    REVERSE_PYRAMID_LAYERS,
}

/// One decode hint with its value. Pass it to [`DecodeHints::with`], or store it in a
/// [`DecodingHintDictionary`](crate::DecodingHintDictionary).
///
/// Each variant sets one field of [`DecodeHints`], which documents what the hint does.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone)]
pub enum DecodeHintValue {
    /// Free-form, application-specific value.
    ///
    /// Sets [`DecodeHints::Other`]; see there for details.
    Other(String),

    /// Set to `true` when the image contains only the barcode: unrotated, unskewed and with nothing
    /// else in the frame, such as a symbol produced by an encoder.
    ///
    /// Sets [`DecodeHints::PureBarcode`]; see there for details.
    PureBarcode(bool),

    /// Only look for these barcode formats.
    ///
    /// Sets [`DecodeHints::PossibleFormats`]; see there for details.
    PossibleFormats(HashSet<BarcodeFormat>),

    /// Set to `true` to spend more time looking for a barcode, favoring accuracy over speed.
    ///
    /// Sets [`DecodeHints::TryHarder`]; see there for details.
    TryHarder(bool),

    /// Character set for QR Code byte-mode segments that have no ECI, such as `"UTF-8"` or
    /// `"Shift_JIS"`.
    ///
    /// Sets [`DecodeHints::CharacterSet`]; see there for details.
    CharacterSet(String),

    /// Result lengths, in characters, that the ITF reader accepts.
    ///
    /// Sets [`DecodeHints::AllowedLengths`]; see there for details.
    AllowedLengths(Vec<u32>),

    /// Set to `true` if Code 39 symbols end in a check digit.
    ///
    /// Sets [`DecodeHints::AssumeCode39CheckDigit`]; see there for details.
    AssumeCode39CheckDigit(bool),

    /// Set to `true` to read Code 128 symbols as GS1-128.
    ///
    /// Sets [`DecodeHints::AssumeGs1`]; see there for details.
    AssumeGs1(bool),

    /// Set to `true` to keep the Codabar start and stop characters (`A`, `B`, `C` or `D`) in the
    /// result text.
    ///
    /// Sets [`DecodeHints::ReturnCodabarStartEnd`]; see there for details.
    ReturnCodabarStartEnd(bool),

    /// Called with each candidate point found during detection, such as QR Code finder patterns, so
    /// a UI can draw them while scanning.
    ///
    /// Sets [`DecodeHints::NeedResultPointCallback`]; see there for details.
    #[cfg_attr(feature = "serde", serde(skip_serializing, skip_deserializing))]
    NeedResultPointCallback(PointCallback),

    /// Required UPC/EAN extension lengths: `[2]`, `[5]` or `[2, 5]`.
    ///
    /// Sets [`DecodeHints::AllowedEanExtensions`]; see there for details.
    AllowedEanExtensions(Vec<u32>),

    /// Set to `true` to try again with the image inverted (light bars on a dark background) when
    /// the normal image fails to decode.
    ///
    /// Sets [`DecodeHints::AlsoInverted`]; see there for details.
    AlsoInverted(bool),

    /// Set to `true` to interpret QR Code text strictly per ISO/IEC 18004.
    ///
    /// Sets [`DecodeHints::QrAssumeSpecConformInput`]; see there for details.
    QrAssumeSpecConformInput(bool),

    /// Set to `true` to return Telepen results in numeric form (digit pairs) instead of ASCII.
    ///
    /// Sets [`DecodeHints::TelepenAsNumeric`]; see there for details.
    TelepenAsNumeric(bool),

    /// Smallest module size, in pixels, that a QR Code finder pattern may have.
    ///
    /// Sets [`DecodeHints::MinimumModuleSize`]; see there for details.
    MinimumModuleSize(u32),

    /// Set to `true` to make `FilteredImageReader` try its downscaled layers smallest first, ending
    /// with the full-resolution image.
    ///
    /// Sets [`DecodeHints::ReversePyramidLayers`]; see there for details.
    ReversePyramidLayers(bool),
}

/// Hints that tell a [`Reader`](crate::Reader) what to expect and how hard to look.
///
/// Every hint is optional, and readers ignore hints that do not apply to them. Boolean hints
/// are only active when set to `Some(true)`; `Some(false)` behaves the same as `None`.
///
/// ```
/// use rxing::{BarcodeFormat, DecodeHintValue, DecodeHints};
/// use std::collections::HashSet;
///
/// let hints = DecodeHints::default()
///     .with(DecodeHintValue::TryHarder(true))
///     .with(DecodeHintValue::PossibleFormats(HashSet::from([BarcodeFormat::QR_CODE])));
/// assert_eq!(hints.TryHarder, Some(true));
/// ```
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Default, Clone)]
pub struct DecodeHints {
    /// Free-form, application-specific value.
    ///
    /// No rxing reader reads this hint; it only travels with the other hints, for your own use.
    pub Other: Option<String>,

    /// Set to `true` when the image contains only the barcode: unrotated, unskewed and with
    /// nothing else in the frame, such as a symbol produced by an encoder.
    ///
    /// Readers that support it skip detection and read the modules directly, which is faster.
    /// A barcode that is not really pure may then fail to decode. Used by the QR Code,
    /// Data Matrix and 1D readers.
    pub PureBarcode: Option<bool>,

    /// Only look for these barcode formats.
    ///
    /// `MultiFormatReader`, `MultiUseMultiFormatReader` and the multi-format 1D readers only
    /// run the readers for formats in the set, which is faster and avoids false positives.
    /// The QR reader also uses it to choose among QR Code, Micro QR Code and rMQR.
    /// When unset, every format compiled into the crate is tried.
    pub PossibleFormats: Option<HashSet<BarcodeFormat>>,

    /// Set to `true` to spend more time looking for a barcode, favoring accuracy over speed.
    ///
    /// - 1D readers scan more rows, and also try the image rotated 90 degrees.
    /// - The QR Code and Data Matrix detectors search more thoroughly.
    /// - MaxiCode detects the symbol in the image instead of assuming a pure barcode.
    /// - `MultiFormatReader` tries 1D formats after the 2D formats instead of before them.
    ///
    /// The functions in `helpers` turn this on unless you set it to `false`.
    pub TryHarder: Option<bool>,

    /// Character set for QR Code byte-mode segments that have no ECI, such as `"UTF-8"` or
    /// `"Shift_JIS"`. Covers QR Code, Micro QR Code and rMQR.
    ///
    /// Without it, the reader guesses from the bytes: UTF-16 if there is a byte order mark,
    /// UTF-8 if the bytes are valid UTF-8 with a multi-byte character, Shift_JIS if they look
    /// like Shift_JIS, and ISO-8859-1 otherwise. An ECI in the symbol always takes precedence.
    /// Use a name rxing recognizes; an unknown name can make decoding fail.
    /// Readers for other formats ignore this hint.
    pub CharacterSet: Option<String>,

    /// Result lengths, in characters, that the ITF reader accepts.
    ///
    /// A result whose length is not in the list is rejected, unless it is longer than the
    /// largest listed length; longer results are always accepted. This guards against false
    /// positives on short reads. Defaults to `[6, 8, 10, 12, 14]`. Only the ITF reader uses
    /// this hint.
    pub AllowedLengths: Option<Vec<u32>>,

    /// Set to `true` if Code 39 symbols end in a check digit.
    ///
    /// The reader then verifies the check digit, rejects the symbol if it is wrong, and leaves
    /// it out of the result text. Only the Code 39 reader uses this hint.
    pub AssumeCode39CheckDigit: Option<bool>,

    /// Set to `true` to read Code 128 symbols as GS1-128.
    ///
    /// An FNC1 right after the start code becomes the `]C1` symbology identifier at the start
    /// of the text, and any later FNC1 becomes the GS separator (ASCII 29). Only the Code 128
    /// reader uses this hint.
    pub AssumeGs1: Option<bool>,

    /// Set to `true` to keep the Codabar start and stop characters (`A`, `B`, `C` or `D`) in
    /// the result text. By default they are removed. Only the Codabar reader uses this hint.
    pub ReturnCodabarStartEnd: Option<bool>,

    /// Called with each candidate point found during detection, such as QR Code finder
    /// patterns, so a UI can draw them while scanning.
    ///
    /// Used by the QR Code, Aztec, UPC/EAN and RSS-14 readers. This hint is skipped by `serde`
    /// serialization.
    #[cfg_attr(feature = "serde", serde(skip_serializing, skip_deserializing))]
    pub NeedResultPointCallback: Option<PointCallback>,

    /// Required UPC/EAN extension lengths: `[2]`, `[5]` or `[2, 5]`.
    ///
    /// When set, a UPC or EAN symbol is only returned if it has an extension of one of these
    /// lengths. Leave it unset if an extension is optional. Readers for other formats ignore
    /// this hint.
    pub AllowedEanExtensions: Option<Vec<u32>>,

    /// Set to `true` to try again with the image inverted (light bars on a dark background)
    /// when the normal image fails to decode.
    ///
    /// A result found that way carries `IS_INVERTED` metadata. Only `MultiFormatReader` and
    /// `MultiUseMultiFormatReader` use this hint.
    pub AlsoInverted: Option<bool>,

    /// Set to `true` to interpret QR Code text strictly per ISO/IEC 18004.
    ///
    /// Byte-mode and Kanji-mode segments are then read as ISO-8859-1 unless an earlier ECI
    /// names another character set. By default, byte-mode segments use
    /// [`CharacterSet`](Self::CharacterSet) or a guess from the bytes, and Kanji-mode segments
    /// are read as Shift_JIS. This hint takes precedence over `CharacterSet`.
    ///
    /// Used by both QR readers (`QrReader` and `QRCodeReader`), for QR Code, Micro QR Code and
    /// rMQR. Readers for other formats ignore this hint.
    pub QrAssumeSpecConformInput: Option<bool>,

    /// Set to `true` to return Telepen results in numeric form (digit pairs) instead of ASCII.
    /// Only the Telepen reader uses this hint.
    pub TelepenAsNumeric: Option<bool>,

    /// Smallest module size, in pixels, that a QR Code finder pattern may have. Smaller
    /// candidates are ignored, which reduces false positives in noisy images.
    ///
    /// Used by the QR Code readers, including the multi-QR detector. Readers for other formats,
    /// including 1D, ignore this hint. Defaults to `0` (no minimum).
    pub MinimumModuleSize: Option<u32>,

    /// Set to `true` to make `FilteredImageReader` try its downscaled layers smallest first,
    /// ending with the full-resolution image.
    ///
    /// By default it starts at full resolution and only builds smaller layers if that fails.
    /// In this mode all downscaled layers are built up front. Upscaled layers for small images
    /// are still tried last either way. Other readers ignore this hint.
    pub ReversePyramidLayers: Option<bool>,
}

/// Builds [`DecodeHints`] from a dictionary of hint values. The keys are ignored; each value
/// sets the field it names.
impl From<super::DecodingHintDictionary> for DecodeHints {
    fn from(value: super::DecodingHintDictionary) -> Self {
        let mut new_self: Self = Self::default();
        for (_, v) in value.into_iter() {
            match v {
                DecodeHintValue::Other(v) => new_self.Other = Some(v),
                DecodeHintValue::PureBarcode(v) => new_self.PureBarcode = Some(v),
                DecodeHintValue::PossibleFormats(v) => new_self.PossibleFormats = Some(v),
                DecodeHintValue::TryHarder(v) => new_self.TryHarder = Some(v),
                DecodeHintValue::CharacterSet(v) => new_self.CharacterSet = Some(v),
                DecodeHintValue::AllowedLengths(v) => new_self.AllowedLengths = Some(v),
                DecodeHintValue::AssumeCode39CheckDigit(v) => {
                    new_self.AssumeCode39CheckDigit = Some(v)
                }
                DecodeHintValue::AssumeGs1(v) => new_self.AssumeGs1 = Some(v),
                DecodeHintValue::ReturnCodabarStartEnd(v) => {
                    new_self.ReturnCodabarStartEnd = Some(v)
                }
                DecodeHintValue::NeedResultPointCallback(v) => {
                    new_self.NeedResultPointCallback = Some(v)
                }
                DecodeHintValue::AllowedEanExtensions(v) => new_self.AllowedEanExtensions = Some(v),
                DecodeHintValue::AlsoInverted(v) => new_self.AlsoInverted = Some(v),
                DecodeHintValue::TelepenAsNumeric(v) => new_self.TelepenAsNumeric = Some(v),
                DecodeHintValue::MinimumModuleSize(v) => new_self.MinimumModuleSize = Some(v),
                DecodeHintValue::ReversePyramidLayers(v) => new_self.ReversePyramidLayers = Some(v),
                DecodeHintValue::QrAssumeSpecConformInput(v) => {
                    new_self.QrAssumeSpecConformInput = Some(v)
                }
            }
        }
        new_self
    }
}

/// Converts [`DecodeHints`] to a dictionary holding one entry for each hint that is set.
impl From<DecodeHints> for super::DecodingHintDictionary {
    fn from(value: DecodeHints) -> Self {
        let mut new_self = HashMap::default();

        if let Some(v) = value.Other {
            new_self.insert(DecodeHintType::OTHER, DecodeHintValue::Other(v));
        }

        if let Some(v) = value.PureBarcode {
            new_self.insert(
                DecodeHintType::PURE_BARCODE,
                DecodeHintValue::PureBarcode(v),
            );
        }

        if let Some(v) = value.PossibleFormats {
            new_self.insert(
                DecodeHintType::POSSIBLE_FORMATS,
                DecodeHintValue::PossibleFormats(v),
            );
        }

        if let Some(v) = value.TryHarder {
            new_self.insert(DecodeHintType::TRY_HARDER, DecodeHintValue::TryHarder(v));
        }

        if let Some(v) = value.CharacterSet {
            new_self.insert(
                DecodeHintType::CHARACTER_SET,
                DecodeHintValue::CharacterSet(v),
            );
        }

        if let Some(v) = value.AllowedLengths {
            new_self.insert(
                DecodeHintType::ALLOWED_LENGTHS,
                DecodeHintValue::AllowedLengths(v),
            );
        }

        if let Some(v) = value.AssumeCode39CheckDigit {
            new_self.insert(
                DecodeHintType::ASSUME_CODE_39_CHECK_DIGIT,
                DecodeHintValue::AssumeCode39CheckDigit(v),
            );
        }

        if let Some(v) = value.AssumeGs1 {
            new_self.insert(DecodeHintType::ASSUME_GS1, DecodeHintValue::AssumeGs1(v));
        }

        if let Some(v) = value.ReturnCodabarStartEnd {
            new_self.insert(
                DecodeHintType::RETURN_CODABAR_START_END,
                DecodeHintValue::ReturnCodabarStartEnd(v),
            );
        }

        if let Some(v) = value.NeedResultPointCallback {
            new_self.insert(
                DecodeHintType::NEED_RESULT_POINT_CALLBACK,
                DecodeHintValue::NeedResultPointCallback(v),
            );
        }

        if let Some(v) = value.AllowedEanExtensions {
            new_self.insert(
                DecodeHintType::ALLOWED_EAN_EXTENSIONS,
                DecodeHintValue::AllowedEanExtensions(v),
            );
        }

        if let Some(v) = value.AlsoInverted {
            new_self.insert(
                DecodeHintType::ALSO_INVERTED,
                DecodeHintValue::AlsoInverted(v),
            );
        }

        if let Some(v) = value.TelepenAsNumeric {
            new_self.insert(
                DecodeHintType::TELEPEN_AS_NUMERIC,
                DecodeHintValue::TelepenAsNumeric(v),
            );
        }

        if let Some(v) = value.MinimumModuleSize {
            new_self.insert(
                DecodeHintType::MINIMUM_MODULE_SIZE,
                DecodeHintValue::MinimumModuleSize(v),
            );
        }

        if let Some(v) = value.ReversePyramidLayers {
            new_self.insert(
                DecodeHintType::REVERSE_PYRAMID_LAYERS,
                DecodeHintValue::ReversePyramidLayers(v),
            );
        }

        if let Some(v) = value.QrAssumeSpecConformInput {
            new_self.insert(
                DecodeHintType::QR_ASSUME_SPEC_CONFORM_INPUT,
                DecodeHintValue::QrAssumeSpecConformInput(v),
            );
        }

        new_self
    }
}

impl DecodeHints {
    /// Returns these hints with `value` set, replacing any earlier value for the same hint.
    pub fn with(mut self, value: DecodeHintValue) -> Self {
        match value {
            DecodeHintValue::Other(v) => self.Other = Some(v),
            DecodeHintValue::PureBarcode(v) => self.PureBarcode = Some(v),
            DecodeHintValue::PossibleFormats(v) => self.PossibleFormats = Some(v),
            DecodeHintValue::TryHarder(v) => self.TryHarder = Some(v),
            DecodeHintValue::CharacterSet(v) => self.CharacterSet = Some(v),
            DecodeHintValue::AllowedLengths(v) => self.AllowedLengths = Some(v),
            DecodeHintValue::AssumeCode39CheckDigit(v) => self.AssumeCode39CheckDigit = Some(v),
            DecodeHintValue::AssumeGs1(v) => self.AssumeGs1 = Some(v),
            DecodeHintValue::ReturnCodabarStartEnd(v) => self.ReturnCodabarStartEnd = Some(v),
            DecodeHintValue::NeedResultPointCallback(v) => self.NeedResultPointCallback = Some(v),
            DecodeHintValue::AllowedEanExtensions(v) => self.AllowedEanExtensions = Some(v),
            DecodeHintValue::AlsoInverted(v) => self.AlsoInverted = Some(v),
            DecodeHintValue::TelepenAsNumeric(v) => self.TelepenAsNumeric = Some(v),
            DecodeHintValue::MinimumModuleSize(v) => self.MinimumModuleSize = Some(v),
            DecodeHintValue::ReversePyramidLayers(v) => self.ReversePyramidLayers = Some(v),
            DecodeHintValue::QrAssumeSpecConformInput(v) => self.QrAssumeSpecConformInput = Some(v),
        }
        self
    }
}
