use std::hint::black_box;
use std::path::Path;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use rxing::common::HybridBinarizer;
use rxing::{
    BinaryBitmap, BufferedImageLuminanceSource, DecodeHintValue, DecodeHints, MultiFormatReader,
    Reader,
};

#[cfg(feature = "qrcode")]
use rxing::{BarcodeFormat, Luma8Source};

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

fn negative_frames(c: &mut Criterion) {
    let mut group = c.benchmark_group("decode_negative_frames");

    let cases = [
        (
            "android1_fail_1",
            "test_resources/benchmark/android-1/fail-1.jpg",
        ),
        (
            "android2_fail_1",
            "test_resources/benchmark/android-2/fail-1.png",
        ),
        (
            "android2_fail_2",
            "test_resources/benchmark/android-2/fail-2.png",
        ),
        (
            "android2_fail_3",
            "test_resources/benchmark/android-2/fail-3.png",
        ),
        (
            "falsepositive_02",
            "test_resources/blackbox/falsepositives/02.png",
        ),
        (
            "falsepositive_03",
            "test_resources/blackbox/falsepositives/03.png",
        ),
    ];

    let default_hints = DecodeHints::default();
    let try_harder_hints = DecodeHints::default().with(DecodeHintValue::TryHarder(true));

    for (label, path) in cases {
        let source = load_source(path);

        // Verify the negative frames indeed produce no false-positive decode.
        {
            let mut reader = MultiFormatReader::default();
            assert!(
                reader
                    .decode_with_hints(&mut make_bitmap(&source), &default_hints)
                    .is_err(),
                "expected no barcode in {path} (default hints)"
            );
            assert!(
                reader
                    .decode_with_hints(&mut make_bitmap(&source), &try_harder_hints)
                    .is_err(),
                "expected no barcode in {path} (try_harder)"
            );
        }

        group.bench_function(BenchmarkId::new("default", label), |b| {
            let mut reader = MultiFormatReader::default();
            reader.set_hints(&default_hints);
            b.iter(|| {
                let mut bm = make_bitmap(&source);
                let res = reader.decode_with_state(black_box(&mut bm));
                debug_assert!(res.is_err());
                res
            });
        });

        group.bench_function(BenchmarkId::new("try_harder", label), |b| {
            let mut reader = MultiFormatReader::default();
            b.iter(|| {
                let mut bm = make_bitmap(&source);
                let res =
                    reader.decode_with_hints(black_box(&mut bm), black_box(&try_harder_hints));
                debug_assert!(res.is_err());
                res
            });
        });
    }

    group.finish();
}

#[cfg(feature = "qrcode")]
fn finder_pattern_tiling(size: u32, module: u32, period: u32) -> Vec<u8> {
    let mut pixels = vec![255u8; (size * size) as usize];
    for (index, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = (index as u32 % size, index as u32 / size);
        let (cx, cy) = ((x / module) % period, (y / module) % period);
        if cx < 7 && cy < 7 {
            let ring = cx == 0 || cx == 6 || cy == 0 || cy == 6;
            let core = (2..=4).contains(&cx) && (2..=4).contains(&cy);
            if ring || core {
                *pixel = 0;
            }
        }
    }
    pixels
}

/// Regression benchmark for crafted images packed with thousands of QR finder patterns.
#[cfg(feature = "qrcode")]
fn adversarial_rejection(c: &mut Criterion) {
    use std::collections::HashSet;

    let mut group = c.benchmark_group("decode_negative_adversarial");
    group
        .sample_size(20)
        .measurement_time(Duration::from_secs(6));

    const SIZE: u32 = 1000;
    let pixels = finder_pattern_tiling(SIZE, 2, 8);
    let hints = DecodeHints::default()
        .with(DecodeHintValue::PossibleFormats(HashSet::from([
            BarcodeFormat::QR_CODE,
        ])))
        .with(DecodeHintValue::TryHarder(true))
        .with(DecodeHintValue::AlsoInverted(true));

    {
        let mut reader = MultiFormatReader::default();
        let src = Luma8Source::new_with_slice(&pixels, SIZE, SIZE).expect("valid luma slice");
        let mut bm = BinaryBitmap::new(HybridBinarizer::new(src));
        assert!(reader.decode_with_hints(&mut bm, &hints).is_err());
    }

    group.bench_function("finder_pattern_flood_1000x1000", |b| {
        let mut reader = MultiFormatReader::default();
        reader.set_hints(&hints);
        b.iter(|| {
            let src = Luma8Source::new_with_slice(black_box(&pixels), SIZE, SIZE)
                .expect("valid luma slice");
            let mut bm = BinaryBitmap::new(HybridBinarizer::new(src));
            let res = reader.decode_with_state(&mut bm);
            debug_assert!(res.is_err());
            res
        });
    });

    group.finish();
}

fn all_negative_benches(c: &mut Criterion) {
    negative_frames(c);
    #[cfg(feature = "qrcode")]
    adversarial_rejection(c);
}

criterion_group!(benches, all_negative_benches);
criterion_main!(benches);
