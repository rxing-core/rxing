//! Convenience functions for the common cases: decoding barcodes from files, image buffers,
//! decoded images or raw grayscale pixels, and saving encoded barcodes to files.
//!
#![cfg_attr(
    feature = "decoders",
    doc = r#"
Every `detect_*` function turns on [`TryHarder`](crate::DecodeHints::TryHarder) by default,
favoring accuracy over speed. Use a [reader](crate::Reader) directly for full control.
"#
)]

use std::{io::Write, path::PathBuf};

#[cfg(feature = "decoders")]
use std::collections::HashSet;

#[cfg(feature = "image")]
use image::DynamicImage;

use crate::{
    Exceptions,
    common::{BitMatrix, Result},
};

#[cfg(feature = "decoders")]
use crate::{
    BarcodeFormat, BinaryBitmap, DecodeHints, FilteredImageReader, Luma8LuminanceSource,
    MultiFormatReader, RXingResult, Reader, common::HybridBinarizer,
};

#[cfg(all(feature = "multi_barcode_readers", feature = "decoders"))]
use crate::{
    MultiUseMultiFormatReader,
    multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader},
};

#[cfg(all(feature = "image", feature = "decoders"))]
use crate::BufferedImageLuminanceSource;

/// Decodes the first barcode found in an SVG file. Requires the `svg_read` feature.
///
/// If `barcode_type` is given, only that format is searched for; otherwise every format compiled
/// into the crate is tried. Turns on [`TryHarder`](DecodeHints::TryHarder) unless it is already
/// set.
///
/// See [`detect_in_svg_with_hints`] to pass hints.
#[cfg(all(feature = "svg_read", feature = "decoders"))]
pub fn detect_in_svg(file_name: &str, barcode_type: Option<BarcodeFormat>) -> Result<RXingResult> {
    detect_in_svg_with_hints(file_name, barcode_type, &mut DecodeHints::default())
}

/// Like [`detect_in_svg`], with decode hints.
///
/// `hints` is updated in place: `barcode_type`, if given, becomes its
/// [`PossibleFormats`](DecodeHints::PossibleFormats), and `TryHarder` is set to `true` if it was
/// unset.
#[cfg(all(feature = "svg_read", feature = "decoders"))]
pub fn detect_in_svg_with_hints(
    file_name: &str,
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    use crate::SVGLuminanceSource;

    let svg_data = std::fs::read(file_name).map_err(|err| {
        Exceptions::illegal_argument_with(format!("file '{file_name}' cannot be read: {err}"))
    })?;

    let mut multi_format_reader = MultiFormatReader::default();

    if let Some(bc_type) = barcode_type {
        hints.PossibleFormats = Some(HashSet::from([bc_type]));
    }

    hints.TryHarder = hints.TryHarder.or(Some(true));

    multi_format_reader.decode_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(SVGLuminanceSource::new(&svg_data)?)),
        hints,
    )
}

/// Decodes every barcode in an SVG file. Requires the `svg_read` feature.
///
/// Finds every barcode in the image, using [`GenericMultipleBarcodeReader`] over a
/// [`MultiUseMultiFormatReader`]. Returns `Exceptions::NOT_FOUND` if there are none. Turns on
/// [`TryHarder`](DecodeHints::TryHarder) unless it is already set.
#[cfg(all(
    feature = "svg_read",
    feature = "multi_barcode_readers",
    feature = "decoders"
))]
pub fn detect_multiple_in_svg(file_name: &str) -> Result<Vec<RXingResult>> {
    detect_multiple_in_svg_with_hints(file_name, &mut DecodeHints::default())
}

