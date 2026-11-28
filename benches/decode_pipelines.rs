use std::hint::black_box;
use std::path::Path;
#[cfg(feature = "multi_barcode_readers")]
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use rxing::common::HybridBinarizer;
use rxing::{
    BarcodeFormat, BinaryBitmap, BufferedImageLuminanceSource, DecodeHintValue, DecodeHints,
    FilteredImageReader, MultiFormatReader, MultiUseMultiFormatReader, Reader,
};

#[cfg(all(feature = "multi_barcode_readers", feature = "qrcode"))]
use rxing::multi::qrcode::QRCodeMultiReader;
#[cfg(feature = "multi_barcode_readers")]
use rxing::multi::{ByQuadrantReader, GenericMultipleBarcodeReader, MultipleBarcodeReader};

fn load_source(path: impl AsRef<Path>) -> BufferedImageLuminanceSource {
    BufferedImageLuminanceSource::new(
        image::open(path.as_ref())
            .unwrap_or_else(|e| panic!("failed to open {}: {e}", path.as_ref().display())),
    )
}

fn make_bitmap(
    source: &BufferedImageLuminanceSource,
) -> BinaryBitmap<HybridBinarizer<BufferedImageLuminanceSource>> {
    BinaryBitmap::new(HybridBinarizer::new(source.clone()))
}

fn multi_format_single(c: &mut Criterion) {
    let mut group = c.benchmark_group("pipeline_multi_format");

    let cases: &[(&str, &str, BarcodeFormat)] = &[
        #[cfg(feature = "qrcode")]
        (
            "qrcode_photo",
            "test_resources/benchmark/android-2/qrcode-1.png",
            BarcodeFormat::QR_CODE,
        ),
        #[cfg(feature = "oned")]
        (
            "code128_photo",
            "test_resources/benchmark/android-2/code128-1.png",
            BarcodeFormat::CODE_128,
        ),
        #[cfg(feature = "oned")]
        (
            "ean13_photo",
            "test_resources/benchmark/android-2/ean13-1.png",
            BarcodeFormat::EAN_13,
        ),
        #[cfg(feature = "datamatrix")]
        (
            "datamatrix_photo",
            "test_resources/benchmark/android-2/datamatrix-1.png",
            BarcodeFormat::DATA_MATRIX,
        ),
    ];

    let default_hints = DecodeHints::default();

    for &(label, path, expected_format) in cases {
        let source = load_source(path);

        // Verify once before timing.
        {
            let mut reader = MultiFormatReader::default();
            let mut bm = make_bitmap(&source);
            let res = reader
                .decode(&mut bm)
                .unwrap_or_else(|e| panic!("MultiFormatReader failed on {path}: {e:?}"));
            assert_eq!(res.getBarcodeFormat(), &expected_format);
        }

        // Standard unhinted MultiFormatReader::decode (re-initializes hints each call).
        group.bench_function(BenchmarkId::new("multi_format_decode", label), |b| {
            let mut reader = MultiFormatReader::default();
            b.iter(|| {
                let mut bm = make_bitmap(&source);
                reader
                    .decode(black_box(&mut bm))
                    .expect("decode must succeed")
            });
        });

        // Continuous-scan path: hints configured once, reusing MultiFormatReader state.
        group.bench_function(
            BenchmarkId::new("multi_format_decode_with_state", label),
            |b| {
                let mut reader = MultiFormatReader::default();
                reader.set_hints(&default_hints);
                b.iter(|| {
                    let mut bm = make_bitmap(&source);
                    reader
                        .decode_with_state(black_box(&mut bm))
                        .expect("decode must succeed")
                });
            },
        );

        // Continuous-scan path using MultiUseMultiFormatReader.
        group.bench_function(
            BenchmarkId::new("multi_use_decode_with_state", label),
            |b| {
                let mut reader = MultiUseMultiFormatReader::default();
                reader.set_hints(&default_hints);
                b.iter(|| {
                    let mut bm = make_bitmap(&source);
                    reader
                        .decode_with_state(black_box(&mut bm))
                        .expect("decode must succeed")
                });
            },
        );
    }

    group.finish();
}

