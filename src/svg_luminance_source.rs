use std::borrow::Cow;

use crate::common::Result;
use crate::{BufferedImageLuminanceSource, Exceptions, LuminanceSource};
use image::{DynamicImage, RgbaImage};
use resvg::{self, usvg::Options};

const MAX_SVG_DIMENSION: u32 = 16_384;
const MAX_SVG_PIXELS: u64 = 64_000_000;

/// A [`LuminanceSource`] that renders an SVG image, composited on white. Requires the `svg_read`
/// feature.
pub struct SVGLuminanceSource(BufferedImageLuminanceSource);

impl LuminanceSource for SVGLuminanceSource {
    const SUPPORTS_CROP: bool = BufferedImageLuminanceSource::SUPPORTS_CROP;
    const SUPPORTS_ROTATION: bool = BufferedImageLuminanceSource::SUPPORTS_ROTATION;

    fn get_row(&'_ self, y: usize) -> Option<Cow<'_, [u8]>> {
        self.0.get_row(y)
    }

    fn get_column(&self, x: usize) -> Cow<'_, [u8]> {
        self.0.get_column(x)
    }

    fn get_matrix(&self) -> Cow<'_, [u8]> {
        self.0.get_matrix()
    }

    fn get_width(&self) -> usize {
        self.0.get_width()
    }

    fn get_height(&self) -> usize {
        self.0.get_height()
    }

    fn is_crop_supported(&self) -> bool {
        self.0.is_crop_supported()
    }

    fn crop(&self, left: usize, top: usize, width: usize, height: usize) -> Result<Self> {
        self.0.crop(left, top, width, height).map(Self)
    }

    fn is_rotate_supported(&self) -> bool {
        self.0.is_rotate_supported()
    }

    fn invert(&mut self) {
        self.0.invert()
    }

    fn rotate_counter_clockwise(&self) -> Result<Self> {
        self.0.rotate_counter_clockwise().map(Self)
    }

    fn rotate_counter_clockwise_45(&self) -> Result<Self> {
        self.0.rotate_counter_clockwise_45().map(Self)
    }

    fn get_luma8_point(&self, x: usize, y: usize) -> u8 {
        self.0.get_luma8_point(x, y)
    }
}

impl SVGLuminanceSource {
    /// Renders `svg_data` at its own size. Returns `Exceptions::FORMAT` if the data is not valid SVG,
    /// or if the image is empty or larger than 16384 pixels on a side or 64 million pixels in all.
    pub fn new(svg_data: &[u8]) -> Result<Self> {
        // Load the SVG file
        let tree = resvg::usvg::Tree::from_data(svg_data, &Options::default())
            .map_err(|err| Exceptions::format_with(format!("could not parse svg data: {err}")))?;

        let raw_w = tree.size().width();
        let raw_h = tree.size().height();
        if !raw_w.is_finite() || !raw_h.is_finite() || raw_w <= 0.0 || raw_h <= 0.0 {
            return Err(Exceptions::format_with("invalid svg dimensions"));
        }
        let width = raw_w.ceil() as u32;
        let height = raw_h.ceil() as u32;
        if width > MAX_SVG_DIMENSION
            || height > MAX_SVG_DIMENSION
            || (width as u64).saturating_mul(height as u64) > MAX_SVG_PIXELS
        {
            return Err(Exceptions::format_with("svg dimensions exceed limit"));
        }

        let Some(mut pixmap) = resvg::tiny_skia::Pixmap::new(width, height) else {
            return Err(Exceptions::format_with("could not create pixmap"));
        };
        // Composite against opaque white so transparent backgrounds stay white and
        // premultiplied RGBA matches straight RGBA without darkening anti-aliased edges.
        pixmap.fill(resvg::tiny_skia::Color::WHITE);

        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::default(),
            &mut pixmap.as_mut(),
        );

        let Some(buffer) = RgbaImage::from_raw(width, height, pixmap.take()) else {
            return Err(Exceptions::format_with("could not create image buffer"));
        };

        Ok(Self(BufferedImageLuminanceSource::new(DynamicImage::from(
            buffer,
        ))))
    }
}
