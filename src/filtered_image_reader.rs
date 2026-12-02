use crate::common::{BitMatrix, HybridBinarizer, Result};
use crate::{
    Binarizer, BinaryBitmap, DecodeHints, Exceptions, Luma8LuminanceSource, Luma8Source,
    LuminanceSource, Reader,
};

/// [`FilteredImageReader`] downscales an image while its longer side is longer than this many
/// pixels.
pub const DEFAULT_DOWNSCALE_THRESHHOLD: usize = 500;
/// Each downscaled layer is this many times smaller than the one before.
pub const DEFAULT_DOWNSCALE_FACTOR: usize = 3;

/// [`FilteredImageReader`] also tries upscaled copies of an image whose shorter side is shorter
/// than this many pixels.
pub const DEFAULT_UPSCALE_THRESHOLD: usize = 150;
/// Each upscaled layer is this many times larger than the one before.
pub const DEFAULT_UPSCALE_FACTOR: u32 = 3;
const MAX_UPSCALE_PIXELS: usize = 64_000_000;

/// Wraps another [`Reader`] and retries it on rescaled and filtered copies of the image, to find
/// barcodes that are very large, very small or noisy in the frame.
///
/// Only the image's luminance is used; the binarizer of the [`BinaryBitmap`] you pass in is
/// ignored. The reader tries, in order, until one decodes:
///
/// 1. The image at full resolution.
/// 2. Copies downscaled by [`DEFAULT_DOWNSCALE_FACTOR`], one after another, while the longer side
///    is above [`DEFAULT_DOWNSCALE_THRESHHOLD`].
/// 3. If the shorter side is below [`DEFAULT_UPSCALE_THRESHOLD`], copies upscaled by
///    [`DEFAULT_UPSCALE_FACTOR`] until the shorter side reaches
///    [`DEFAULT_DOWNSCALE_THRESHHOLD`].
///
/// Each copy is binarized with [`HybridBinarizer`], then tried as is and again after a
/// morphological close ([`BinaryBitmap::close`]), which fills small gaps in the modules.
///
/// The [`ReversePyramidLayers`](crate::DecodeHints::ReversePyramidLayers) hint reverses steps 1
/// and 2, trying the smallest copy first and full resolution last.
///
/// Result points are scaled back to the coordinates of the original image. The result also
/// carries [`FILTERED_CLOSED`](crate::RXingResultMetadataType::FILTERED_CLOSED) and
/// [`FILTERED_RESOLUTION`](crate::RXingResultMetadataType::FILTERED_RESOLUTION) metadata saying
/// which copy decoded.
pub struct FilteredImageReader<R: Reader>(R);

impl<R: Reader> FilteredImageReader<R> {
    /// Wraps `reader`, which decodes each copy of the image.
    pub fn new(reader: R) -> Self {
        Self(reader)
    }

    fn try_decode_layer(
        &mut self,
        layer: Luma8Source<'_>,
        orig_w: usize,
        orig_h: usize,
        hints: &DecodeHints,
    ) -> Option<crate::RXingResult> {
        let layer_w = layer.get_width();
        let layer_h = layer.get_height();
        let mut b = BinaryBitmap::new(HybridBinarizer::new(layer));
        for close in [false, true] {
            if close && b.close().is_err() {
                continue;
            }
            if let Ok(mut res) = self.0.decode_with_hints(&mut b, hints) {
                if (layer_w != orig_w || layer_h != orig_h) && layer_w > 0 && layer_h > 0 {
                    let scale_x = orig_w as f32 / layer_w as f32;
                    let scale_y = orig_h as f32 / layer_h as f32;
                    for pt in res.getPointsMut().iter_mut() {
                        pt.x *= scale_x;
                        pt.y *= scale_y;
                    }
                }
                res.putMetadata(
                    crate::RXingResultMetadataType::FILTERED_CLOSED,
                    crate::RXingResultMetadataValue::FilteredClosed(close),
                );
                let resolution = (layer_w, layer_h);
                res.putMetadata(
                    crate::RXingResultMetadataType::FILTERED_RESOLUTION,
                    crate::RXingResultMetadataValue::FilteredResolution(resolution),
                );
                return Some(res);
            }
        }
        None
    }
}

