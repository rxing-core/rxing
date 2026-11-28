use std::collections::HashSet;
use std::hint::black_box;
use std::path::Path;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use rxing::common::HybridBinarizer;
use rxing::{
    BarcodeFormat, BinaryBitmap, BufferedImageLuminanceSource, DecodeHintValue, DecodeHints, Reader,
};

#[cfg(feature = "aztec")]
use rxing::aztec::AztecReader;
#[cfg(feature = "datamatrix")]
use rxing::datamatrix::DataMatrixReader;
#[cfg(feature = "maxicode")]
use rxing::maxicode::MaxiCodeReader;
#[cfg(feature = "oned")]
use rxing::oned::{
    CodaBarReader, Code39Reader, Code93Reader, Code128Reader, EAN8Reader, EAN13Reader, ITFReader,
    TelepenReader, UPCAReader, UPCEReader,
    cpp::ODReader,
    rss::{RSS14Reader, expanded::RSSExpandedReader},
};
#[cfg(feature = "pdf417")]
use rxing::pdf417::PDF417Reader;
#[cfg(feature = "qrcode")]
use rxing::qrcode::{QRCodeReader, cpp_port::QrReader};

fn load_source(path: impl AsRef<Path>) -> BufferedImageLuminanceSource {
    BufferedImageLuminanceSource::new(
        image::open(path.as_ref())
            .unwrap_or_else(|e| panic!("failed to open {}: {e}", path.as_ref().display())),
    )
}

fn make_bitmap(
    source: &BufferedImageLuminanceSource,
) -> BinaryBitmap<HybridBinarizer<BufferedImageLuminanceSource>> {
    // BufferedImageLuminanceSource wraps an Arc-backed Luma8Source, so cloning is O(1)
    // while HybridBinarizer starts with an empty OnceCell cache on every iteration.
    BinaryBitmap::new(HybridBinarizer::new(source.clone()))
}

fn bench_e2e<R: Reader>(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    id: BenchmarkId,
    path: &str,
    expected_format: BarcodeFormat,
    hints: &DecodeHints,
    mut make_reader: impl FnMut() -> R,
) {
    let source = load_source(path);

    // Verify correctness once before timing so broken inputs fail fast.
    {
        let mut reader = make_reader();
        let mut bm = make_bitmap(&source);
        let res = reader
            .decode_with_hints(&mut bm, hints)
            .unwrap_or_else(|e| panic!("failed to decode {path} ({expected_format:?}): {e:?}"));
        assert_eq!(
            res.getBarcodeFormat(),
            &expected_format,
            "decoded unexpected format for {path}"
        );
    }

    let mut reader = make_reader();
    group.bench_function(id, |b| {
        b.iter(|| {
            let mut bm = make_bitmap(&source);
            reader.reset();
            reader
                .decode_with_hints(black_box(&mut bm), black_box(hints))
                .expect("decode must succeed")
        });
    });
}

fn bench_cached<R: Reader>(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    id: BenchmarkId,
    path: &str,
    expected_format: BarcodeFormat,
    hints: &DecodeHints,
    mut reader: R,
) {
    let source = load_source(path);
    let mut bm = make_bitmap(&source);

    // Intentionally pre-populate the binarizer cache so this group isolates pure decoder cost.
    let res = reader
        .decode_with_hints(&mut bm, hints)
        .unwrap_or_else(|e| {
            panic!("cached bench failed to decode {path} ({expected_format:?}): {e:?}")
        });
    assert_eq!(res.getBarcodeFormat(), &expected_format);

    group.bench_function(id, |b| {
        b.iter(|| {
            reader.reset();
            reader
                .decode_with_hints(black_box(&mut bm), black_box(hints))
                .expect("decode must succeed")
        });
    });
}

