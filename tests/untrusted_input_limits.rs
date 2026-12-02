//! Regression tests for inputs that used to panic or exhaust memory: negative or overflowing
//! writer sizes and margins, and SVG images whose declared size is too large to render.

#![cfg(feature = "encoders")]

use rxing::{BarcodeFormat, EncodeHintValue, EncodeHints, Writer};

/// Encodes with every negative size combination and expects an error each time. Before the
/// checks, a negative size was cast to `u32::MAX` and the render aborted on allocation.
fn assert_negative_sizes_rejected<W: Writer>(
    writer: &mut W,
    contents: &str,
    format: BarcodeFormat,
) {
    for (width, height) in [(-1, 100), (100, -1), (-1, -1), (i32::MIN, i32::MIN)] {
        let result = writer.encode(contents, &format, width, height);
        assert!(result.is_err(), "{format:?} {width}x{height}: {result:?}");
    }
}

fn with_margin(margin: &str) -> EncodeHints {
    EncodeHints::default().with(EncodeHintValue::Margin(margin.to_owned()))
}

#[cfg(feature = "aztec")]
#[test]
fn aztec_writer_rejects_negative_sizes() {
    assert_negative_sizes_rejected(
        &mut rxing::aztec::AztecWriter,
        "rxing",
        BarcodeFormat::AZTEC,
    );
}

#[cfg(feature = "aztec")]
#[test]
fn aztec_writer_rejects_overflowing_margin() {
    let result = rxing::aztec::AztecWriter.encode_with_hints(
        "rxing",
        &BarcodeFormat::AZTEC,
        0,
        0,
        &with_margin(&u32::MAX.to_string()),
    );
    assert!(result.is_err(), "{result:?}");
}

#[cfg(feature = "pdf417")]
#[test]
fn pdf417_writer_rejects_negative_sizes() {
    assert_negative_sizes_rejected(
        &mut rxing::pdf417::PDF417Writer,
        "rxing",
        BarcodeFormat::PDF_417,
    );
}

#[cfg(feature = "qrcode")]
#[test]
fn qr_code_writer_rejects_negative_sizes() {
    assert_negative_sizes_rejected(
        &mut rxing::qrcode::QRCodeWriter,
        "rxing",
        BarcodeFormat::QR_CODE,
    );
}

#[cfg(feature = "qrcode")]
#[test]
fn qr_code_writer_rejects_negative_and_overflowing_margins() {
    for margin in ["-1", &i32::MAX.to_string()] {
        let result = rxing::qrcode::QRCodeWriter.encode_with_hints(
            "rxing",
            &BarcodeFormat::QR_CODE,
            0,
            0,
            &with_margin(margin),
        );
        assert!(result.is_err(), "margin {margin}: {result:?}");
    }
}

#[cfg(feature = "datamatrix")]
#[test]
fn data_matrix_writer_rejects_negative_sizes() {
    assert_negative_sizes_rejected(
        &mut rxing::datamatrix::DataMatrixWriter,
        "rxing",
        BarcodeFormat::DATA_MATRIX,
    );
}

#[cfg(feature = "datamatrix")]
#[test]
fn data_matrix_writer_rejects_overflowing_margin() {
    let result = rxing::datamatrix::DataMatrixWriter.encode_with_hints(
        "rxing",
        &BarcodeFormat::DATA_MATRIX,
        0,
        0,
        &with_margin(&u32::MAX.to_string()),
    );
    assert!(result.is_err(), "{result:?}");
}

/// A few bytes of SVG can declare an image of any size, and rendering allocates the whole
/// pixmap up front.
#[cfg(all(feature = "svg_read", feature = "decoders"))]
#[test]
fn svg_source_rejects_oversized_images() {
    let svg = |w: &str, h: &str| {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"></svg>"#)
    };
    // Too wide or too tall on one side, and within both side limits but over the pixel limit.
    for (w, h) in [
        ("100000", "10"),
        ("10", "100000"),
        ("16384", "16384"),
        ("1e30", "1e30"),
    ] {
        let result = rxing::SVGLuminanceSource::new(svg(w, h).as_bytes());
        assert!(result.is_err(), "{w}x{h} should be rejected");
    }

    let ok = rxing::SVGLuminanceSource::new(svg("200", "100").as_bytes());
    assert!(ok.is_ok(), "{:?}", ok.err());
}