fn decode_hint_modes(c: &mut Criterion) {
    let mut group = c.benchmark_group("pipeline_hint_modes");

    #[cfg(feature = "qrcode")]
    {
        let qr_photo = load_source("test_resources/benchmark/android-2/qrcode-1.png");
        let qr_clean = load_source("test_resources/blackbox/qrcode-2/1.png");

        let try_harder = DecodeHints::default().with(DecodeHintValue::TryHarder(true));
        let pure = DecodeHints::default().with(DecodeHintValue::PureBarcode(true));

        assert_eq!(
            MultiFormatReader::default()
                .decode_with_hints(&mut make_bitmap(&qr_photo), &try_harder)
                .expect("try_harder qr photo")
                .getBarcodeFormat(),
            &BarcodeFormat::QR_CODE
        );
        assert_eq!(
            MultiFormatReader::default()
                .decode_with_hints(&mut make_bitmap(&qr_clean), &pure)
                .expect("pure qr clean")
                .getBarcodeFormat(),
            &BarcodeFormat::QR_CODE
        );

        group.bench_function(BenchmarkId::new("try_harder", "qrcode_photo"), |b| {
            let mut reader = MultiFormatReader::default();
            b.iter(|| {
                let mut bm = make_bitmap(&qr_photo);
                reader
                    .decode_with_hints(black_box(&mut bm), black_box(&try_harder))
                    .expect("decode must succeed")
            });
        });

        group.bench_function(BenchmarkId::new("pure_barcode", "qrcode_clean"), |b| {
            let mut reader = MultiFormatReader::default();
            b.iter(|| {
                let mut bm = make_bitmap(&qr_clean);
                reader
                    .decode_with_hints(black_box(&mut bm), black_box(&pure))
                    .expect("decode must succeed")
            });
        });
    }

    #[cfg(feature = "oned")]
    {
        // A 90-degree rotated 1D barcode exercises TryHarder's dense scan + CCW rotation path.
        let rotated_1d = BufferedImageLuminanceSource::new(
            image::open("test_resources/benchmark/android-2/code128-1.png")
                .expect("open code128-1.png")
                .rotate90(),
        );
        let try_harder = DecodeHints::default().with(DecodeHintValue::TryHarder(true));
        let res = MultiFormatReader::default()
            .decode_with_hints(&mut make_bitmap(&rotated_1d), &try_harder)
            .expect("try_harder rotated 1d image must decode");
        assert_eq!(res.getBarcodeFormat(), &BarcodeFormat::CODE_128);

        group.bench_function(BenchmarkId::new("try_harder", "code128_rotated_90"), |b| {
            let mut reader = MultiFormatReader::default();
            b.iter(|| {
                let mut bm = make_bitmap(&rotated_1d);
                reader
                    .decode_with_hints(black_box(&mut bm), black_box(&try_harder))
                    .expect("decode must succeed")
            });
        });
    }

    #[cfg(feature = "datamatrix")]
    {
        let inverted_dm = load_source("test_resources/blackbox/inverted/datamatrix-0123456789.png");
        let inverted_hints = DecodeHints::default().with(DecodeHintValue::AlsoInverted(true));
        assert_eq!(
            MultiFormatReader::default()
                .decode_with_hints(&mut make_bitmap(&inverted_dm), &inverted_hints)
                .expect("inverted datamatrix")
                .getBarcodeFormat(),
            &BarcodeFormat::DATA_MATRIX
        );

        group.bench_function(BenchmarkId::new("also_inverted", "datamatrix"), |b| {
            let mut reader = MultiFormatReader::default();
            b.iter(|| {
                let mut bm = make_bitmap(&inverted_dm);
                reader
                    .decode_with_hints(black_box(&mut bm), black_box(&inverted_hints))
                    .expect("decode must succeed")
            });
        });
    }

    group.finish();
}

