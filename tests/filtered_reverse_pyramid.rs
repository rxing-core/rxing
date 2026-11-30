#![cfg(all(feature = "encoders", feature = "decoders", feature = "qrcode"))]

use rxing::{
    BarcodeFormat, BinaryBitmap, DecodeHints, FilteredImageReader, Luma8LuminanceSource,
    MultiFormatWriter, RXingResultMetadataType, RXingResultMetadataValue, Reader, Writer,
    common::HybridBinarizer, qrcode::QRCodeReader,
};

/// Decode a large rendered QR code through `FilteredImageReader` and report
/// which pyramid layer resolution produced the result.
fn decoded_resolution(hints: &DecodeHints) -> (usize, usize) {
    let content = "reverse pyramid layers";
    let bits = MultiFormatWriter
        .encode(content, &BarcodeFormat::QR_CODE, 1800, 1800)
        .expect("encode succeeds");
    let (w, h) = (bits.width(), bits.height());
    let mut luma = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            luma.push(if bits.get(x, y) { 0u8 } else { 255u8 });
        }
    }
    let source = Luma8LuminanceSource::new(luma, w, h).expect("valid dimensions");
    let mut image = BinaryBitmap::new(HybridBinarizer::new(source));
    let mut reader = FilteredImageReader::new(QRCodeReader {});
    let result = reader
        .decode_with_hints(&mut image, hints)
        .expect("decode succeeds");
    assert_eq!(result.getText(), content);
    match result
        .getRXingResultMetadata()
        .get(&RXingResultMetadataType::FILTERED_RESOLUTION)
    {
        Some(RXingResultMetadataValue::FilteredResolution(res)) => *res,
        other => panic!("missing FILTERED_RESOLUTION metadata: {other:?}"),
    }
}

#[test]
fn default_order_decodes_full_resolution_first() {
    assert_eq!(decoded_resolution(&DecodeHints::default()), (1800, 1800));
}

#[test]
fn reverse_pyramid_layers_hint_decodes_smallest_layer_first() {
    let hints = DecodeHints {
        ReversePyramidLayers: Some(true),
        ..Default::default()
    };
    let (w, h) = decoded_resolution(&hints);
    // 1800 -> 600 -> 200: the smallest layer is tried first
    assert_eq!((w, h), (200, 200));
}