/// Like [`detect_multiple_in_svg`], with decode hints.
///
/// `TryHarder` in `hints` is set to `true` if it was unset.
#[cfg(all(
    feature = "svg_read",
    feature = "multi_barcode_readers",
    feature = "decoders"
))]
pub fn detect_multiple_in_svg_with_hints(
    file_name: &str,
    hints: &mut DecodeHints,
) -> Result<Vec<RXingResult>> {
    use crate::SVGLuminanceSource;

    let svg_data = std::fs::read(file_name).map_err(|err| {
        Exceptions::illegal_argument_with(format!("file '{file_name}' cannot be read: {err}"))
    })?;

    let multi_format_reader = MultiUseMultiFormatReader::default();
    let mut scanner = GenericMultipleBarcodeReader::new(multi_format_reader);

    hints.TryHarder = hints.TryHarder.or(Some(true));

    scanner.decode_multiple_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(SVGLuminanceSource::new(&svg_data)?)),
        hints,
    )
}

/// Decodes the first barcode found in an image file.
///
/// The file can be any format the `image` crate reads with the enabled `image_formats`. If
/// `barcode_type` is given, only that format is searched for; otherwise every format compiled into
/// the crate is tried. Turns on [`TryHarder`](DecodeHints::TryHarder) unless it is already set.
///
/// Returns `Exceptions::ILLEGAL_ARGUMENT` if the file cannot be opened, and `Exceptions::NOT_FOUND`
/// if no barcode is found.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_file(file_name: &str, barcode_type: Option<BarcodeFormat>) -> Result<RXingResult> {
    detect_in_file_with_hints(file_name, barcode_type, &mut DecodeHints::default())
}

/// Like [`detect_in_file`], with decode hints.
///
/// `hints` is updated in place: `barcode_type`, if given, becomes its
/// [`PossibleFormats`](DecodeHints::PossibleFormats), and `TryHarder` is set to `true` if it was
/// unset.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_file_with_hints(
    file_name: &str,
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    let img = image::open(file_name).map_err(|err| {
        Exceptions::illegal_argument_with(format!("file '{file_name}' cannot be opened: {err}"))
    })?;
    detect_in_image_with_hints(img, barcode_type, hints)
}

/// Decodes the first barcode found in an encoded image held in memory, such as the bytes of a PNG
/// or JPEG file.
///
/// If `barcode_type` is given, only that format is searched for; otherwise every format compiled
/// into the crate is tried. Turns on [`TryHarder`](DecodeHints::TryHarder) unless it is already
/// set.
///
/// Returns `Exceptions::ILLEGAL_ARGUMENT` if the bytes are not a readable image.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_buffer(buffer: &[u8], barcode_type: Option<BarcodeFormat>) -> Result<RXingResult> {
    detect_in_buffer_with_hints(buffer, barcode_type, &mut DecodeHints::default())
}

/// Like [`detect_in_buffer`], with decode hints.
///
/// `hints` is updated in place: `barcode_type`, if given, becomes its
/// [`PossibleFormats`](DecodeHints::PossibleFormats), and `TryHarder` is set to `true` if it was
/// unset.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_buffer_with_hints(
    buffer: &[u8],
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    let img = image::load_from_memory(buffer).map_err(|err| {
        Exceptions::illegal_argument_with(format!("buffer cannot be loaded as image: {err}"))
    })?;
    detect_in_image_with_hints(img, barcode_type, hints)
}

/// Decodes the first barcode found in a decoded [`DynamicImage`].
///
/// If `barcode_type` is given, only that format is searched for; otherwise every format compiled
/// into the crate is tried. Turns on [`TryHarder`](DecodeHints::TryHarder) unless it is already
/// set.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_image(
    img: DynamicImage,
    barcode_type: Option<BarcodeFormat>,
) -> Result<RXingResult> {
    detect_in_image_with_hints(img, barcode_type, &mut DecodeHints::default())
}

/// Like [`detect_in_image`], with decode hints.
///
/// `hints` is updated in place: `barcode_type`, if given, becomes its
/// [`PossibleFormats`](DecodeHints::PossibleFormats), and `TryHarder` is set to `true` if it was
/// unset.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_image_with_hints(
    img: DynamicImage,
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    let mut multi_format_reader = MultiFormatReader::default();

    if let Some(bc_type) = barcode_type {
        hints.PossibleFormats = Some(HashSet::from([bc_type]));
    }

    hints.TryHarder = hints.TryHarder.or(Some(true));

    multi_format_reader.decode_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(BufferedImageLuminanceSource::new(img))),
        hints,
    )
}