fn filtered_image_reader(c: &mut Criterion) {
    let mut group = c.benchmark_group("pipeline_filtered_reader");
    #[cfg(feature = "datamatrix")]
    let default_hints = DecodeHints::default();
    #[cfg(any(feature = "qrcode", feature = "maxicode"))]
    let try_harder = DecodeHints::default().with(DecodeHintValue::TryHarder(true));

    // Exercises downscale pyramid (>500px) and morphological closing / stylized fallback.
    #[cfg(feature = "qrcode")]
    {
        let large_qr =
            load_source("test_resources/blackbox/github_issue_cases/stylized_qr_issue_128.jpg");
        let mut reader = FilteredImageReader::new(MultiFormatReader::default());
        assert_eq!(
            reader
                .decode_with_hints(&mut make_bitmap(&large_qr), &try_harder)
                .expect("filtered stylized qr")
                .getBarcodeFormat(),
            &BarcodeFormat::QR_CODE
        );

        group.bench_function("downscale_592x580_stylized_qr", |b| {
            let mut reader = FilteredImageReader::new(MultiFormatReader::default());
            b.iter(|| {
                let mut bm = make_bitmap(&large_qr);
                reader
                    .decode_with_hints(black_box(&mut bm), black_box(&try_harder))
                    .expect("decode must succeed")
            });
        });
    }

    // Exercises upscale pyramid (min_dim < 150px).
    #[cfg(feature = "datamatrix")]
    {
        let small_dm = load_source("test_resources/blackbox/datamatrix-1/C40.png");
        let mut reader = FilteredImageReader::new(MultiFormatReader::default());
        assert_eq!(
            reader
                .decode_with_hints(&mut make_bitmap(&small_dm), &default_hints)
                .expect("filtered small datamatrix")
                .getBarcodeFormat(),
            &BarcodeFormat::DATA_MATRIX
        );

        group.bench_function("upscale_45x40_datamatrix", |b| {
            let mut reader = FilteredImageReader::new(MultiFormatReader::default());
            b.iter(|| {
                let mut bm = make_bitmap(&small_dm);
                reader
                    .decode_with_hints(black_box(&mut bm), black_box(&default_hints))
                    .expect("decode must succeed")
            });
        });
    }

    // Exercises downscale pyramid (>500px) on MaxiCode bullseye detection.
    #[cfg(feature = "maxicode")]
    {
        let maxicode = load_source("test_resources/blackbox/maxicode-1/1.png");
        let mut reader = FilteredImageReader::new(MultiFormatReader::default());
        assert_eq!(
            reader
                .decode_with_hints(&mut make_bitmap(&maxicode), &try_harder)
                .expect("filtered maxicode")
                .getBarcodeFormat(),
            &BarcodeFormat::MAXICODE
        );

        group.bench_function("downscale_740x720_maxicode", |b| {
            let mut reader = FilteredImageReader::new(MultiFormatReader::default());
            b.iter(|| {
                let mut bm = make_bitmap(&maxicode);
                reader
                    .decode_with_hints(black_box(&mut bm), black_box(&try_harder))
                    .expect("decode must succeed")
            });
        });
    }

    group.finish();
}

