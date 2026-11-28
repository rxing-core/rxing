use std::hint::black_box;
use std::path::Path;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
#[cfg(feature = "otsu_level")]
use rxing::common::OtsuLevelBinarizer;
use rxing::common::{AdaptiveThresholdBinarizer, GlobalHistogramBinarizer, HybridBinarizer};
use rxing::{
    Binarizer, BinaryBitmap, BufferedImageLuminanceSource, Luma8LuminanceSource, Luma8Source,
    LuminanceSource, PlanarYUVLuminanceSource, RGBLuminanceSource,
};

fn load_image(path: impl AsRef<Path>) -> image::DynamicImage {
    image::open(path.as_ref())
        .unwrap_or_else(|e| panic!("failed to open {}: {e}", path.as_ref().display()))
}

fn binarizers(c: &mut Criterion) {
    let mut group = c.benchmark_group("preprocessing_binarizers");

    let fixtures = [
        ("240x240", "test_resources/benchmark/android-1/qrcode-1.jpg"),
        ("640x480", "test_resources/blackbox/ean13-1/1.png"),
        (
            "1920x1080",
            "test_resources/blackbox/github_issue_cases/226611447-be6041dc-5b21-42fe-827b-068ccc59082c.png",
        ),
    ];

    for (label, path) in fixtures {
        let src = BufferedImageLuminanceSource::new(load_image(path));
        let pixels = (src.get_width() * src.get_height()) as u64;
        group.throughput(Throughput::Bytes(pixels));

        group.bench_function(BenchmarkId::new("hybrid_matrix", label), |b| {
            b.iter(|| {
                let bin = HybridBinarizer::new(black_box(src.clone()));
                let m = bin.get_black_matrix().expect("hybrid binarize");
                m.width()
            });
        });

        group.bench_function(BenchmarkId::new("global_histogram_matrix", label), |b| {
            b.iter(|| {
                let bin = GlobalHistogramBinarizer::new(black_box(src.clone()));
                let m = bin.get_black_matrix().expect("global histogram binarize");
                m.width()
            });
        });

        // Simulates a typical 1D reader scanning 15 middle rows.
        group.bench_function(BenchmarkId::new("global_histogram_15_rows", label), |b| {
            let h = src.get_height();
            let step = usize::max(1, h >> 5);
            let mid = h / 2;
            b.iter(|| {
                let bin = GlobalHistogramBinarizer::new(black_box(src.clone()));
                let mut count = 0usize;
                for i in 0usize..15 {
                    let offset = i.div_ceil(2) * step;
                    let y = if i % 2 == 0 {
                        mid.saturating_add(offset)
                    } else {
                        mid.saturating_sub(offset)
                    };
                    if y < h {
                        if let Ok(row) = bin.get_black_row(y) {
                            count += row.get_size();
                        }
                    }
                }
                count
            });
        });

        group.bench_function(BenchmarkId::new("adaptive_threshold_r15", label), |b| {
            b.iter(|| {
                let bin = AdaptiveThresholdBinarizer::new(black_box(src.clone()), 15);
                let m = bin.get_black_matrix().expect("adaptive threshold binarize");
                m.width()
            });
        });

        #[cfg(feature = "otsu_level")]
        group.bench_function(BenchmarkId::new("otsu_level_matrix", label), |b| {
            b.iter(|| {
                let bin = OtsuLevelBinarizer::new(black_box(src.clone()));
                let m = bin.get_black_matrix().expect("otsu binarize");
                m.width()
            });
        });
    }

    group.finish();
}

