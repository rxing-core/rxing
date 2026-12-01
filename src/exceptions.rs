use std::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use thiserror::Error;

struct Suffix<'a>(&'a str);

impl fmt::Display for Suffix<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.0.is_empty() {
            write!(f, " - {}", self.0)?;
        }
        Ok(())
    }
}

/// The error type for every fallible operation in rxing.
///
/// Each variant carries a message, which may be empty. The names follow ZXing's Java exceptions.
///
/// # When decoding
///
/// What a failed decode returns depends on the reader:
///
/// - `MultiFormatReader`, `MultiUseMultiFormatReader`, the
///   `detect_*` [helpers](crate::helpers), `QrReader`, `AztecReader`, `DataMatrixReader` and the
///   1D readers return [`NotFoundException`](Self::NotFoundException) for every kind of read
///   failure: no barcode in the image, or one that is too damaged to decode.
/// - `QRCodeReader` and `PDF417Reader` can also return
///   [`ChecksumException`](Self::ChecksumException) when they find a symbol that error
///   correction cannot repair, and `QRCodeReader` returns
///   [`FormatException`](Self::FormatException) for a symbol whose structure is invalid.
/// - `MaxiCodeReader` can return [`ReedSolomonException`](Self::ReedSolomonException), including
///   for images that hold no MaxiCode at all, because without the `TryHarder` hint it reads the
///   whole image as a MaxiCode symbol.
///
/// Building the input can fail with [`IllegalArgumentException`](Self::IllegalArgumentException),
/// for example when pixel data does not match the given dimensions.
///
/// # When encoding
///
/// Writers report invalid contents and options mostly with `IllegalArgumentException`, but not
/// consistently: see each variant for the exceptions.
///
/// # Matching errors
///
/// Match on the variant rather than comparing with `==`: equality also compares the message, so
/// an error that carries a message is not equal to the message-less constant such as
/// [`Exceptions::NOT_FOUND`].
///
/// ```
/// use rxing::Exceptions;
///
/// let error = Exceptions::not_found_with("no finder patterns");
/// assert!(matches!(error, Exceptions::NotFoundException(_)));
/// assert_ne!(error, Exceptions::NOT_FOUND);
/// ```
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Error, Debug, PartialEq, Eq, Clone)]
pub enum Exceptions {
    /// Invalid input from the caller. Among other things:
    ///
    /// - Pixel data that does not match the given dimensions, a zero dimension, or a crop rectangle
    ///   outside the image.
    /// - A file or buffer the helpers cannot open or decode as an image (except in the
    ///   `detect_multiple_*` helpers, which return [`RuntimeException`](Self::RuntimeException)),
    ///   or a file they cannot save.
    /// - A format that `MultiFormatWriter` cannot encode, or a negative
    ///   size.
    /// - Contents a writer cannot encode: empty, the wrong length, or characters the format does
    ///   not support. Data Matrix and Aztec also use it for contents too large for any symbol.
    /// - Invalid encode hint values, such as a QR Code `ErrorCorrection` or `QrVersion`, a 1D
    ///   `Margin`, or a Code 128 `ForceCodeSet`.
    #[error("IllegalArgumentException{}", Suffix(.0))]
    IllegalArgumentException(String),

    /// The operation is not supported. A `LuminanceSource` returns it when
    /// asked to crop or rotate and its `is_crop_supported` or `is_rotate_supported` is `false`.
    /// Rotating by 45 degrees is only supported by `BufferedImageLuminanceSource` and the SVG
    /// source built on it; `Luma8LuminanceSource` returns this error.
    #[error("UnsupportedOperationException{}", Suffix(.0))]
    UnsupportedOperationException(String),

    /// An encoder or decoder reached a state it does not expect. Most of the places that return it
    /// guard against corrupt data or internal bugs, and callers rarely see it. Two cases are
    /// reachable: the classic QR Code decoder returns it when the `CharacterSet` decode hint names
    /// a character set rxing does not know, and `client::result::urlDecode` returns it for
    /// percent-encoded text that is not valid UTF-8.
    #[error("IllegalStateException{}", Suffix(.0))]
    IllegalStateException(String),

