use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use rxing::{BarcodeFormat, EncodeHintValue, EncodeHints, MultiFormatWriter, Writer};

fn bench_encode(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    id: BenchmarkId,
    format: BarcodeFormat,
    payload: &str,
    width: i32,
    height: i32,
    hints: &EncodeHints,
) {
    let writer = MultiFormatWriter;

    // Validate once before timing so invalid payloads or hints fail fast.
    let check = writer
        .encode_with_hints(payload, &format, width, height, hints)
        .unwrap_or_else(|e| panic!("encoder benchmark ({format:?}) failed: {e:?}"));
    assert!(check.width() > 0 && check.height() > 0);

    group.bench_function(id, |b| {
        b.iter(|| {
            writer
                .encode_with_hints(
                    black_box(payload),
                    black_box(&format),
                    width,
                    height,
                    black_box(hints),
                )
                .expect("encode must succeed")
        });
    });
}

fn encode_2d(c: &mut Criterion) {
    let mut group = c.benchmark_group("encode_2d");
    let default_hints = EncodeHints::default();

    #[cfg(feature = "qrcode")]
    {
        let medium_payload =
            "https://github.com/rxing-core/rxing?benchmark=medium&payload=".repeat(4);
        let large_payload = "The quick brown fox jumps over the lazy dog 0123456789. ".repeat(10);
        let ec_h_hints = EncodeHints::default().with(EncodeHintValue::ErrorCorrection("H".into()));

        bench_encode(
            &mut group,
            BenchmarkId::new("qrcode", "short_url"),
            BarcodeFormat::QR_CODE,
            "https://github.com/rxing-core/rxing",
            200,
            200,
            &default_hints,
        );
        bench_encode(
            &mut group,
            BenchmarkId::new("qrcode", "medium_244b"),
            BarcodeFormat::QR_CODE,
            &medium_payload,
            400,
            400,
            &default_hints,
        );
        bench_encode(
            &mut group,
            BenchmarkId::new("qrcode", "large_560b_ec_h"),
            BarcodeFormat::QR_CODE,
            &large_payload,
            600,
            600,
            &ec_h_hints,
        );
    }

    #[cfg(feature = "aztec")]
    {
        let long_aztec = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".repeat(4);
        bench_encode(
            &mut group,
            BenchmarkId::new("aztec", "short"),
            BarcodeFormat::AZTEC,
            "Hello, Aztec!",
            200,
            200,
            &default_hints,
        );
        bench_encode(
            &mut group,
            BenchmarkId::new("aztec", "long_248b"),
            BarcodeFormat::AZTEC,
            &long_aztec,
            400,
            400,
            &default_hints,
        );
    }

    #[cfg(feature = "datamatrix")]
    {
        let long_dm = "Testing DataMatrix C40 and ASCII compaction 0123456789 ".repeat(3);
        bench_encode(
            &mut group,
            BenchmarkId::new("datamatrix", "short"),
            BarcodeFormat::DATA_MATRIX,
            "0123456789ABCDEF",
            200,
            200,
            &default_hints,
        );
        bench_encode(
            &mut group,
            BenchmarkId::new("datamatrix", "long_165b"),
            BarcodeFormat::DATA_MATRIX,
            &long_dm,
            400,
            400,
            &default_hints,
        );
    }

    #[cfg(feature = "pdf417")]
    {
        let long_pdf = "PDF417 high-density text and numeric compaction 1234567890. ".repeat(5);
        bench_encode(
            &mut group,
            BenchmarkId::new("pdf417", "short"),
            BarcodeFormat::PDF_417,
            "This is PDF417",
            400,
            150,
            &default_hints,
        );
        bench_encode(
            &mut group,
            BenchmarkId::new("pdf417", "long_300b"),
            BarcodeFormat::PDF_417,
            &long_pdf,
            600,
            250,
            &default_hints,
        );
    }

    group.finish();
}

#[cfg(feature = "oned")]
fn encode_1d(c: &mut Criterion) {
    let mut group = c.benchmark_group("encode_1d");
    let default_hints = EncodeHints::default();

    bench_encode(
        &mut group,
        BenchmarkId::new("codabar", "12chars"),
        BarcodeFormat::CODABAR,
        "A1234567890B",
        300,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("code39", "16chars"),
        BarcodeFormat::CODE_39,
        "RXING-BENCH-1234",
        300,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("code93", "16chars"),
        BarcodeFormat::CODE_93,
        "RXING-BENCH-1234",
        300,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("code128", "short_alnum"),
        BarcodeFormat::CODE_128,
        "CODE128-BENCH",
        300,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("code128", "long_numeric_40d"),
        BarcodeFormat::CODE_128,
        "0123456789012345678901234567890123456789",
        400,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("ean8", "8digits"),
        BarcodeFormat::EAN_8,
        "48512343",
        200,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("ean13", "13digits"),
        BarcodeFormat::EAN_13,
        "8413000065504",
        300,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("itf", "14digits"),
        BarcodeFormat::ITF,
        "30712345000010",
        300,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("telepen", "ascii"),
        BarcodeFormat::TELEPEN,
        "Wikipedia",
        300,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("upca", "12digits"),
        BarcodeFormat::UPC_A,
        "023942431015",
        300,
        100,
        &default_hints,
    );
    bench_encode(
        &mut group,
        BenchmarkId::new("upce", "8digits"),
        BarcodeFormat::UPC_E,
        "01234565",
        200,
        100,
        &default_hints,
    );

    group.finish();
}

fn all_encode_benches(c: &mut Criterion) {
    encode_2d(c);
    #[cfg(feature = "oned")]
    encode_1d(c);
}

criterion_group!(benches, all_encode_benches);
criterion_main!(benches);