fn decode_formats_e2e(c: &mut Criterion) {
    let mut group = c.benchmark_group("decode_formats_e2e");
    let default_hints = DecodeHints::default();
    let try_harder_hints = DecodeHints::default().with(DecodeHintValue::TryHarder(true));

    #[cfg(feature = "aztec")]
    {
        bench_e2e(
            &mut group,
            BenchmarkId::new("aztec", "clean"),
            "test_resources/blackbox/aztec-1/abc-37x37.png",
            BarcodeFormat::AZTEC,
            &default_hints,
            || AztecReader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("aztec", "photo"),
            "test_resources/blackbox/aztec-2/01.png",
            BarcodeFormat::AZTEC,
            &default_hints,
            || AztecReader,
        );
    }

    #[cfg(feature = "datamatrix")]
    {
        bench_e2e(
            &mut group,
            BenchmarkId::new("datamatrix", "clean_45x40"),
            "test_resources/blackbox/datamatrix-1/C40.png",
            BarcodeFormat::DATA_MATRIX,
            &default_hints,
            || DataMatrixReader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("datamatrix", "photo"),
            "test_resources/benchmark/android-2/datamatrix-1.png",
            BarcodeFormat::DATA_MATRIX,
            &default_hints,
            || DataMatrixReader,
        );
    }

    #[cfg(feature = "maxicode")]
    {
        bench_e2e(
            &mut group,
            BenchmarkId::new("maxicode", "pure"),
            "test_resources/blackbox/maxicode-1/1.png",
            BarcodeFormat::MAXICODE,
            &default_hints,
            MaxiCodeReader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("maxicode", "try_harder"),
            "test_resources/blackbox/maxicode-1/1.png",
            BarcodeFormat::MAXICODE,
            &try_harder_hints,
            MaxiCodeReader::default,
        );
    }

    #[cfg(feature = "pdf417")]
    {
        bench_e2e(
            &mut group,
            BenchmarkId::new("pdf417", "clean"),
            "test_resources/blackbox/pdf417-1/01.png",
            BarcodeFormat::PDF_417,
            &default_hints,
            || PDF417Reader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("pdf417", "photo"),
            "test_resources/benchmark/android-2/pdf417-1.png",
            BarcodeFormat::PDF_417,
            &default_hints,
            || PDF417Reader,
        );
    }

    #[cfg(feature = "qrcode")]
    {
        bench_e2e(
            &mut group,
            BenchmarkId::new("qrcode_cpp", "clean"),
            "test_resources/blackbox/qrcode-2/1.png",
            BarcodeFormat::QR_CODE,
            &default_hints,
            || QrReader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("qrcode_cpp", "photo"),
            "test_resources/benchmark/android-2/qrcode-1.png",
            BarcodeFormat::QR_CODE,
            &default_hints,
            || QrReader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("qrcode_cpp", "stylized_try_harder"),
            "test_resources/blackbox/github_issue_cases/stylized_qr_issue_128.jpg",
            BarcodeFormat::QR_CODE,
            &try_harder_hints,
            || QrReader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("qrcode_legacy", "clean"),
            "test_resources/blackbox/qrcode-2/1.png",
            BarcodeFormat::QR_CODE,
            &default_hints,
            || QRCodeReader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("qrcode_legacy", "photo"),
            "test_resources/benchmark/android-2/qrcode-1.png",
            BarcodeFormat::QR_CODE,
            &default_hints,
            || QRCodeReader,
        );

        let micro_qr_hints =
            DecodeHints::default().with(DecodeHintValue::PossibleFormats(HashSet::from([
                BarcodeFormat::MICRO_QR_CODE,
            ])));
        bench_e2e(
            &mut group,
            BenchmarkId::new("micro_qr", "clean"),
            "test_resources/blackbox/cpp/microqrcode-1/M3-Mixed.png",
            BarcodeFormat::MICRO_QR_CODE,
            &micro_qr_hints,
            || QrReader,
        );

        let rmqr_hints =
            DecodeHints::default().with(DecodeHintValue::PossibleFormats(HashSet::from([
                BarcodeFormat::RECTANGULAR_MICRO_QR_CODE,
            ])));
        bench_e2e(
            &mut group,
            BenchmarkId::new("rmqr", "clean"),
            "test_resources/blackbox/cpp/rmqrcode-1/R17x139.png",
            BarcodeFormat::RECTANGULAR_MICRO_QR_CODE,
            &rmqr_hints,
            || QrReader,
        );
    }

    #[cfg(feature = "oned")]
    {
        bench_e2e(
            &mut group,
            BenchmarkId::new("codabar", "clean"),
            "test_resources/blackbox/codabar-1/02.png",
            BarcodeFormat::CODABAR,
            &default_hints,
            CodaBarReader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("code39", "clean"),
            "test_resources/blackbox/code39-1/1.png",
            BarcodeFormat::CODE_39,
            &default_hints,
            Code39Reader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("code39", "photo"),
            "test_resources/benchmark/android-2/code39-1.png",
            BarcodeFormat::CODE_39,
            &default_hints,
            Code39Reader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("code93", "clean"),
            "test_resources/blackbox/code93-1/1.png",
            BarcodeFormat::CODE_93,
            &default_hints,
            Code93Reader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("code128", "clean"),
            "test_resources/blackbox/code128-1/1.png",
            BarcodeFormat::CODE_128,
            &default_hints,
            || Code128Reader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("code128", "photo"),
            "test_resources/benchmark/android-2/code128-1.png",
            BarcodeFormat::CODE_128,
            &default_hints,
            || Code128Reader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("ean8", "clean"),
            "test_resources/blackbox/ean8-1/1.png",
            BarcodeFormat::EAN_8,
            &default_hints,
            || EAN8Reader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("ean13", "clean"),
            "test_resources/blackbox/ean13-1/1.png",
            BarcodeFormat::EAN_13,
            &default_hints,
            || EAN13Reader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("ean13", "photo"),
            "test_resources/benchmark/android-2/ean13-1.png",
            BarcodeFormat::EAN_13,
            &default_hints,
            || EAN13Reader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("ean13", "with_extension"),
            "test_resources/blackbox/upcean-extension-1/1.png",
            BarcodeFormat::EAN_13,
            &default_hints,
            || EAN13Reader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("itf", "clean"),
            "test_resources/blackbox/itf-1/1.png",
            BarcodeFormat::ITF,
            &default_hints,
            ITFReader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("itf", "photo"),
            "test_resources/benchmark/android-2/itf-1.png",
            BarcodeFormat::ITF,
            &default_hints,
            ITFReader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("rss14", "clean"),
            "test_resources/blackbox/rss14-1/3.png",
            BarcodeFormat::RSS_14,
            &default_hints,
            RSS14Reader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("rss_expanded", "clean"),
            "test_resources/blackbox/rssexpanded-1/1.png",
            BarcodeFormat::RSS_EXPANDED,
            &default_hints,
            RSSExpandedReader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("rss_expanded_stacked", "clean"),
            "test_resources/blackbox/rssexpandedstacked-1/1.png",
            BarcodeFormat::RSS_EXPANDED,
            &default_hints,
            RSSExpandedReader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("telepen", "clean"),
            "test_resources/blackbox/telepen-1/02.png",
            BarcodeFormat::TELEPEN,
            &default_hints,
            TelepenReader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("upca", "photo"),
            "test_resources/benchmark/android-2/upca-1.png",
            BarcodeFormat::UPC_A,
            &default_hints,
            UPCAReader::default,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("upce", "clean"),
            "test_resources/blackbox/upce-1/1.png",
            BarcodeFormat::UPC_E,
            &default_hints,
            || UPCEReader,
        );
        bench_e2e(
            &mut group,
            BenchmarkId::new("dx_film_edge", "try_harder"),
            "test_resources/blackbox/dxfilmedge-1/2.png",
            BarcodeFormat::DXFilmEdge,
            &try_harder_hints,
            || ODReader::new(&try_harder_hints),
        );
    }

    group.finish();
}