fn luminance_sources(c: &mut Criterion) {
    let mut group = c.benchmark_group("preprocessing_luminance_sources");

    let img_480_rgb = load_image("test_resources/blackbox/ean13-1/1.png");
    let img_1080_rgb = load_image(
        "test_resources/blackbox/github_issue_cases/226611447-be6041dc-5b21-42fe-827b-068ccc59082c.png",
    );
    let img_1080_rgba = image::DynamicImage::ImageRgba8(img_1080_rgb.to_rgba8());
    let img_1080_luma = image::DynamicImage::ImageLuma8(img_1080_rgb.to_luma8());

    let (w480, h480) = (img_480_rgb.width() as usize, img_480_rgb.height() as usize);
    let (w1080, h1080) = (
        img_1080_rgb.width() as usize,
        img_1080_rgb.height() as usize,
    );

    group.throughput(Throughput::Bytes((w480 * h480) as u64));
    group.bench_function("buffered_image_from_rgb_640x480", |b| {
        b.iter_batched(
            || img_480_rgb.clone(),
            |img| BufferedImageLuminanceSource::new(black_box(img)),
            BatchSize::LargeInput,
        );
    });

    group.throughput(Throughput::Bytes((w1080 * h1080) as u64));
    group.bench_function("buffered_image_from_rgb_1920x1080", |b| {
        b.iter_batched(
            || img_1080_rgb.clone(),
            |img| BufferedImageLuminanceSource::new(black_box(img)),
            BatchSize::LargeInput,
        );
    });
    group.bench_function("buffered_image_from_rgba_1920x1080", |b| {
        b.iter_batched(
            || img_1080_rgba.clone(),
            |img| BufferedImageLuminanceSource::new(black_box(img)),
            BatchSize::LargeInput,
        );
    });
    group.bench_function("buffered_image_from_luma8_1920x1080", |b| {
        b.iter_batched(
            || img_1080_luma.clone(),
            |img| BufferedImageLuminanceSource::new(black_box(img)),
            BatchSize::LargeInput,
        );
    });

    // Owned Luma8 ingest vs. zero-copy slice ingest.
    let luma_1080_raw = img_1080_luma.to_luma8().into_raw();
    group.bench_function("luma8_owned_clone_1920x1080", |b| {
        b.iter(|| {
            let src = Luma8LuminanceSource::new(
                black_box(luma_1080_raw.clone()),
                w1080 as u32,
                h1080 as u32,
            )
            .expect("valid luma");
            src.get_matrix().len()
        });
    });
    group.bench_function("luma8_zero_copy_slice_1920x1080", |b| {
        b.iter(|| {
            let src =
                Luma8Source::new_with_slice(black_box(&luma_1080_raw), w1080 as u32, h1080 as u32)
                    .expect("valid luma slice");
            src.get_matrix().len()
        });
    });

    // Crop + pack and 90-degree CCW rotation on Luma8Source.
    let luma_src_1080 =
        Luma8LuminanceSource::new(luma_1080_raw.clone(), w1080 as u32, h1080 as u32).unwrap();
    group.bench_function("luma8_crop_and_get_matrix_1920x1080", |b| {
        b.iter(|| {
            let cropped = luma_src_1080
                .crop(w1080 / 4, h1080 / 4, w1080 / 2, h1080 / 2)
                .expect("crop");
            cropped.get_matrix().len()
        });
    });
    group.bench_function("luma8_rotate_ccw_1920x1080", |b| {
        b.iter(|| {
            black_box(&luma_src_1080)
                .rotate_counter_clockwise()
                .expect("rotate")
        });
    });

    // PlanarYUVLuminanceSource (camera Y-plane ingest + crop).
    let yuv_len = w1080 * h1080 + (w1080 * h1080) / 2;
    let mut yuv_1080 = vec![128u8; yuv_len];
    yuv_1080[..w1080 * h1080].copy_from_slice(&luma_1080_raw);
    group.bench_function("planar_yuv_cropped_get_matrix_1920x1080", |b| {
        b.iter_batched(
            || yuv_1080.clone(),
            |buf| {
                let src = PlanarYUVLuminanceSource::new_with_all(
                    buf,
                    w1080,
                    h1080,
                    w1080 / 4,
                    h1080 / 4,
                    w1080 / 2,
                    h1080 / 2,
                    false,
                    false,
                )
                .expect("valid yuv");
                src.get_matrix().len()
            },
            BatchSize::LargeInput,
        );
    });

    // RGBLuminanceSource (packed ARGB u32 conversion).
    let argb_480: Vec<u32> = img_480_rgb
        .to_rgba8()
        .pixels()
        .map(|p| ((p[3] as u32) << 24) | ((p[0] as u32) << 16) | ((p[1] as u32) << 8) | p[2] as u32)
        .collect();
    group.throughput(Throughput::Bytes((w480 * h480) as u64));
    group.bench_function("rgb_luminance_source_640x480", |b| {
        b.iter(|| {
            RGBLuminanceSource::new_with_width_height_pixels(w480, h480, black_box(&argb_480))
                .expect("valid argb")
        });
    });

    group.finish();
}

fn bitmap_morphology(c: &mut Criterion) {
    let mut group = c.benchmark_group("preprocessing_bitmap_ops");

    for (label, path) in [
        ("240x240", "test_resources/benchmark/android-1/qrcode-1.jpg"),
        ("640x480", "test_resources/blackbox/ean13-1/1.png"),
    ] {
        let src = BufferedImageLuminanceSource::new(load_image(path));
        let pixels = (src.get_width() * src.get_height()) as u64;
        group.throughput(Throughput::Bytes(pixels));

        // Pre-binarized template bitmap cloned via fresh BinaryBitmap around pre-binarized source.
        group.bench_function(BenchmarkId::new("morphological_close", label), |b| {
            b.iter_batched(
                || {
                    let bm = BinaryBitmap::new(HybridBinarizer::new(src.clone()));
                    let _ = bm.get_black_matrix();
                    bm
                },
                |mut bm| {
                    bm.close().expect("close");
                    bm
                },
                BatchSize::SmallInput,
            );
        });

        group.bench_function(BenchmarkId::new("invert", label), |b| {
            let mut bm = BinaryBitmap::new(HybridBinarizer::new(src.clone()));
            let _ = bm.get_black_matrix_mut();
            b.iter(|| {
                black_box(&mut bm).invert();
            });
        });
    }

    group.finish();
}

criterion_group!(benches, binarizers, luminance_sources, bitmap_morphology);
criterion_main!(benches);
