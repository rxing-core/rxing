//! A pure Rust barcode library: a port of [ZXing](https://github.com/zxing/zxing), with parts of
//! [zxing-cpp](https://github.com/zxing-cpp/zxing-cpp) for QR Code, Data Matrix and DX film edge
//! reading.
//!
//! It reads and writes Aztec, Codabar, Code 39, Code 93, Code 128, Data Matrix, EAN-8, EAN-13,
//! ITF, PDF417, QR Code, Telepen, UPC-A and UPC-E. It also reads MaxiCode, Micro QR Code, rMQR,
//! RSS-14 (GS1 DataBar), RSS Expanded and DX film edge codes. Each format family has a Cargo
//! feature; see the README for the full list.
#![cfg_attr(
    feature = "decoders",
    doc = r#"
# Reading barcodes

The functions in [`helpers`] are the quickest way in: give them a file, an encoded image
buffer, an `image::DynamicImage` or raw 8-bit grayscale (luma) pixels.

```no_run
# #[cfg(all(feature = "image", feature = "decoders"))]
# {
let result = rxing::helpers::detect_in_file("barcode.png", None)?;
println!("{}: {}", result.getBarcodeFormat(), result.getText());
# }
# Ok::<(), rxing::Exceptions>(())
```

For more control, build a [`BinaryBitmap`] from a [`LuminanceSource`] and a [`Binarizer`],
and decode it with a [`Reader`] such as [`MultiFormatReader`], passing [`DecodeHints`] to
narrow the search:

```
# #[cfg(all(feature = "encoders", feature = "decoders", feature = "qrcode"))]
# {
use rxing::{
    BarcodeFormat, BinaryBitmap, DecodeHintValue, DecodeHints, Luma8LuminanceSource,
    MultiFormatReader, MultiFormatWriter, Reader, Writer, common::HybridBinarizer,
};
use std::collections::HashSet;

// Render a QR code to 8-bit luma pixels (black modules are 0, white is 255).
let bits = MultiFormatWriter.encode("hello", &BarcodeFormat::QR_CODE, 200, 200)?;
let (width, height) = (bits.width(), bits.height());
let luma = (0..height)
    .flat_map(|y| (0..width).map(move |x| (x, y)))
    .map(|(x, y)| if bits.get(x, y) { 0 } else { 255 })
    .collect();

let source = Luma8LuminanceSource::new(luma, width, height)?;
let mut image = BinaryBitmap::new(HybridBinarizer::new(source));
let hints = DecodeHints::default()
    .with(DecodeHintValue::PossibleFormats(HashSet::from([BarcodeFormat::QR_CODE])));
let result = MultiFormatReader::default().decode_with_hints(&mut image, &hints)?;
assert_eq!(result.getText(), "hello");
# }
# Ok::<(), rxing::Exceptions>(())
```

Each decode returns an [`RXingResult`] with the text, raw bytes, position and
[metadata](RXingResultMetadataType). To find several barcodes in one image, use the
`detect_multiple_*` helpers or the readers in the `multi` module.
"#
)]
#![cfg_attr(
    feature = "encoders",
    doc = r#"
# Writing barcodes

[`MultiFormatWriter`] encodes text into a [`BitMatrix`](common::BitMatrix) for any writable
format, with [`EncodeHints`] for options such as error correction and margins.
[`helpers::save_file`] writes the matrix out as an image, SVG or text file.
"#
)]
//!
//! # Errors
//!
//! Fallible functions return [`Exceptions`]. A failed decode through [`helpers`] or
//! `MultiFormatReader` is always `Exceptions::NotFoundException`, whether no barcode was found or
//! one could not be read; some format-specific readers report more detail. See [`Exceptions`] for
//! which errors each reader and writer returns.

#![forbid(unsafe_code)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

/// Building blocks shared by every format: [`BitArray`](common::BitArray) and
/// [`BitMatrix`](common::BitMatrix), the binarizers such as
/// `HybridBinarizer`, character sets and ECIs, and Reed-Solomon error
/// correction.
pub mod common;
mod exceptions;

#[cfg(all(feature = "client_support", feature = "decoders"))]
/// Parses decoded text into structured data such as URLs, contacts, calendar events and Wi-Fi
/// settings. Requires the `client_support` feature.
///
/// ```
/// use rxing::{BarcodeFormat, RXingResult};
/// use rxing::client::result::{ParsedClientResult, parseRXingResult};
///
/// let decoded = RXingResult::new("WIFI:T:WPA;S:home;P:secret;;", Vec::new(), Vec::new(), BarcodeFormat::QR_CODE);
/// if let ParsedClientResult::WiFiResult(wifi) = parseRXingResult(&decoded) {
///     assert_eq!(wifi.getSsid(), "home");
///     assert_eq!(wifi.getPassword(), "secret");
/// }
/// ```
pub mod client;

#[cfg(any(feature = "decoders", feature = "encoders"))]
use std::collections::HashMap;
#[cfg(feature = "decoders")]
use std::sync::Arc;

pub use exceptions::Exceptions;

#[cfg(all(feature = "image", feature = "decoders"))]
mod buffered_image_luminance_source;

#[cfg(all(feature = "image", feature = "decoders"))]
pub use buffered_image_luminance_source::*;

#[cfg(test)]
#[cfg(feature = "decoders")]
mod PlanarYUVLuminanceSourceTestCase;