impl<R: Reader> Reader for FilteredImageReader<R> {
    fn decode_with_hints<B: crate::Binarizer>(
        &mut self,
        image: &mut crate::BinaryBitmap<B>,
        hints: &DecodeHints,
    ) -> crate::common::Result<crate::RXingResult> {
        let orig_w = image.get_source().get_width();
        let orig_h = image.get_source().get_height();
        if orig_w == 0 || orig_h == 0 {
            return Err(Exceptions::ILLEGAL_ARGUMENT);
        }
        // Borrow the source's matrix instead of copying it; the pyramid's base
        // layer is then a zero-copy view for sources whose matrix is borrowable.
        let matrix = image.get_source().get_matrix();
        let original_luma = Luma8Source::new_with_slice(&matrix, orig_w as u32, orig_h as u32)?;

        if hints.ReversePyramidLayers.unwrap_or(false) {
            let pyramids = LumImagePyramid::new(
                original_luma.clone(),
                DEFAULT_DOWNSCALE_THRESHHOLD,
                DEFAULT_DOWNSCALE_FACTOR,
            )
            .ok_or(Exceptions::ILLEGAL_ARGUMENT)?;
            for layer in pyramids.layers {
                if let Some(res) = self.try_decode_layer(layer, orig_w, orig_h, hints) {
                    return Ok(res);
                }
            }
        } else {
            // Lazily decode layer 0 first; only generate downscaled layers if needed.
            if let Some(res) = self.try_decode_layer(original_luma.clone(), orig_w, orig_h, hints) {
                return Ok(res);
            }

            let mut current = original_luma.clone();
            while DEFAULT_DOWNSCALE_THRESHHOLD > 0
                && std::cmp::max(current.get_width(), current.get_height())
                    > DEFAULT_DOWNSCALE_THRESHHOLD
                && std::cmp::min(current.get_width(), current.get_height())
                    >= DEFAULT_DOWNSCALE_FACTOR
            {
                let Ok(next) = downscale_layer_with_factor(&current, DEFAULT_DOWNSCALE_FACTOR)
                else {
                    break;
                };
                if let Some(res) = self.try_decode_layer(next.clone(), orig_w, orig_h, hints) {
                    return Ok(res);
                }
                current = next;
            }
        }

        // Lazily build upscale layers one at a time only if earlier layers failed.
        if std::cmp::min(orig_w, orig_h) < DEFAULT_UPSCALE_THRESHOLD {
            let mut current = original_luma;
            while std::cmp::min(current.get_width(), current.get_height())
                < DEFAULT_DOWNSCALE_THRESHHOLD
            {
                let Some(next) = upscale_layer(&current, DEFAULT_UPSCALE_FACTOR) else {
                    break;
                };
                if let Some(res) = self.try_decode_layer(next.clone(), orig_w, orig_h, hints) {
                    return Ok(res);
                }
                current = next;
            }
        }

        Err(Exceptions::NOT_FOUND)
    }
}

#[derive(Debug, Clone, Default)]
struct LumImagePyramid<'a> {
    pub layers: Vec<Luma8Source<'a>>,
}

impl<'a> LumImagePyramid<'a> {
    pub fn new(image: Luma8Source<'a>, threshold: usize, factor: usize) -> Option<Self> {
        let mut new_self = Self::default();

        new_self.layers.push(image);
        while threshold > 0
            && std::cmp::max(
                new_self.layers.last()?.get_width(),
                new_self.layers.last()?.get_height(),
            ) > threshold
            && std::cmp::min(
                new_self.layers.last()?.get_width(),
                new_self.layers.last()?.get_height(),
            ) >= factor
        {
            let next = downscale_layer_with_factor(new_self.layers.last()?, factor).ok()?;
            new_self.layers.push(next);
        }

        new_self.layers.reverse();

        Some(new_self)
    }
}