#[cfg(feature = "multi_barcode_readers")]
fn multi_barcode_fast(c: &mut Criterion) {
    let mut group = c.benchmark_group("pipeline_multi_barcode");

    #[cfg(all(feature = "oned", feature = "qrcode"))]
    {
        let multi_simple = load_source("test_resources/blackbox/multi-1/1.png");
        {
            let mut reader =
                GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
            let res = reader
                .decode_multiple(&mut make_bitmap(&multi_simple))
                .expect("multi-1/1.png must decode");
            assert_eq!(res.len(), 2);
        }

        group.bench_function("generic_simple_2barcodes", |b| {
            let mut reader =
                GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
            b.iter(|| {
                let mut bm = make_bitmap(&multi_simple);
                reader
                    .decode_multiple(black_box(&mut bm))
                    .expect("decode_multiple must succeed")
            });
        });

        group.bench_function("generic_filtered_2barcodes", |b| {
            let mut reader = GenericMultipleBarcodeReader::new(FilteredImageReader::new(
                MultiFormatReader::default(),
            ));
            b.iter(|| {
                let mut bm = make_bitmap(&multi_simple);
                reader
                    .decode_multiple(black_box(&mut bm))
                    .expect("decode_multiple must succeed")
            });
        });
    }

    #[cfg(feature = "qrcode")]
    {
        let multi_qr = load_source("test_resources/blackbox/multi-qrcode-1/1.png");
        {
            let mut reader = QRCodeMultiReader::default();
            let res = reader
                .decode_multiple(&mut make_bitmap(&multi_qr))
                .expect("multi-qrcode-1/1.png must decode");
            assert_eq!(res.len(), 4);
        }

        group.bench_function("qr_code_multi_reader_4qr", |b| {
            let mut reader = QRCodeMultiReader::default();
            b.iter(|| {
                let mut bm = make_bitmap(&multi_qr);
                reader
                    .decode_multiple(black_box(&mut bm))
                    .expect("decode_multiple must succeed")
            });
        });

        group.bench_function("generic_multi_4qr", |b| {
            let mut reader =
                GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
            b.iter(|| {
                let mut bm = make_bitmap(&multi_qr);
                reader
                    .decode_multiple(black_box(&mut bm))
                    .expect("decode_multiple must succeed")
            });
        });

        group.bench_function("by_quadrant_reader_4qr", |b| {
            let mut reader = ByQuadrantReader::new(MultiFormatReader::default());
            b.iter(|| {
                let mut bm = make_bitmap(&multi_qr);
                reader
                    .decode(black_box(&mut bm))
                    .expect("by_quadrant decode must succeed")
            });
        });
    }

    group.finish();
}

#[cfg(feature = "multi_barcode_readers")]
fn multi_barcode_heavy(c: &mut Criterion) {
    let mut group = c.benchmark_group("pipeline_multi_barcode_heavy");
    group
        .sample_size(20)
        .measurement_time(Duration::from_secs(6));
    let try_harder = DecodeHints::default().with(DecodeHintValue::TryHarder(true));

    #[cfg(feature = "oned")]
    {
        let complex = load_source(
            "test_resources/blackbox/github_issue_cases/170050507-1f10f0ef-82ca-4e14-a2d2-4b288ec54809.png",
        );
        {
            let mut reader =
                GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
            let res = reader
                .decode_multiple_with_hints(&mut make_bitmap(&complex), &try_harder)
                .expect("complex multi image must decode");
            assert_eq!(res.len(), 9);
        }

        group.bench_function("generic_2550x3300_9barcodes_try_harder", |b| {
            let mut reader =
                GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
            b.iter(|| {
                let mut bm = make_bitmap(&complex);
                reader
                    .decode_multiple_with_hints(black_box(&mut bm), black_box(&try_harder))
                    .expect("decode_multiple must succeed")
            });
        });
    }

    #[cfg(feature = "datamatrix")]
    {
        let multi_dm = load_source(
            "test_resources/blackbox/github_issue_cases/300908088-2b3ffe34-1067-48c9-8663-f841b5d0acf6.png",
        );
        {
            let mut reader =
                GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
            let res = reader
                .decode_multiple_with_hints(&mut make_bitmap(&multi_dm), &try_harder)
                .expect("multi datamatrix image must decode");
            assert_eq!(res.len(), 3);
        }

        group.bench_function("generic_592x510_3datamatrix_try_harder", |b| {
            let mut reader =
                GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
            b.iter(|| {
                let mut bm = make_bitmap(&multi_dm);
                reader
                    .decode_multiple_with_hints(black_box(&mut bm), black_box(&try_harder))
                    .expect("decode_multiple must succeed")
            });
        });
    }

    group.finish();
}

fn all_pipeline_benches(c: &mut Criterion) {
    multi_format_single(c);
    decode_hint_modes(c);
    filtered_image_reader(c);
    #[cfg(feature = "multi_barcode_readers")]
    {
        multi_barcode_fast(c);
        multi_barcode_heavy(c);
    }
}

criterion_group!(benches, all_pipeline_benches);
criterion_main!(benches);