/// Like [`detect_in_file`], but more thorough.
///
/// Decodes through [`FilteredImageReader`], which also tries downscaled and upscaled copies of the
/// image, each with and without a morphological close. Slower, but finds barcodes that are very
/// large, very small or noisy in the frame.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_file_filtered(
    file_name: &str,
    barcode_type: Option<BarcodeFormat>,
) -> Result<RXingResult> {
    detect_in_file_filtered_with_hints(file_name, barcode_type, &mut DecodeHints::default())
}

/// Like [`detect_in_file_filtered`], with decode hints.
///
/// `hints` is updated in place: `barcode_type`, if given, becomes its
/// [`PossibleFormats`](DecodeHints::PossibleFormats), and `TryHarder` is set to `true` if it was
/// unset.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_file_filtered_with_hints(
    file_name: &str,
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    let img = image::open(file_name).map_err(|err| {
        Exceptions::illegal_argument_with(format!("file '{file_name}' cannot be opened: {err}"))
    })?;
    detect_in_image_filtered_with_hints(img, barcode_type, hints)
}

/// Like [`detect_in_image`], but more thorough.
///
/// Decodes through [`FilteredImageReader`], which also tries downscaled and upscaled copies of the
/// image, each with and without a morphological close. Slower, but finds barcodes that are very
/// large, very small or noisy in the frame.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_image_filtered(
    img: DynamicImage,
    barcode_type: Option<BarcodeFormat>,
) -> Result<RXingResult> {
    detect_in_image_filtered_with_hints(img, barcode_type, &mut DecodeHints::default())
}

/// Like [`detect_in_image_filtered`], with decode hints.
///
/// `hints` is updated in place: `barcode_type`, if given, becomes its
/// [`PossibleFormats`](DecodeHints::PossibleFormats), and `TryHarder` is set to `true` if it was
/// unset.
#[cfg(all(feature = "image", feature = "decoders"))]
pub fn detect_in_image_filtered_with_hints(
    img: DynamicImage,
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    let mut multi_format_reader = FilteredImageReader::new(MultiFormatReader::default());

    if let Some(bc_type) = barcode_type {
        hints.PossibleFormats = Some(HashSet::from([bc_type]));
    }

    hints.TryHarder = hints.TryHarder.or(Some(true));

    multi_format_reader.decode_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(BufferedImageLuminanceSource::new(img))),
        hints,
    )
}

/// Decodes every barcode in an image file.
///
/// Finds every barcode in the image, using [`GenericMultipleBarcodeReader`] over a
/// [`MultiUseMultiFormatReader`]. Returns `Exceptions::NOT_FOUND` if there are none. Turns on
/// [`TryHarder`](DecodeHints::TryHarder) unless it is already set.
///
/// Returns `Exceptions::RUNTIME` if the file cannot be opened.
#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "decoders"
))]
pub fn detect_multiple_in_file(file_name: &str) -> Result<Vec<RXingResult>> {
    detect_multiple_in_file_with_hints(file_name, &mut DecodeHints::default())
}

/// Like [`detect_multiple_in_file`], with decode hints.
///
/// `TryHarder` in `hints` is set to `true` if it was unset.
#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "decoders"
))]
pub fn detect_multiple_in_file_with_hints(
    file_name: &str,
    hints: &mut DecodeHints,
) -> Result<Vec<RXingResult>> {
    let img = image::open(file_name)
        .map_err(|e| Exceptions::runtime_with(format!("couldn't read {file_name}: {e}")))?;
    detect_multiple_in_image_with_hints(img, hints)
}