#[cfg(test)]
#[cfg(feature = "decoders")]
mod rgb_luminance_source_test_case;

#[cfg(feature = "decoders")]
/// Result metadata by kind. The same type as [`RXingResultMetaDataDictionary`].
pub type MetadataDictionary = HashMap<RXingResultMetadataType, RXingResultMetadataValue>;

mod barcode_format;
pub use barcode_format::*;

/// Callback which is invoked when a possible result point (significant
/// point in the barcode image such as a corner) is found.
#[cfg(feature = "decoders")]
pub type PointCallback = Arc<dyn Fn(Point) + Send + Sync>;

/// Temporary type to ease refactoring and keep backwards-compatibility
#[cfg(feature = "decoders")]
pub type RXingResultPointCallback = PointCallback;

mod dimension;
pub use dimension::*;

// The core encoding and decoding machinery lives in these submodules.
#[cfg(feature = "aztec")]
/// Aztec reader and writer.
pub mod aztec;
#[cfg(feature = "datamatrix")]
/// Data Matrix reader and writer.
pub mod datamatrix;
#[cfg(feature = "maxicode")]
/// MaxiCode reader.
pub mod maxicode;
#[cfg(feature = "oned")]
/// 1D (linear) formats: readers and writers for Codabar, Code 39, Code 93, Code 128, EAN-8,
/// EAN-13, ITF, Telepen, UPC-A and UPC-E, and readers for RSS-14, RSS Expanded and DX film edge.
pub mod oned;
#[cfg(feature = "pdf417")]
/// PDF417 reader and writer.
pub mod pdf417;
#[cfg(feature = "qrcode")]
/// QR Code reader and writer, plus `cpp_port::QrReader`, which also
/// reads Micro QR Code and rMQR.
pub mod qrcode;

#[cfg(all(feature = "multi_barcode_readers", feature = "decoders"))]
/// Readers that find several barcodes in one image, such as
/// [`GenericMultipleBarcodeReader`](multi::GenericMultipleBarcodeReader). Requires the
/// `multi_barcode_readers` feature.
pub mod multi;

// Simple methods to help detect barcodes in common situations
pub mod helpers;

#[cfg(all(feature = "svg_read", feature = "decoders"))]
mod svg_luminance_source;
#[cfg(all(feature = "svg_read", feature = "decoders"))]
pub use svg_luminance_source::*;

// Reading
#[cfg(feature = "decoders")]
mod decode_hints;
#[cfg(feature = "decoders")]
pub use decode_hints::*;

#[cfg(feature = "decoders")]
mod multi_use_multi_format_reader;
#[cfg(feature = "decoders")]
pub use multi_use_multi_format_reader::*;

#[cfg(feature = "decoders")]
mod multi_format_reader;
#[cfg(feature = "decoders")]
pub use multi_format_reader::*;

#[cfg(feature = "decoders")]
mod reader;
#[cfg(feature = "decoders")]
pub use reader::*;

#[cfg(feature = "decoders")]
mod rxing_result_metadata;
#[cfg(feature = "decoders")]
pub use rxing_result_metadata::*;

#[cfg(feature = "decoders")]
mod rxing_result;
#[cfg(feature = "decoders")]
pub use rxing_result::*;

mod result_point;
pub use result_point::*;

#[cfg(feature = "decoders")]
/// Geometry helpers for the points of a decoded result.
pub mod result_point_utils;

mod rxing_result_point;
pub use rxing_result_point::*;

#[cfg(feature = "decoders")]
/// Decode hints as a map, as in ZXing's API. Converts to and from [`DecodeHints`] with `into()`.
pub type DecodingHintDictionary = HashMap<DecodeHintType, DecodeHintValue>;

// Reading Sources
#[cfg(feature = "decoders")]
mod binarizer;
#[cfg(feature = "decoders")]
pub use binarizer::*;

#[cfg(feature = "decoders")]
mod binary_bitmap;
#[cfg(feature = "decoders")]
pub use binary_bitmap::*;

#[cfg(feature = "decoders")]
mod luminance_source;
#[cfg(feature = "decoders")]
pub use luminance_source::*;

#[cfg(feature = "decoders")]
mod planar_yuv_luminance_source;
#[cfg(feature = "decoders")]
pub use planar_yuv_luminance_source::*;

#[cfg(feature = "decoders")]
mod rgb_luminance_source;
#[cfg(feature = "decoders")]
pub use rgb_luminance_source::*;

#[cfg(feature = "decoders")]
mod luma_luma_source;
#[cfg(feature = "decoders")]
pub use luma_luma_source::*;

// Writing
#[cfg(feature = "encoders")]
mod encode_hints;
#[cfg(feature = "encoders")]
pub use encode_hints::*;

#[cfg(feature = "encoders")]
/// Encode hints as a map, as in ZXing's API. Converts into [`EncodeHints`] with `into()`.
pub type EncodingHintDictionary = HashMap<EncodeHintType, EncodeHintValue>;

#[cfg(feature = "decoders")]
mod filtered_image_reader;
#[cfg(feature = "decoders")]
pub use filtered_image_reader::*;

#[cfg(feature = "encoders")]
mod multi_format_writer;
#[cfg(feature = "encoders")]
pub use multi_format_writer::*;

#[cfg(feature = "encoders")]
mod writer;
#[cfg(feature = "encoders")]
pub use writer::*;