fn downscale_layer<const N: usize>(siv: &Luma8Source<'_>) -> Result<Luma8LuminanceSource> {
    let mut div = Luma8LuminanceSource::with_empty_image(siv.get_width() / N, siv.get_height() / N);

    let div_height = div.get_height();
    let div_width = div.get_width();

    let mut d_vec_it = div.get_matrix_mut().iter_mut();

    'main: for dy in 0..div_height {
        for dx in 0..div_width {
            let mut sum = (N * N) / 2;
            for ty in 0..N {
                for tx in 0..N {
                    sum += siv.get_luma8_point(dx * N + tx, dy * N + ty) as usize;
                }
            }
            if let Some(d) = d_vec_it.next() {
                *d = (sum / (N * N)) as u8;
            } else {
                break 'main;
            }
        }
    }

    Ok(div)
}

fn downscale_layer_with_factor(
    siv: &Luma8Source<'_>,
    factor: usize,
) -> Result<Luma8LuminanceSource> {
    // help the compiler's auto-vectorizer by hard-coding the scale factor
    match factor {
        2 => downscale_layer::<2>(siv),
        3 => downscale_layer::<3>(siv),
        4 => downscale_layer::<4>(siv),
        _ => Err(Exceptions::illegal_argument_with(
            "Invalid ReaderOptions::downscaleFactor",
        )),
    }
}

impl<B: Binarizer> BinaryBitmap<B> {
    /// Applies a morphological close to the black matrix: a 3x3 dilation followed by a 3x3
    /// erosion. This fills small gaps and holes in dark areas, which can rescue barcodes with
    /// broken or speckled modules. The change is made to this bitmap's own copy of the matrix,
    /// never to the binarizer's cache.
    pub fn close(&mut self) -> Result<()> {
        let matrix = self.get_black_matrix_mut();
        let mut tmp = BitMatrix::new(matrix.width(), matrix.height())?;
        // dilate
        SumFilter(matrix, &mut tmp, |sum| sum > 0);
        // erode
        SumFilter(&tmp, matrix, |sum| sum == 9);
        self.closed = true;
        Ok(())
    }
}

fn SumFilter<F>(input: &BitMatrix, output: &mut BitMatrix, func: F)
where
    F: Fn(u8) -> bool,
{
    for row in 0..output.height() {
        for col in 0..output.width() {
            let mut sum = 0;
            for dc in [col.wrapping_sub(1), col, col.wrapping_add(1)] {
                sum += input.try_get(dc, row.wrapping_sub(1)).unwrap_or_default() as u8
                    + input.try_get(dc, row).unwrap_or_default() as u8
                    + input.try_get(dc, row.wrapping_add(1)).unwrap_or_default() as u8;
            }
            output.set_bool(col, row, func(sum));
        }
    }
}