    /// Error-correction arithmetic failed, such as an inverse of zero in a Galois field or in
    /// PDF417's modulus arithmetic. It comes from badly corrupted symbol data.
    #[error("ArithmeticException{}", Suffix(.0))]
    ArithmeticException(String),

    /// No barcode was found, or none could be read. It is the most common decoding error, and the
    /// only one that `MultiFormatReader` and the `detect_*`
    /// [helpers](crate::helpers) return for a failed decode; see the type-level docs for the
    /// readers that return something more specific.
    #[error("NotFoundException{}", Suffix(.0))]
    NotFoundException(String),

    /// Data was invalid for its format. When decoding, `QRCodeReader` returns it for a symbol whose
    /// structure is invalid, for example with the `PureBarcode`
    /// hint on an image that is not a QR Code. Elsewhere:
    ///
    /// - [`CharacterSet`](crate::common::CharacterSet) returns it for text it cannot encode and
    ///   bytes it cannot decode.
    /// - The EAN-8, UPC-A and UPC-E writers return it for contents that are not all digits.
    /// - The PDF417 writer returns it for a `Pdf417Compaction` hint outside `0` to `3`.
    #[error("FormatException{}", Suffix(.0))]
    FormatException(String),

    /// A symbol was found, but error correction could not repair it or its check digit is wrong.
    /// `QRCodeReader` and `PDF417Reader` return it from a full decode. The 1D readers' `decode_row`
    /// returns it for a row whose check digit fails, but their full-image decode keeps scanning and
    /// returns [`NotFoundException`](Self::NotFoundException).
    #[error("ChecksumException{}", Suffix(.0))]
    ChecksumException(String),

    /// Not returned by rxing. Kept for compatibility with ZXing's exception hierarchy, where it is
    /// the parent of the reading exceptions.
    #[error("ReaderException{}", Suffix(.0))]
    ReaderException(String),

    /// The QR Code or PDF417 writer could not produce a symbol: the contents do not fit in any
    /// symbol, or in the `QrVersion` requested, or the QR Code `CharacterSet` hint names an unknown
    /// character set.
    #[error("WriterException{}", Suffix(.0))]
    WriterException(String),

    /// Reed-Solomon error correction could not repair the data. Of the readers, only
    /// `MaxiCodeReader` returns it to callers; the others report the failure as
    /// [`NotFoundException`](Self::NotFoundException) or
    /// [`ChecksumException`](Self::ChecksumException).
    #[error("ReedSolomonException{}", Suffix(.0))]
    ReedSolomonException(String),

    /// An index or range was out of bounds, such as a bit or row outside a
    /// [`BitArray`](crate::common::BitArray) or [`BitMatrix`](crate::common::BitMatrix).
    #[error("IndexOutOfBoundsException{}", Suffix(.0))]
    IndexOutOfBoundsException(String),

    /// Returned by the `detect_multiple_*` [helpers](crate::helpers) when the file or buffer cannot
    /// be read as an image. The single-barcode helpers return
    /// [`IllegalArgumentException`](Self::IllegalArgumentException) for the same problem.
    #[error("RuntimeException{}", Suffix(.0))]
    RuntimeException(String),

    /// A value could not be parsed. The QR Code, Data Matrix and Aztec writers return it for a
    /// `Margin` encode hint that is not a number, and `CalendarParsedRXingResult::new` returns it
    /// for dates and durations it cannot read. (When parsing a decoded result, a calendar event
    /// with unreadable dates is reported as plain text instead.)
    #[error("ParseException{}", Suffix(.0))]
    ParseException(String),

    /// Not returned by rxing. Kept for compatibility.
    #[error("ReaderDecodeException")]
    ReaderDecodeException(),
}

impl Exceptions {
    /// [`IllegalArgumentException`](Self::IllegalArgumentException) with an empty message.
    pub const ILLEGAL_ARGUMENT: Self = Self::IllegalArgumentException(String::new());
    /// [`IllegalArgumentException`](Self::IllegalArgumentException) with the given message.
    pub fn illegal_argument_with<I: Into<String>>(x: I) -> Self {
        Self::IllegalArgumentException(x.into())
    }

