//! Uses the 1D reader/writer macros from outside the crate, the way a third-party symbology
//! would. This is a regression test: the old proc-macro derives emitted `crate::` paths and
//! relied on trait imports, so they only compiled inside rxing.
//!
//! Note there are deliberately no `use` imports of `Reader`, `Writer`, `OneDReader` or
//! `UPCEANReader` at the top level here: the macros must not depend on them.
#![cfg(all(feature = "oned", feature = "decoders", feature = "encoders"))]

use std::borrow::Cow;
use std::cell::Cell;

use rxing::common::{BitArray, BitMatrix, HybridBinarizer, Result};
use rxing::{
    BarcodeFormat, Binarizer, BinaryBitmap, DecodeHints, Exceptions, Luma8LuminanceSource,
    LuminanceSource, Point, RXingResult, RXingResultMetadataType, RXingResultMetadataValue,
};

// ---------------------------------------------------------------------------------------------
// A UPC/EAN reader and a writer built from rxing's EAN-13 parts.

#[derive(Default)]
struct MyEan13Reader(rxing::oned::EAN13Reader);

impl rxing::oned::UPCEANReader for MyEan13Reader {
    fn getBarcodeFormat(&self) -> BarcodeFormat {
        rxing::oned::UPCEANReader::getBarcodeFormat(&self.0)
    }

    fn decodeMiddle(
        &self,
        row: &BitArray,
        start_range: &[usize; 2],
        result_string: &mut String,
    ) -> Result<usize> {
        rxing::oned::UPCEANReader::decodeMiddle(&self.0, row, start_range, result_string)
    }
}

rxing::oned::impl_upcean_reader!(MyEan13Reader);

struct MyEan13Writer;

impl rxing::oned::OneDimensionalCodeWriter for MyEan13Writer {
    fn encode_oned(&self, contents: &str) -> Result<Vec<bool>> {
        rxing::oned::OneDimensionalCodeWriter::encode_oned(&rxing::oned::EAN13Writer, contents)
    }

    fn getSupportedWriteFormats(&self) -> Option<Vec<BarcodeFormat>> {
        Some(vec![BarcodeFormat::EAN_13])
    }
}

rxing::oned::impl_oned_writer!(MyEan13Writer);

const EAN13: &str = "5901234123457";

fn luma_from_matrix(matrix: &BitMatrix, transpose: bool) -> (Vec<u8>, u32, u32) {
    let (w, h) = (matrix.width(), matrix.height());
    let (out_w, out_h) = if transpose { (h, w) } else { (w, h) };
    let mut pixels = Vec::with_capacity((out_w * out_h) as usize);
    for y in 0..out_h {
        for x in 0..out_w {
            let black = if transpose {
                matrix.get(y, x)
            } else {
                matrix.get(x, y)
            };
            pixels.push(if black { 0 } else { 255 });
        }
    }
    (pixels, out_w, out_h)
}

fn ean13_bitmap(transpose: bool) -> BinaryBitmap<HybridBinarizer<Luma8LuminanceSource>> {
    let matrix = rxing::Writer::encode(&MyEan13Writer, EAN13, &BarcodeFormat::EAN_13, 200, 60)
        .expect("encode");
    let (pixels, w, h) = luma_from_matrix(&matrix, transpose);
    BinaryBitmap::new(HybridBinarizer::new(
        Luma8LuminanceSource::new(pixels, w, h).unwrap(),
    ))
}

fn try_harder() -> DecodeHints {
    DecodeHints {
        TryHarder: Some(true),
        ..Default::default()
    }
}

#[test]
fn external_writer_and_reader_round_trip() {
    let mut image = ean13_bitmap(false);
    let result = rxing::Reader::decode(&mut MyEan13Reader::default(), &mut image).expect("decode");
    assert_eq!(result.getText(), EAN13);
    assert_eq!(result.getBarcodeFormat(), &BarcodeFormat::EAN_13);
}

#[test]
fn external_writer_checks_arguments() {
    let w = &MyEan13Writer;
    assert!(rxing::Writer::encode(w, "", &BarcodeFormat::EAN_13, 0, 0).is_err());
    assert!(rxing::Writer::encode(w, EAN13, &BarcodeFormat::EAN_13, -1, 0).is_err());
    assert!(rxing::Writer::encode(w, EAN13, &BarcodeFormat::CODE_128, 0, 0).is_err());

    let bad_margin = rxing::EncodeHints {
        Margin: Some("wide".to_owned()),
        ..Default::default()
    };
    assert!(
        rxing::Writer::encode_with_hints(w, EAN13, &BarcodeFormat::EAN_13, 0, 0, &bad_margin)
            .is_err()
    );

    let margin_2 = rxing::EncodeHints {
        Margin: Some("2".to_owned()),
        ..Default::default()
    };
    let default = rxing::Writer::encode(w, EAN13, &BarcodeFormat::EAN_13, 0, 0).unwrap();
    let narrow =
        rxing::Writer::encode_with_hints(w, EAN13, &BarcodeFormat::EAN_13, 0, 0, &margin_2)
            .unwrap();
    // 95 modules plus the margin: 10 by default, 2 from the hint.
    assert_eq!(default.width(), 95 + 10);
    assert_eq!(narrow.width(), 95 + 2);
}