fn upscale_layer(source: &Luma8Source<'_>, factor: u32) -> Option<Luma8LuminanceSource> {
    let width = source.get_width();
    let height = source.get_height();
    if width == 0 || height == 0 || factor == 0 {
        return None;
    }

    let target_width = width.checked_mul(factor as usize)?;
    let target_height = height.checked_mul(factor as usize)?;
    let total_pixels = target_width.checked_mul(target_height)?;
    if total_pixels > MAX_UPSCALE_PIXELS
        || target_width > u32::MAX as usize
        || target_height > u32::MAX as usize
    {
        return None;
    }

    let mut resized_raw = vec![0u8; total_pixels];

    for y in 0..target_height {
        let src_y = (y as f64 + 0.5) / (factor as f64) - 0.5;
        let src_y = src_y.clamp(0.0, (height - 1) as f64);

        let y0 = src_y.floor() as usize;
        let y1 = std::cmp::min(y0 + 1, height - 1);
        let ty = src_y - y0 as f64;

        for x in 0..target_width {
            let src_x = (x as f64 + 0.5) / (factor as f64) - 0.5;
            let src_x = src_x.clamp(0.0, (width - 1) as f64);

            let x0 = src_x.floor() as usize;
            let x1 = std::cmp::min(x0 + 1, width - 1);
            let tx = src_x - x0 as f64;

            let p00 = source.get_luma8_point(x0, y0) as f64;
            let p10 = source.get_luma8_point(x1, y0) as f64;
            let p01 = source.get_luma8_point(x0, y1) as f64;
            let p11 = source.get_luma8_point(x1, y1) as f64;

            let p_top = p00 * (1.0 - tx) + p10 * tx;
            let p_bottom = p01 * (1.0 - tx) + p11 * tx;

            let p_final = p_top * (1.0 - ty) + p_bottom * ty;

            resized_raw[y * target_width + x] = p_final.round() as u8;
        }
    }

    Luma8LuminanceSource::new(resized_raw, target_width as u32, target_height as u32).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RXingResult, Reader, common::Result};

    /// Fails every decode, recording the largest layer it was handed. Panics on a layer over the
    /// upscale limit, so a regression fails the test instead of exhausting memory.
    #[derive(Default)]
    struct LayerSizeProbe {
        layers: usize,
        largest: usize,
    }

    impl Reader for LayerSizeProbe {
        fn decode_with_hints<B: Binarizer>(
            &mut self,
            image: &mut BinaryBitmap<B>,
            _hints: &DecodeHints,
        ) -> Result<RXingResult> {
            let pixels = image.get_width() * image.get_height();
            assert!(
                pixels <= MAX_UPSCALE_PIXELS,
                "layer of {pixels} pixels exceeds the upscale limit"
            );
            self.layers += 1;
            self.largest = self.largest.max(pixels);
            Err(Exceptions::NOT_FOUND)
        }
    }

    #[test]
    fn upscale_layer_refuses_layers_over_the_pixel_limit() {
        // 4000 x 1778 * 9 = 64,008,000 pixels: just over the limit.
        let over = Luma8LuminanceSource::with_empty_image(4000, 1778);
        assert!(upscale_layer(&over, 3).is_none());

        // 100 x 100 * 9 = 90,000 pixels.
        let small = Luma8LuminanceSource::with_empty_image(100, 100);
        let up = upscale_layer(&small, 3).expect("small layer upscales");
        assert_eq!((up.get_width(), up.get_height()), (300, 300));
    }

    #[test]
    fn upscale_layer_rejects_overflowing_dimensions() {
        let src = Luma8LuminanceSource::with_empty_image(2, 2);
        assert!(upscale_layer(&src, u32::MAX).is_none());
        assert!(upscale_layer(&src, 0).is_none());
    }

    // A long, thin image keeps its short side under the upscale threshold through every layer.
    // Without the pixel limit, upscaling 10,000 x 1 by 3 each time reaches 5.3 billion pixels.
    #[test]
    fn long_thin_image_stops_upscaling_at_the_pixel_limit() {
        let pixels = vec![255u8; 10_000];
        let source = Luma8LuminanceSource::new(pixels, 10_000, 1).unwrap();
        let mut image = BinaryBitmap::new(HybridBinarizer::new(source));

        let mut reader = FilteredImageReader::new(LayerSizeProbe::default());
        let result = reader.decode_with_hints(&mut image, &DecodeHints::default());

        assert_eq!(result, Err(Exceptions::NOT_FOUND));
        // 10,000 x 1 and its upscales to 30,000 x 3, 90,000 x 9 and 270,000 x 27; the next,
        // 810,000 x 81 (65.6 million pixels), is refused. Each layer is tried plain and closed.
        assert_eq!(reader.0.largest, 270_000 * 27);
        assert_eq!(reader.0.layers, 4 * 2);
    }
}