/// Decodes every barcode in an encoded image held in memory, such as the bytes of a PNG or JPEG
/// file.
///
/// Finds every barcode in the image, using [`GenericMultipleBarcodeReader`] over a
/// [`MultiUseMultiFormatReader`]. Returns `Exceptions::NOT_FOUND` if there are none. Turns on
/// [`TryHarder`](DecodeHints::TryHarder) unless it is already set.
///
/// Returns `Exceptions::RUNTIME` if the bytes are not a readable image.
#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "decoders"
))]
pub fn detect_multiple_in_buffer(buffer: &[u8]) -> Result<Vec<RXingResult>> {
    detect_multiple_in_buffer_with_hints(buffer, &mut DecodeHints::default())
}

/// Like [`detect_multiple_in_buffer`], with decode hints.
///
/// `TryHarder` in `hints` is set to `true` if it was unset.
#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "decoders"
))]
pub fn detect_multiple_in_buffer_with_hints(
    buffer: &[u8],
    hints: &mut DecodeHints,
) -> Result<Vec<RXingResult>> {
    let img = image::load_from_memory(buffer)
        .map_err(|e| Exceptions::runtime_with(format!("couldn't read buffer: {e}")))?;
    detect_multiple_in_image_with_hints(img, hints)
}

/// Decodes every barcode in a decoded [`DynamicImage`].
///
/// Finds every barcode in the image, using [`GenericMultipleBarcodeReader`] over a
/// [`MultiUseMultiFormatReader`]. Returns `Exceptions::NOT_FOUND` if there are none. Turns on
/// [`TryHarder`](DecodeHints::TryHarder) unless it is already set.
#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "decoders"
))]
pub fn detect_multiple_in_image(img: DynamicImage) -> Result<Vec<RXingResult>> {
    detect_multiple_in_image_with_hints(img, &mut DecodeHints::default())
}

/// Like [`detect_multiple_in_image`], with decode hints.
///
/// `TryHarder` in `hints` is set to `true` if it was unset.
#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "decoders"
))]
pub fn detect_multiple_in_image_with_hints(
    img: DynamicImage,
    hints: &mut DecodeHints,
) -> Result<Vec<RXingResult>> {
    let multi_format_reader = MultiUseMultiFormatReader::default();
    let mut scanner = GenericMultipleBarcodeReader::new(multi_format_reader);

    hints.TryHarder = hints.TryHarder.or(Some(true));

    scanner.decode_multiple_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(BufferedImageLuminanceSource::new(img))),
        hints,
    )
}

/// Decodes the first barcode found in raw grayscale pixels. Works without the `image` feature.
///
/// `luma` holds 8-bit grayscale pixels, one byte per pixel in row-major order, so its length must
/// be `width * height`. Returns `Exceptions::ILLEGAL_ARGUMENT` if either dimension is 0.
///
/// If `barcode_type` is given, only that format is searched for; otherwise every format compiled
/// into the crate is tried. Turns on [`TryHarder`](DecodeHints::TryHarder) unless it is already
/// set. To decode a buffer you do not want to give up, use [`detect_in_luma_slice`].
#[cfg(feature = "decoders")]
pub fn detect_in_luma(
    luma: Vec<u8>,
    width: u32,
    height: u32,
    barcode_type: Option<BarcodeFormat>,
) -> Result<RXingResult> {
    detect_in_luma_with_hints(
        luma,
        width,
        height,
        barcode_type,
        &mut DecodeHints::default(),
    )
}

/// Like [`detect_in_luma`], with decode hints.
///
/// `hints` is updated in place: `barcode_type`, if given, becomes its
/// [`PossibleFormats`](DecodeHints::PossibleFormats), and `TryHarder` is set to `true` if it was
/// unset.
#[cfg(feature = "decoders")]
pub fn detect_in_luma_with_hints(
    luma: Vec<u8>,
    width: u32,
    height: u32,
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    if width == 0 || height == 0 {
        return Err(Exceptions::illegal_argument_with(
            "Both dimensions must be greater than 0",
        ));
    }
    let mut multi_format_reader = MultiFormatReader::default();

    if let Some(bc_type) = barcode_type {
        hints.PossibleFormats = Some(HashSet::from([bc_type]));
    }

    hints.TryHarder = hints.TryHarder.or(Some(true));

    multi_format_reader.decode_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(Luma8LuminanceSource::new(
            luma, width, height,
        )?)),
        hints,
    )
}