#[test]
fn vertical_barcode_needs_try_harder() {
    let mut image = ean13_bitmap(true);
    let mut reader = MyEan13Reader::default();

    let err = rxing::Reader::decode(&mut reader, &mut image).unwrap_err();
    assert!(matches!(err, Exceptions::NotFoundException(_)), "{err:?}");

    let result = rxing::Reader::decode_with_hints(&mut reader, &mut image, &try_harder())
        .expect("decode rotated");
    assert_eq!(result.getText(), EAN13);
    let orientation = result
        .getRXingResultMetadata()
        .get(&RXingResultMetadataType::ORIENTATION);
    assert!(
        matches!(
            orientation,
            Some(RXingResultMetadataValue::Orientation(90 | 270))
        ),
        "{orientation:?}"
    );

    // Points are mapped back to the original (vertical) image: x near the middle column.
    let width = image.get_width() as f32;
    for p in result.getPoints() {
        assert!(p.x >= 0.0 && p.x < width, "{p:?} outside width {width}");
    }
}

// ---------------------------------------------------------------------------------------------
// A plain OneDReader with a scripted `_do_decode`, to check the rotation rules directly.

struct ScriptedReader {
    /// Result for the upright image; the rotated image always decodes.
    upright: fn() -> Result<RXingResult>,
    calls: Cell<u32>,
}

impl ScriptedReader {
    fn new(upright: fn() -> Result<RXingResult>) -> Self {
        Self {
            upright,
            calls: Cell::new(0),
        }
    }
}

impl rxing::oned::OneDReader for ScriptedReader {
    fn _do_decode<B: Binarizer>(
        &mut self,
        image: &mut BinaryBitmap<B>,
        _hints: &DecodeHints,
    ) -> Result<RXingResult> {
        self.calls.set(self.calls.get() + 1);
        // The test images are wider than tall, so a tall image is the rotated one.
        if image.get_height() > image.get_width() {
            Ok(RXingResult::new(
                "rotated",
                Vec::new(),
                vec![Point::new(1.0, 2.0)],
                BarcodeFormat::CODE_128,
            ))
        } else {
            (self.upright)()
        }
    }

    fn decode_row(
        &mut self,
        _row_number: u32,
        _row: &BitArray,
        _hints: &DecodeHints,
    ) -> Result<RXingResult> {
        unreachable!("_do_decode is overridden")
    }
}

rxing::oned::impl_oned_reader!(ScriptedReader);

fn wide_bitmap() -> BinaryBitmap<HybridBinarizer<Luma8LuminanceSource>> {
    let (w, h) = (40, 20);
    BinaryBitmap::new(HybridBinarizer::new(
        Luma8LuminanceSource::new(vec![255; (w * h) as usize], w, h).unwrap(),
    ))
}

#[test]
fn rotation_maps_orientation_and_points() {
    let mut reader = ScriptedReader::new(|| Err(Exceptions::NOT_FOUND));
    let mut image = wide_bitmap();
    let result = rxing::Reader::decode_with_hints(&mut reader, &mut image, &try_harder()).unwrap();

    assert_eq!(result.getText(), "rotated");
    assert_eq!(reader.calls.get(), 2);
    assert!(matches!(
        result
            .getRXingResultMetadata()
            .get(&RXingResultMetadataType::ORIENTATION),
        Some(RXingResultMetadataValue::Orientation(270))
    ));
    // Rotated image is 20 wide x 40 tall; (x, y) = (1, 2) maps to (40 - 2 - 1, 1).
    assert_eq!(result.getPoints(), &[Point::new(37.0, 1.0)]);
}

#[test]
fn no_rotation_without_try_harder() {
    let mut reader = ScriptedReader::new(|| Err(Exceptions::NOT_FOUND));
    let err = rxing::Reader::decode(&mut reader, &mut wide_bitmap()).unwrap_err();
    assert!(matches!(err, Exceptions::NotFoundException(_)));
    assert_eq!(reader.calls.get(), 1);
}

#[test]
fn other_errors_are_returned_without_rotating() {
    let mut reader = ScriptedReader::new(|| Err(Exceptions::CHECKSUM));
    let err = rxing::Reader::decode_with_hints(&mut reader, &mut wide_bitmap(), &try_harder())
        .unwrap_err();
    assert!(matches!(err, Exceptions::ChecksumException(_)), "{err:?}");
    assert_eq!(reader.calls.get(), 1);
}

/// A luminance source that claims rotation support but fails to rotate.
struct BrokenRotation(Vec<u8>);

impl LuminanceSource for BrokenRotation {
    const SUPPORTS_ROTATION: bool = true;

    fn get_row(&self, y: usize) -> Option<Cow<'_, [u8]>> {
        self.0.get(y * 40..(y + 1) * 40).map(Cow::Borrowed)
    }
    fn get_matrix(&self) -> Cow<'_, [u8]> {
        Cow::Borrowed(&self.0)
    }
    fn get_width(&self) -> usize {
        40
    }
    fn get_height(&self) -> usize {
        20
    }
    fn invert(&mut self) {}
    // rotate_counter_clockwise keeps the trait default, which returns an error.
}

#[test]
fn failed_rotation_is_an_error_not_a_panic() {
    let mut reader = ScriptedReader::new(|| Err(Exceptions::NOT_FOUND));
    let mut image = BinaryBitmap::new(HybridBinarizer::new(BrokenRotation(vec![255; 800])));
    let err = rxing::Reader::decode_with_hints(&mut reader, &mut image, &try_harder()).unwrap_err();
    assert!(
        matches!(err, Exceptions::UnsupportedOperationException(_)),
        "{err:?}"
    );
}