    /// [`UnsupportedOperationException`](Self::UnsupportedOperationException) with an empty message.
    pub const UNSUPPORTED_OPERATION: Self = Self::UnsupportedOperationException(String::new());
    /// [`UnsupportedOperationException`](Self::UnsupportedOperationException) with the given message.
    pub fn unsupported_operation_with<I: Into<String>>(x: I) -> Self {
        Self::UnsupportedOperationException(x.into())
    }

    /// [`IllegalStateException`](Self::IllegalStateException) with an empty message.
    pub const ILLEGAL_STATE: Self = Self::IllegalStateException(String::new());
    /// [`IllegalStateException`](Self::IllegalStateException) with the given message.
    pub fn illegal_state_with<I: Into<String>>(x: I) -> Self {
        Self::IllegalStateException(x.into())
    }

    /// [`ArithmeticException`](Self::ArithmeticException) with an empty message.
    pub const ARITHMETIC: Self = Self::ArithmeticException(String::new());
    /// [`ArithmeticException`](Self::ArithmeticException) with the given message.
    pub fn arithmetic_with<I: Into<String>>(x: I) -> Self {
        Self::ArithmeticException(x.into())
    }

    /// [`NotFoundException`](Self::NotFoundException) with an empty message.
    pub const NOT_FOUND: Self = Self::NotFoundException(String::new());
    /// [`NotFoundException`](Self::NotFoundException) with the given message.
    pub fn not_found_with<I: Into<String>>(x: I) -> Self {
        Self::NotFoundException(x.into())
    }

    /// [`FormatException`](Self::FormatException) with an empty message.
    pub const FORMAT: Self = Self::FormatException(String::new());
    /// [`FormatException`](Self::FormatException) with the given message.
    pub fn format_with<I: Into<String>>(x: I) -> Self {
        Self::FormatException(x.into())
    }

    /// [`ChecksumException`](Self::ChecksumException) with an empty message.
    pub const CHECKSUM: Self = Self::ChecksumException(String::new());
    /// [`ChecksumException`](Self::ChecksumException) with the given message.
    pub fn checksum_with<I: Into<String>>(x: I) -> Self {
        Self::ChecksumException(x.into())
    }

    /// [`ReaderException`](Self::ReaderException) with an empty message.
    pub const READER: Self = Self::ReaderException(String::new());
    /// [`ReaderException`](Self::ReaderException) with the given message.
    pub fn reader_with<I: Into<String>>(x: I) -> Self {
        Self::ReaderException(x.into())
    }

    /// [`WriterException`](Self::WriterException) with an empty message.
    pub const WRITER: Self = Self::WriterException(String::new());
    /// [`WriterException`](Self::WriterException) with the given message.
    pub fn writer_with<I: Into<String>>(x: I) -> Self {
        Self::WriterException(x.into())
    }

    /// [`ReedSolomonException`](Self::ReedSolomonException) with an empty message.
    pub const REED_SOLOMON: Self = Self::ReedSolomonException(String::new());
    /// [`ReedSolomonException`](Self::ReedSolomonException) with the given message.
    pub fn reed_solomon_with<I: Into<String>>(x: I) -> Self {
        Self::ReedSolomonException(x.into())
    }

    /// [`IndexOutOfBoundsException`](Self::IndexOutOfBoundsException) with an empty message.
    pub const INDEX_OUT_OF_BOUNDS: Self = Self::IndexOutOfBoundsException(String::new());
    /// [`IndexOutOfBoundsException`](Self::IndexOutOfBoundsException) with the given message.
    pub fn index_out_of_bounds_with<I: Into<String>>(x: I) -> Self {
        Self::IndexOutOfBoundsException(x.into())
    }

    /// [`RuntimeException`](Self::RuntimeException) with an empty message.
    pub const RUNTIME: Self = Self::RuntimeException(String::new());
    /// [`RuntimeException`](Self::RuntimeException) with the given message.
    pub fn runtime_with<I: Into<String>>(x: I) -> Self {
        Self::RuntimeException(x.into())
    }

    /// [`ParseException`](Self::ParseException) with an empty message.
    pub const PARSE: Self = Self::ParseException(String::new());
    /// [`ParseException`](Self::ParseException) with the given message.
    pub fn parse_with<I: Into<String>>(x: I) -> Self {
        Self::ParseException(x.into())
    }
}