/// Decode a barcode from a borrowed luma8 buffer without copying it.
/// Zero-copy counterpart of [`detect_in_luma`].
#[cfg(feature = "decoders")]
pub fn detect_in_luma_slice(
    luma: &[u8],
    width: u32,
    height: u32,
    barcode_type: Option<BarcodeFormat>,
) -> Result<RXingResult> {
    detect_in_luma_slice_with_hints(
        luma,
        width,
        height,
        barcode_type,
        &mut DecodeHints::default(),
    )
}

/// Decode a barcode from a borrowed luma8 buffer without copying it.
/// Zero-copy counterpart of [`detect_in_luma_with_hints`].
#[cfg(feature = "decoders")]
pub fn detect_in_luma_slice_with_hints(
    luma: &[u8],
    width: u32,
    height: u32,
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    if width == 0 || height == 0 {
        return Err(Exceptions::illegal_argument_with(
            "Both dimensions must be greater than 0",
        ));
    }
    let mut multi_format_reader = MultiFormatReader::default();

    if let Some(bc_type) = barcode_type {
        hints.PossibleFormats = Some(HashSet::from([bc_type]));
    }

    hints.TryHarder = hints.TryHarder.or(Some(true));

    multi_format_reader.decode_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(crate::Luma8Source::new_with_slice(
            luma, width, height,
        )?)),
        hints,
    )
}

/// Like [`detect_in_luma`], but more thorough.
///
/// Decodes through [`FilteredImageReader`], which also tries downscaled and upscaled copies of the
/// image, each with and without a morphological close. Slower, but finds barcodes that are very
/// large, very small or noisy in the frame.
#[cfg(feature = "decoders")]
pub fn detect_in_luma_filtered(
    luma: Vec<u8>,
    width: u32,
    height: u32,
    barcode_type: Option<BarcodeFormat>,
) -> Result<RXingResult> {
    crate::helpers::detect_in_luma_filtered_with_hints(
        luma,
        width,
        height,
        barcode_type,
        &mut DecodeHints::default(),
    )
}

/// Like [`detect_in_luma_filtered`], with decode hints.
///
/// `hints` is updated in place: `barcode_type`, if given, becomes its
/// [`PossibleFormats`](DecodeHints::PossibleFormats), and `TryHarder` is set to `true` if it was
/// unset.
#[cfg(feature = "decoders")]
pub fn detect_in_luma_filtered_with_hints(
    luma: Vec<u8>,
    width: u32,
    height: u32,
    barcode_type: Option<BarcodeFormat>,
    hints: &mut DecodeHints,
) -> Result<RXingResult> {
    if width == 0 || height == 0 {
        return Err(Exceptions::illegal_argument_with(
            "Both dimensions must be greater than 0",
        ));
    }
    let mut multi_format_reader = FilteredImageReader::new(MultiFormatReader::default());

    if let Some(bc_type) = barcode_type {
        hints.PossibleFormats = Some(HashSet::from([bc_type]));
    }

    hints.TryHarder = hints.TryHarder.or(Some(true));

    multi_format_reader.decode_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(Luma8LuminanceSource::new(
            luma, width, height,
        )?)),
        hints,
    )
}

/// Decodes every barcode in raw grayscale pixels.
///
/// `luma` holds 8-bit grayscale pixels, one byte per pixel in row-major order, so its length must
/// be `width * height`. Returns `Exceptions::ILLEGAL_ARGUMENT` if either dimension is 0.
///
/// Finds every barcode in the image, using [`GenericMultipleBarcodeReader`] over a
/// [`MultiUseMultiFormatReader`]. Returns `Exceptions::NOT_FOUND` if there are none. Turns on
/// [`TryHarder`](DecodeHints::TryHarder) unless it is already set.
#[cfg(all(feature = "multi_barcode_readers", feature = "decoders"))]
pub fn detect_multiple_in_luma(luma: Vec<u8>, width: u32, height: u32) -> Result<Vec<RXingResult>> {
    detect_multiple_in_luma_with_hints(luma, width, height, &mut DecodeHints::default())
}