/// Isolates pure detection + decoding cost on an already-binarized `BinaryBitmap`
/// (matching the pre-cached behavior, made explicit for profiling decoder changes).
fn decode_formats_cached_bitmap(c: &mut Criterion) {
    let mut group = c.benchmark_group("decode_formats_cached_bitmap");
    let default_hints = DecodeHints::default();

    #[cfg(feature = "aztec")]
    bench_cached(
        &mut group,
        BenchmarkId::new("aztec", "clean"),
        "test_resources/blackbox/aztec-1/abc-37x37.png",
        BarcodeFormat::AZTEC,
        &default_hints,
        AztecReader,
    );

    #[cfg(feature = "datamatrix")]
    bench_cached(
        &mut group,
        BenchmarkId::new("datamatrix", "photo"),
        "test_resources/benchmark/android-2/datamatrix-1.png",
        BarcodeFormat::DATA_MATRIX,
        &default_hints,
        DataMatrixReader,
    );

    #[cfg(feature = "pdf417")]
    bench_cached(
        &mut group,
        BenchmarkId::new("pdf417", "photo"),
        "test_resources/benchmark/android-2/pdf417-1.png",
        BarcodeFormat::PDF_417,
        &default_hints,
        PDF417Reader,
    );

    #[cfg(feature = "qrcode")]
    {
        bench_cached(
            &mut group,
            BenchmarkId::new("qrcode_cpp", "clean"),
            "test_resources/blackbox/qrcode-2/1.png",
            BarcodeFormat::QR_CODE,
            &default_hints,
            QrReader,
        );
        bench_cached(
            &mut group,
            BenchmarkId::new("qrcode_legacy", "clean"),
            "test_resources/blackbox/qrcode-2/1.png",
            BarcodeFormat::QR_CODE,
            &default_hints,
            QRCodeReader,
        );
    }

    #[cfg(feature = "oned")]
    {
        bench_cached(
            &mut group,
            BenchmarkId::new("code128", "photo"),
            "test_resources/benchmark/android-2/code128-1.png",
            BarcodeFormat::CODE_128,
            &default_hints,
            Code128Reader,
        );
        bench_cached(
            &mut group,
            BenchmarkId::new("ean13", "photo"),
            "test_resources/benchmark/android-2/ean13-1.png",
            BarcodeFormat::EAN_13,
            &default_hints,
            EAN13Reader,
        );
    }

    group.finish();
}

criterion_group!(benches, decode_formats_e2e, decode_formats_cached_bitmap);
criterion_main!(benches);
