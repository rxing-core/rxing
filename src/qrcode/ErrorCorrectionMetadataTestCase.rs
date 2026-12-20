use crate::{
    BarcodeFormat, BinaryBitmap, ErrorCorrectionBlock, Luma8LuminanceSource, RXingResult,
    RXingResultMetadataType, RXingResultMetadataValue, Reader,
    common::{BitMatrix, HybridBinarizer},
    helpers,
    qrcode::{
        QRCodeReader, common::ErrorCorrectionLevel, cpp_port, decoder::qrcode_decoder, encoder,
    },
};

/// Version 1-L "HELLO" with 2 data codewords and 1 bit of each format information copy damaged.
fn damaged_symbol() -> BitMatrix {
    let code = encoder::qrcode_encoder::encode("HELLO", ErrorCorrectionLevel::L).expect("encode");
    let matrix = code.getMatrix().as_ref().expect("matrix");
    let size = matrix.getWidth();
    assert_eq!(size, 21);
    let mut bits = BitMatrix::with_single_dimension(size).expect("bit matrix");
    for y in 0..size {
        for x in 0..size {
            if matrix.get(x, y) == 1 {
                bits.set(x, y);
            }
        }
    }
    // Codewords 1 and 2 sit in columns 19 and 20, rows 17 to 20 and 13 to 16.
    bits.flip_coords(20, 20);
    bits.flip_coords(20, 16);
    // Bit 14 of both format information copies.
    bits.flip_coords(0, 8);
    bits.flip_coords(8, 20);
    bits
}

const BLOCKS: [ErrorCorrectionBlock; 1] = [ErrorCorrectionBlock {
    data_codewords: 19,
    error_correction_codewords: 7,
    errors_corrected: 2,
}];

#[test]
fn qrcode_decoder_counts_errors() {
    let result = qrcode_decoder::decode_bitmatrix(&damaged_symbol()).expect("decode");
    assert_eq!(result.getText(), "HELLO");
    assert_eq!(result.getErrorsCorrected(), 2);
    assert_eq!(result.getErrorCorrectionBlocks(), BLOCKS);
    assert_eq!(result.getFormatInformationErrors(), Some(1));
}

#[test]
fn cpp_port_decoder_counts_errors() {
    let result = cpp_port::decoder::Decode(&damaged_symbol()).expect("decode");
    assert_eq!(result.text(), "HELLO");
    assert_eq!(result.errorsCorrected(), 2);
    assert_eq!(result.errorCorrectionBlocks(), BLOCKS);
    assert_eq!(result.formatInformationErrors(), Some(1));
}

/// The damaged symbol at 4 pixels a module, with a quiet zone of 4 modules.
fn damaged_image() -> (Vec<u8>, u32) {
    const SCALE: u32 = 4;
    const QUIET_ZONE: u32 = 4;
    let bits = damaged_symbol();
    let side = (bits.getWidth() + 2 * QUIET_ZONE) * SCALE;
    let mut luma = vec![255u8; (side * side) as usize];
    for y in 0..side {
        for x in 0..side {
            let (mx, my) = (x / SCALE, y / SCALE);
            if (QUIET_ZONE..QUIET_ZONE + bits.getWidth()).contains(&mx)
                && (QUIET_ZONE..QUIET_ZONE + bits.getWidth()).contains(&my)
                && bits.get(mx - QUIET_ZONE, my - QUIET_ZONE)
            {
                luma[(y * side + x) as usize] = 0;
            }
        }
    }
    (luma, side)
}

fn assert_error_metadata(result: &RXingResult) {
    let metadata = result.getRXingResultMetadata();
    assert_eq!(
        metadata.get(&RXingResultMetadataType::ERRORS_CORRECTED),
        Some(&RXingResultMetadataValue::ErrorsCorrected(2))
    );
    assert_eq!(
        metadata.get(&RXingResultMetadataType::ERROR_CORRECTION_BLOCKS),
        Some(&RXingResultMetadataValue::ErrorCorrectionBlocks(
            BLOCKS.to_vec()
        ))
    );
    assert_eq!(
        metadata.get(&RXingResultMetadataType::FORMAT_INFORMATION_ERRORS),
        Some(&RXingResultMetadataValue::FormatInformationErrors(1))
    );
}

#[test]
fn multi_format_reader_puts_error_metadata() {
    let (luma, side) = damaged_image();
    let result =
        helpers::detect_in_luma(luma, side, side, Some(BarcodeFormat::QR_CODE)).expect("detect");
    assert_error_metadata(&result);
}

#[test]
fn qrcode_reader_puts_error_metadata() {
    let (luma, side) = damaged_image();
    let mut image = BinaryBitmap::new(HybridBinarizer::new(
        Luma8LuminanceSource::new(luma, side, side).expect("luma"),
    ));
    let result = QRCodeReader.decode(&mut image).expect("decode");
    assert_error_metadata(&result);
}