/// Like [`detect_multiple_in_luma`], with decode hints.
///
/// `TryHarder` in `hints` is set to `true` if it was unset.
#[cfg(all(feature = "multi_barcode_readers", feature = "decoders"))]
pub fn detect_multiple_in_luma_with_hints(
    luma: Vec<u8>,
    width: u32,
    height: u32,
    hints: &mut DecodeHints,
) -> Result<Vec<RXingResult>> {
    if width == 0 || height == 0 {
        return Err(Exceptions::illegal_argument_with(
            "Both dimensions must be greater than 0",
        ));
    }
    let multi_format_reader = MultiUseMultiFormatReader::default();
    let mut scanner = GenericMultipleBarcodeReader::new(multi_format_reader);

    hints.TryHarder = hints.TryHarder.or(Some(true));

    scanner.decode_multiple_with_hints(
        &mut BinaryBitmap::new(HybridBinarizer::new(Luma8LuminanceSource::new(
            luma, width, height,
        )?)),
        hints,
    )
}

/// Saves a barcode as an image file. The format comes from the file extension, using any format the
/// `image` crate can write. Dark modules are black and light ones white, one pixel per element of
/// the matrix.
///
/// Returns `Exceptions::ILLEGAL_ARGUMENT` if the file cannot be written.
#[cfg(feature = "image")]
pub fn save_image(file_name: &str, bit_matrix: &BitMatrix) -> Result<()> {
    let image: image::DynamicImage = bit_matrix.into();
    match image.save(file_name) {
        Ok(_) => Ok(()),
        Err(err) => Err(Exceptions::illegal_argument_with(format!(
            "could not save file '{file_name}': {err}"
        ))),
    }
}

/// Saves a barcode as an SVG file. Requires the `svg_write` feature.
///
/// Returns `Exceptions::ILLEGAL_ARGUMENT` if the file cannot be written.
#[cfg(feature = "svg_write")]
pub fn save_svg(file_name: &str, bit_matrix: &BitMatrix) -> Result<()> {
    let svg: svg::Document = bit_matrix.into();

    match svg::save(file_name, &svg) {
        Ok(_) => Ok(()),
        Err(err) => Err(Exceptions::illegal_argument_with(format!(
            "could not save file '{file_name}': {err}"
        ))),
    }
}

/// Saves a barcode, choosing the output from the file extension:
///
/// - `.svg`: an SVG file, with the `svg_write` feature (see `save_svg`).
/// - any other extension except `.txt`: an image file, with the `image` feature (see
///   `save_image`).
/// - `.txt`, no extension, or a type whose feature is off: the matrix as text, `X` for dark modules
///   (see [`BitMatrix`]'s `Display`).
///
/// Returns `Exceptions::ILLEGAL_ARGUMENT` if the file cannot be written.
pub fn save_file(file_name: &str, bit_matrix: &BitMatrix) -> Result<()> {
    let path = PathBuf::from(file_name);

    #[allow(unused_variables)]
    let ext: String = if let Some(e) = path.extension() {
        e.to_string_lossy().to_string()
    } else {
        String::default()
    };

    #[cfg(feature = "svg_write")]
    if ext.eq_ignore_ascii_case("svg") {
        return save_svg(file_name, bit_matrix);
    }

    #[cfg(feature = "image")]
    if !ext.is_empty() && !ext.eq_ignore_ascii_case("txt") {
        return save_image(file_name, bit_matrix);
    }

    let result_tester = || -> std::io::Result<_> {
        let file = std::fs::File::create(path)?;
        let mut output = std::io::BufWriter::new(file);
        output.write_all(bit_matrix.to_string().as_bytes())?;
        output.flush()?;
        Ok(())
    };

    match result_tester() {
        Ok(_) => Ok(()),
        Err(err) => Err(Exceptions::illegal_argument_with(format!(
            "could not write to '{file_name}': {err}"
        ))),
    }
}
