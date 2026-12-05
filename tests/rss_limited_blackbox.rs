#![cfg(all(feature = "image", feature = "oned", feature = "decoders"))]

//! GS1 DataBar Limited. The images in `rsslimited-1` were made with bwip-js 4.11.4 (MIT), with
//! `paddingwidth: 12, paddingheight: 12, backgroundcolor: 'FFFFFF'`:
//!
//! 1. `databarlimited`, `(01)09506000134352`, scale 4;
//! 2. `databarlimited`, `(01)15012345678907`, scale 4: indicator digit 1;
//! 3. `databarlimited`, `(01)09506000134352`, `linkage: true`, scale 4;
//! 4. `databarlimitedcomposite`, `(01)09506000134352|(10)ABC123`, scale 4;
//! 5. `databarlimited`, `(01)15012345678907`, scale 2;
//! 6. `databarlimited`, `(01)00000000000017`, scale 3: the smallest value;
//! 7. `databarlimited`, `(01)19999999999991`, scale 3: the largest value;
//! 8. `databarlimited`, `(01)15012345678907`, scale 1: one pixel per module.

use std::collections::HashSet;

use rxing::{
    BarcodeFormat, BinaryBitmap, BufferedImageLuminanceSource, DecodeHintValue, DecodeHints,
    Exceptions, MultiFormatReader, RXingResultMetadataType, RXingResultMetadataValue, Reader,
    common::HybridBinarizer,
    oned::{OneDReader, rss::RSSLimitedReader},
    point,
};

mod common;

const IMAGE_1: &str = "test_resources/blackbox/rsslimited-1/1.png";

#[cfg(feature = "image_formats")]
#[test]
fn rss_limited_black_box1_test_case() {
    let mut tester = common::AbstractBlackBoxTestCase::new(
        "test_resources/blackbox/rsslimited-1",
        MultiFormatReader::default(),
        BarcodeFormat::RSS_LIMITED,
    );

    tester.add_test(8, 8, 0.0);
    tester.add_test(8, 8, 180.0);

    tester.test_black_box()
}

fn bitmap(path: &str) -> BinaryBitmap<HybridBinarizer<BufferedImageLuminanceSource>> {
    let image = image::open(path).expect("image must open");
    BinaryBitmap::new(HybridBinarizer::new(BufferedImageLuminanceSource::new(
        image,
    )))
}

/// Like the RSS-14 reader, the reader reports a symbol only once it has read it on two rows.
#[cfg(feature = "image_formats")]
#[test]
fn rss_limited_reports_a_symbol_read_on_two_rows() {
    // the symbol spans rows 48 to 88 and columns 48 to 339 of the 388 x 137 image
    let mut bitmap = bitmap(IMAGE_1);
    let row = bitmap.get_black_row(68).expect("row 68").into_owned();
    let hints = DecodeHints::default();
    let mut reader = RSSLimitedReader::default();

    assert!(matches!(
        reader.decode_row(68, &row, &hints),
        Err(Exceptions::NotFoundException(_))
    ));
    let result = reader
        .decode_row(68, &row, &hints)
        .expect("the second row reports the symbol");

    assert_eq!(result.getText(), "09506000134352");
    assert_eq!(result.getBarcodeFormat(), &BarcodeFormat::RSS_LIMITED);
    assert_eq!(result.getPoints(), &[point(48.0, 68.0), point(339.0, 68.0)]);
    assert_eq!(
        result
            .getRXingResultMetadata()
            .get(&RXingResultMetadataType::SYMBOLOGY_IDENTIFIER),
        Some(&RXingResultMetadataValue::SymbologyIdentifier(
            "]e0".to_owned()
        ))
    );

    reader.reset();
    assert!(matches!(
        reader.decode_row(68, &row, &hints),
        Err(Exceptions::NotFoundException(_))
    ));
    assert_eq!(
        reader
            .decode(&mut bitmap)
            .expect("decodes the whole image")
            .getText(),
        "09506000134352"
    );
}

#[cfg(feature = "image_formats")]
#[test]
fn rss_limited_is_read_only_when_its_format_is_possible() {
    let hints = |format| {
        DecodeHints::default().with(DecodeHintValue::PossibleFormats(HashSet::from([format])))
    };

    let result = MultiFormatReader::default()
        .decode_with_hints(&mut bitmap(IMAGE_1), &hints(BarcodeFormat::RSS_LIMITED))
        .expect("RSS_LIMITED is possible");
    assert_eq!(result.getBarcodeFormat(), &BarcodeFormat::RSS_LIMITED);
    assert_eq!(result.getText(), "09506000134352");

    let result = MultiFormatReader::default()
        .decode_with_hints(&mut bitmap(IMAGE_1), &hints(BarcodeFormat::RSS_14));
    assert!(result.is_err(), "read as {result:?}");
}

#[test]
fn rss_limited_format_names() {
    assert_eq!(BarcodeFormat::RSS_LIMITED.to_string(), "rss limited");
    assert_eq!(
        BarcodeFormat::from(BarcodeFormat::RSS_LIMITED.to_string()),
        BarcodeFormat::RSS_LIMITED
    );
    assert_eq!(
        BarcodeFormat::from("GS1 DataBar Limited"),
        BarcodeFormat::RSS_LIMITED
    );
    assert_eq!(
        BarcodeFormat::from("rss_limited"),
        BarcodeFormat::RSS_LIMITED
    );
}
