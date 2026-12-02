#![cfg(feature = "decoders")]
use std::io::Read;

use image::DynamicImage;
use rxing::{Dimension, Reader};

#[cfg(feature = "encoders")]
use rxing::Writer;

#[cfg(feature = "multi_barcode_readers")]
#[test]
fn issue_27_part_2() {
    let mut data = Vec::new();
    std::fs::File::open("test_resources/blackbox/github_issue_cases/panic_data2_issue_27.bin")
        .unwrap()
        .read_to_end(&mut data)
        .unwrap();

    rxing::helpers::detect_multiple_in_luma(data, 720, 618).unwrap_or_default();
}

#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "datamatrix"
))]
#[test]
fn issue_28() {
    use rxing::DecodeHints;

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));
    rxing::helpers::detect_multiple_in_file_with_hints("test_resources/blackbox/github_issue_cases/226611447-be6041dc-5b21-42fe-827b-068ccc59082c.png", &mut hints).unwrap_or_default();
}

#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "full_barcode_format_support"
))]
#[test]
fn dynamsoft_all_supported_formats_image_fault() {
    use rxing::DecodeHints;

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));
    let results = rxing::helpers::detect_multiple_in_file_with_hints(
        "test_resources/blackbox/multi-1/AllSupportedBarcodeTypes.png",
        &mut hints,
    )
    .expect("must not fault during read");

    assert!(
        results.len() >= 11,
        "regression detection, base count of 11 codes"
    );

    // ToDo: This test is incomplete. Some that should be detected aren't, and some that are detected shouldn't be.
}

#[cfg(all(feature = "image", feature = "multi_barcode_readers", feature = "oned"))]
#[test]
fn zxing_bench_issue_1() {
    use rxing::BarcodeFormat;
    use rxing::DecodeHints;

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));
    let results = rxing::helpers::detect_multiple_in_file_with_hints(
        "test_resources/blackbox/github_issue_cases/170050507-1f10f0ef-82ca-4e14-a2d2-4b288ec54809.png",
        &mut hints,
    )
    .expect("must not fault during read");

    assert_eq!(
        results.len(),
        9,
        "must detect 9 barcodes, found: {}",
        results.len()
    );

    assert_eq!(results[0].getText(), "CODE39");
    assert_eq!(results[0].getBarcodeFormat(), &BarcodeFormat::CODE_39);

    assert_eq!(results[1].getText(), "012345");
    assert_eq!(results[1].getBarcodeFormat(), &BarcodeFormat::CODABAR);

    assert_eq!(results[2].getText(), "CODE128");
    assert_eq!(results[2].getBarcodeFormat(), &BarcodeFormat::CODE_128);

    assert_eq!(results[3].getText(), "00123456");
    assert_eq!(results[3].getBarcodeFormat(), &BarcodeFormat::ITF);

    assert_eq!(results[4].getText(), "CODE93");
    assert_eq!(results[4].getBarcodeFormat(), &BarcodeFormat::CODE_93);

    assert_eq!(results[5].getText(), "012345678905");
    assert_eq!(results[5].getBarcodeFormat(), &BarcodeFormat::UPC_A);

    assert_eq!(results[6].getText(), "01234565");
    assert_eq!(results[6].getBarcodeFormat(), &BarcodeFormat::EAN_8);

    assert_eq!(results[7].getText(), "01234565");
    assert_eq!(results[7].getBarcodeFormat(), &BarcodeFormat::UPC_E);

    assert_eq!(results[8].getText(), "1234567890128");
    assert_eq!(results[8].getBarcodeFormat(), &BarcodeFormat::EAN_13);

    /*
       Found 9 results
       Result 0:
       (code 39) CODE39
       Result 1:
       (codabar) 012345
       Result 2:
       (code 128) CODE128
       Result 3:
       (itf) 00123456
       Result 4:
       (code 93) CODE93
       Result 5:
       (upc a) 012345678905
       Result 6:
       (ean 8) 01234565
       Result 7:
       (upc e) 01234565
       Result 8:
       (ean 13) 1234567890128

    */
}

#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "datamatrix"
))]
#[test]
fn issue_48() {
    use rxing::BarcodeFormat;
    use rxing::DecodeHints;

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));
    let results = rxing::helpers::detect_multiple_in_file_with_hints(
        "test_resources/blackbox/github_issue_cases/300908088-2b3ffe34-1067-48c9-8663-f841b5d0acf6.png",
        &mut hints,
    )
    .expect("must not fault during read");

    /*
       Found 3 results
       Result 0:
       (datamatrix) This is a Data Matrix by TEC-IT
       Result 1:
       (datamatrix) This is a Data Matrix by TEC-IT
       Result 2:
       (datamatrix) Hello world
    */

    assert_eq!(
        results.len(),
        3,
        "must detect 3 barcodes, found: {}",
        results.len()
    );

    assert_eq!(results[0].getText(), "This is a Data Matrix by TEC-IT");
    assert_eq!(results[0].getBarcodeFormat(), &BarcodeFormat::DATA_MATRIX);

    assert_eq!(results[1].getText(), "This is a Data Matrix by TEC-IT");
    assert_eq!(results[1].getBarcodeFormat(), &BarcodeFormat::DATA_MATRIX);

    assert_eq!(results[2].getText(), "Hello world");
    assert_eq!(results[2].getBarcodeFormat(), &BarcodeFormat::DATA_MATRIX);
}

#[cfg(all(feature = "image", feature = "multi_barcode_readers", feature = "oned"))]
#[test]
fn zxing_bench_grey_image_issue_luma8_image() {
    use image::DynamicImage;
    use rxing::{
        BarcodeFormat, BinaryBitmap, BufferedImageLuminanceSource, DecodeHints, Exceptions,
        MultiUseMultiFormatReader,
        common::HybridBinarizer,
        multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader},
    };

    const FILE_NAME: &str = "test_resources/blackbox/github_issue_cases/170050507-1f10f0ef-82ca-4e14-a2d2-4b288ec54809.png";

    let mut hints = DecodeHints::default();

    let img = DynamicImage::from(
        image::open(FILE_NAME)
            .map_err(|e| Exceptions::runtime_with(format!("couldn't read {FILE_NAME}: {e}")))
            .unwrap()
            .to_luma8(),
    );
    let multi_format_reader = MultiUseMultiFormatReader::default();
    let mut scanner = GenericMultipleBarcodeReader::new(multi_format_reader);

    hints.TryHarder = Some(true);

    let results = scanner
        .decode_multiple_with_hints(
            &mut BinaryBitmap::new(HybridBinarizer::new(BufferedImageLuminanceSource::new(img))),
            &hints,
        )
        .expect("must not fault during read");

    assert_eq!(
        results.len(),
        9,
        "must detect 9 barcodes, found: {}",
        results.len()
    );

    assert_eq!(results[0].getText(), "CODE39");
    assert_eq!(results[0].getBarcodeFormat(), &BarcodeFormat::CODE_39);

    assert_eq!(results[1].getText(), "012345");
    assert_eq!(results[1].getBarcodeFormat(), &BarcodeFormat::CODABAR);

    assert_eq!(results[2].getText(), "CODE128");
    assert_eq!(results[2].getBarcodeFormat(), &BarcodeFormat::CODE_128);

    assert_eq!(results[3].getText(), "00123456");
    assert_eq!(results[3].getBarcodeFormat(), &BarcodeFormat::ITF);

    assert_eq!(results[4].getText(), "CODE93");
    assert_eq!(results[4].getBarcodeFormat(), &BarcodeFormat::CODE_93);

    assert_eq!(results[5].getText(), "012345678905");
    assert_eq!(results[5].getBarcodeFormat(), &BarcodeFormat::UPC_A);

    assert_eq!(results[6].getText(), "01234565");
    assert_eq!(results[6].getBarcodeFormat(), &BarcodeFormat::EAN_8);

    assert_eq!(results[7].getText(), "01234565");
    assert_eq!(results[7].getBarcodeFormat(), &BarcodeFormat::UPC_E);

    assert_eq!(results[8].getText(), "1234567890128");
    assert_eq!(results[8].getBarcodeFormat(), &BarcodeFormat::EAN_13);

    /*
       Found 9 results
       Result 0:
       (code 39) CODE39
       Result 1:
       (codabar) 012345
       Result 2:
       (code 128) CODE128
       Result 3:
       (itf) 00123456
       Result 4:
       (code 93) CODE93
       Result 5:
       (upc a) 012345678905
       Result 6:
       (ean 8) 01234565
       Result 7:
       (upc e) 01234565
       Result 8:
       (ean 13) 1234567890128

    */
}

#[cfg(all(feature = "image", feature = "multi_barcode_readers", feature = "oned"))]
#[test]
fn zxing_bench_grey_image_issue_raw_luma8() {
    use rxing::{
        BarcodeFormat, BinaryBitmap, DecodeHints, Exceptions, Luma8LuminanceSource,
        MultiUseMultiFormatReader,
        common::HybridBinarizer,
        multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader},
    };

    const FILE_NAME: &str = "test_resources/blackbox/github_issue_cases/170050507-1f10f0ef-82ca-4e14-a2d2-4b288ec54809.png";

    let mut hints = DecodeHints::default();

    let img = image::open(FILE_NAME)
        .map_err(|e| Exceptions::runtime_with(format!("couldn't read {FILE_NAME}: {e}")))
        .unwrap();
    let multi_format_reader = MultiUseMultiFormatReader::default();
    let mut scanner = GenericMultipleBarcodeReader::new(multi_format_reader);

    hints.TryHarder = Some(true);

    let results = scanner
        .decode_multiple_with_hints(
            &mut BinaryBitmap::new(HybridBinarizer::new(
                Luma8LuminanceSource::new(img.to_luma8().into_raw(), img.width(), img.height())
                    .expect("must not fault during Luma8LuminanceSource creation"),
            )),
            &hints,
        )
        .expect("must not fault during read");

    assert_eq!(
        results.len(),
        9,
        "must detect 9 barcodes, found: {}",
        results.len()
    );

    assert_eq!(results[0].getText(), "CODE39");
    assert_eq!(results[0].getBarcodeFormat(), &BarcodeFormat::CODE_39);

    assert_eq!(results[1].getText(), "012345");
    assert_eq!(results[1].getBarcodeFormat(), &BarcodeFormat::CODABAR);

    assert_eq!(results[2].getText(), "CODE128");
    assert_eq!(results[2].getBarcodeFormat(), &BarcodeFormat::CODE_128);

    assert_eq!(results[3].getText(), "00123456");
    assert_eq!(results[3].getBarcodeFormat(), &BarcodeFormat::ITF);

    assert_eq!(results[4].getText(), "CODE93");
    assert_eq!(results[4].getBarcodeFormat(), &BarcodeFormat::CODE_93);

    assert_eq!(results[5].getText(), "012345678905");
    assert_eq!(results[5].getBarcodeFormat(), &BarcodeFormat::UPC_A);

    assert_eq!(results[6].getText(), "01234565");
    assert_eq!(results[6].getBarcodeFormat(), &BarcodeFormat::EAN_8);

    assert_eq!(results[7].getText(), "01234565");
    assert_eq!(results[7].getBarcodeFormat(), &BarcodeFormat::UPC_E);

    assert_eq!(results[8].getText(), "1234567890128");
    assert_eq!(results[8].getBarcodeFormat(), &BarcodeFormat::EAN_13);

    /*
       Found 9 results
       Result 0:
       (code 39) CODE39
       Result 1:
       (codabar) 012345
       Result 2:
       (code 128) CODE128
       Result 3:
       (itf) 00123456
       Result 4:
       (code 93) CODE93
       Result 5:
       (upc a) 012345678905
       Result 6:
       (ean 8) 01234565
       Result 7:
       (upc e) 01234565
       Result 8:
       (ean 13) 1234567890128

    */
}

#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "oned",
    feature = "qrcode"
))]
#[test]
fn test_issue_49() {
    use rxing::{
        BarcodeFormat, BinaryBitmap, DecodeHints, Exceptions, Luma8LuminanceSource,
        MultiUseMultiFormatReader,
        common::HybridBinarizer,
        multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader},
    };

    const FILE_NAME: &str = "test_resources/blackbox/github_issue_cases/345143005-4538852a-242a-4f77-87cc-fefb66856ecf.png";
    let mut hints = DecodeHints::default();

    let img = image::open(FILE_NAME)
        .map_err(|e| Exceptions::runtime_with(format!("couldn't read {FILE_NAME}: {e}")))
        .unwrap();
    let multi_format_reader = MultiUseMultiFormatReader::default();
    let mut scanner = GenericMultipleBarcodeReader::new(multi_format_reader);

    hints.TryHarder = Some(true);

    let results = scanner
        .decode_multiple_with_hints(
            &mut BinaryBitmap::new(HybridBinarizer::new(
                Luma8LuminanceSource::new(img.to_luma8().into_raw(), img.width(), img.height())
                    .expect("must not fault during Luma8LuminanceSource creation"),
            )),
            &hints,
        )
        .expect("must not fault during read");

    assert_eq!(results.len(), 3);

    let itf_result = results
        .iter()
        .find(|r| r.getBarcodeFormat() == &BarcodeFormat::ITF)
        .expect("must find an ITF barcode");

    const EXPECTED_ITF_TEXT: &str = "85680000000343202687700000014672192100000000";

    assert_eq!(EXPECTED_ITF_TEXT, itf_result.getText());
}

#[cfg(all(feature = "image", feature = "oned"))]
#[test]
fn test_issue_50() {
    use rxing::{
        BarcodeFormat, BinaryBitmap, DecodeHints, Exceptions, Luma8LuminanceSource,
        MultiUseMultiFormatReader, Reader, common::HybridBinarizer,
    };

    const FILE_NAME: &str = "test_resources/blackbox/github_issue_cases/346304318-16acfb7a-4a41-4b15-af78-7ccf061e72bd.png";
    let mut hints = DecodeHints::default();

    let img = image::open(FILE_NAME)
        .map_err(|e| Exceptions::runtime_with(format!("couldn't read {FILE_NAME}: {e}")))
        .unwrap();
    let mut scanner = MultiUseMultiFormatReader::default();

    hints.TryHarder = Some(true);
    hints.PureBarcode = Some(true);

    let result = scanner
        .decode_with_hints(
            &mut BinaryBitmap::new(HybridBinarizer::new(
                Luma8LuminanceSource::new(img.to_luma8().into_raw(), img.width(), img.height())
                    .expect("must not fault during Luma8LuminanceSource creation"),
            )),
            &hints,
        )
        .expect("must not fault during read");

    const EXPECTED_FORMAT: &BarcodeFormat = &BarcodeFormat::ITF;
    const EXPECTED_ITF_TEXT: &str = "85680000001403303242024070501202400002535294";

    assert_eq!(EXPECTED_ITF_TEXT, result.getText());

    assert_eq!(EXPECTED_FORMAT, result.getBarcodeFormat());
}

#[cfg(all(feature = "image", feature = "oned"))]
#[test]
fn test_issue_50_2() {
    use rxing::{
        BarcodeFormat, BinaryBitmap, DecodeHints, Exceptions, Luma8LuminanceSource,
        MultiUseMultiFormatReader, Reader, common::AdaptiveThresholdBinarizer,
    };

    const FILE_NAME: &str = "test_resources/blackbox/github_issue_cases/346304318-16acfb7a-4a41-4b15-af78-7ccf061e72bd.png";
    let mut hints = DecodeHints::default();

    let img = image::open(FILE_NAME)
        .map_err(|e| Exceptions::runtime_with(format!("couldn't read {FILE_NAME}: {e}")))
        .unwrap();
    let mut scanner = MultiUseMultiFormatReader::default();

    hints.TryHarder = Some(true);

    let result = scanner
        .decode_with_hints(
            &mut BinaryBitmap::new(AdaptiveThresholdBinarizer::new(
                Luma8LuminanceSource::new(img.to_luma8().into_raw(), img.width(), img.height())
                    .expect("must not fault during Luma8LuminanceSource creation"),
                1,
            )),
            &hints,
        )
        .expect("must not fault during read");

    const EXPECTED_FORMAT: &BarcodeFormat = &BarcodeFormat::ITF;
    const EXPECTED_ITF_TEXT: &str = "85680000001403303242024070501202400002535294";

    assert_eq!(EXPECTED_ITF_TEXT, result.getText());

    assert_eq!(EXPECTED_FORMAT, result.getBarcodeFormat());
}

#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "datamatrix"
))]
#[test]
fn issue_51_multiple_detection() {
    use image::DynamicImage;
    use rxing::{
        BinaryBitmap, BufferedImageLuminanceSource, DecodeHints, Exceptions,
        MultiUseMultiFormatReader,
        common::HybridBinarizer,
        multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader},
    };

    const FILE_NAME: &str = "test_resources/blackbox/github_issue_cases/349949736-8e3b9d66-d114-41ca-a8e0-f1332d111827.jpeg";

    let mut hints = DecodeHints::default();

    let img = DynamicImage::from(
        image::open(FILE_NAME)
            .map_err(|e| Exceptions::runtime_with(format!("couldn't read {FILE_NAME}: {e}")))
            .unwrap()
            .to_luma8(),
    );
    let multi_format_reader = MultiUseMultiFormatReader::default();
    let mut scanner = GenericMultipleBarcodeReader::new(multi_format_reader);

    hints.TryHarder = Some(true);

    let results = scanner
        .decode_multiple_with_hints(
            &mut BinaryBitmap::new(HybridBinarizer::new(BufferedImageLuminanceSource::new(img))),
            &hints,
        )
        .expect("must not fault during read image 1");

    assert_eq!(
        results.len(),
        1,
        "must detect 1 barcodes, found: {}",
        results.len()
    );

    const FILE_NAME2: &str = "test_resources/blackbox/github_issue_cases/349949791-1e8b67a7-0994-46fb-bd86-a5f3cd79f0e5.jpeg";

    let mut hints = DecodeHints::default();

    let img = DynamicImage::from(
        image::open(FILE_NAME2)
            .map_err(|e| Exceptions::runtime_with(format!("couldn't read {FILE_NAME2}: {e}")))
            .unwrap()
            .to_luma8(),
    );
    let multi_format_reader = MultiUseMultiFormatReader::default();
    let mut scanner = GenericMultipleBarcodeReader::new(multi_format_reader);

    hints.TryHarder = Some(true);

    let results = scanner
        .decode_multiple_with_hints(
            &mut BinaryBitmap::new(HybridBinarizer::new(BufferedImageLuminanceSource::new(img))),
            &hints,
        )
        .expect("must not fault during read of image 2");

    assert_eq!(
        results.len(),
        1,
        "must detect 1 barcodes, found: {}",
        results.len()
    );
}

#[cfg(all(feature = "image", feature = "multi_barcode_readers"))]
#[test]
fn issue_58() {
    use rxing::{DecodeHints, Exceptions};

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));
    assert!(
        rxing::helpers::detect_multiple_in_file_with_hints(
            "test_resources/blackbox/github_issue_cases/empty_issue_58.png",
            &mut hints
        )
        .is_err_and(|e| { e == Exceptions::NOT_FOUND })
    );

    hints.PureBarcode = Some(true);

    assert!(
        rxing::helpers::detect_multiple_in_file_with_hints(
            "test_resources/blackbox/github_issue_cases/empty_issue_58.png",
            &mut hints
        )
        .is_err_and(|e| { e == Exceptions::NOT_FOUND })
    );
}

#[cfg(all(
    feature = "image",
    feature = "datamatrix",
    feature = "encoders",
    feature = "decoders"
))]
#[test]
fn issue_59() {
    use rand::prelude::*;
    use rxing::{BufferedImageLuminanceSource, DecodeHints, EncodeHints};

    const TEST_SIZE: usize = 1400;
    const TEST_2_SIZE: usize = 100;

    let mut rnd_data = [0; TEST_SIZE];
    rand::rng().fill_bytes(&mut rnd_data);
    let data = rnd_data.into_iter().map(|c| c as char).collect::<String>();

    let writer = rxing::datamatrix::DataMatrixWriter;
    let data_matrix = writer
        .encode(&data, &rxing::BarcodeFormat::DATA_MATRIX, 0, 0)
        .expect("must encode with size of 500");

    let mut rnd_data_2 = [0; TEST_2_SIZE];
    rand::rng().fill_bytes(&mut rnd_data_2);
    let data2 = rnd_data_2
        .into_iter()
        .map(|c| c as char)
        .collect::<String>();

    #[allow(deprecated)]
    let hints =
        EncodeHints::default().with(rxing::EncodeHintValue::MinSize(Dimension::new(48, 48)));
    let data_matrix_2 = writer
        .encode_with_hints(&data2, &rxing::BarcodeFormat::DATA_MATRIX, 0, 0, &hints)
        .expect("must encode with minimum size of 48x48");

    let decode_hints = DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));

    let img: DynamicImage = data_matrix.into();
    let ls = BufferedImageLuminanceSource::new(img);
    let mut bb = rxing::BinaryBitmap::new(rxing::common::HybridBinarizer::new(ls));
    let detection = rxing::MultiFormatReader::default()
        .decode_with_hints(&mut bb, &decode_hints)
        .expect("must decode first image");
    assert_eq!(detection.getText(), data);

    let img: DynamicImage = data_matrix_2.into();
    let ls = BufferedImageLuminanceSource::new(img);
    let mut bb = rxing::BinaryBitmap::new(rxing::common::HybridBinarizer::new(ls));
    let detection = rxing::MultiFormatReader::default()
        .decode_with_hints(&mut bb, &decode_hints)
        .expect("must decode first image");
    assert_eq!(detection.getText(), data2);
}

#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "datamatrix",
    feature = "oned"
))]
#[test]
fn issue_69_timed() {
    use std::{sync::mpsc, thread, time::Duration};

    use rxing::DecodeHints;

    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        // Capture panic so the test can surface it
        let mut hints: DecodeHints =
            DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));

        use std::panic::{AssertUnwindSafe, catch_unwind};
        let r = catch_unwind(AssertUnwindSafe(|| {
            assert!(rxing::helpers::detect_multiple_in_file_with_hints(
        "test_resources/blackbox/github_issue_cases/481273207-b43215de-7369-4a04-a695-984f27fd1225.jpg",
        &mut hints
    ).is_ok())
        }));
        let _ = tx.send(r);
    });

    // Unoptimized builds run this search several times slower, so they get a longer limit; the
    // release limit is the one that guards against regressions.
    let limit = if cfg!(debug_assertions) {
        Duration::from_secs(180)
    } else {
        Duration::from_secs(30)
    };
    match rx.recv_timeout(limit) {
        Ok(Ok(())) => {} // finished in time
        Ok(Err(e)) => panic!("search panicked with: {e:?}"),
        Err(_) => panic!("search timed out"), // did not finish in time
    }
}

#[cfg(all(
    feature = "image",
    feature = "multi_barcode_readers",
    feature = "datamatrix",
    feature = "oned"
))]
#[test]
fn issue_69() {
    use rxing::DecodeHints;

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));
    let results = rxing::helpers::detect_multiple_in_file_with_hints(
        "test_resources/blackbox/github_issue_cases/481273207-b43215de-7369-4a04-a695-984f27fd1225.jpg",
        &mut hints
    ).expect("should return results from decoding");

    assert!(
        results.len() >= 5,
        "Search should return at least 5 results"
    );

    /*

    Found 5 results
    Result 0:
    (datamatrix) 011060329549205420151734113010D24121203
    Result 1:
    (datamatrix) 01106032951299431726113010M8190P
    Result 2:
    (code 128) 01106032954920542015
    Result 3:
    (datamatrix) 0110603295041283202217350131104559233
    Result 4:
    (code 128) 1734113010D24121203
     */
}

#[cfg(all(feature = "image", feature = "multi_barcode_readers"))]
#[test]
fn issue_78_subtract_with_overflow() {
    use rxing::DecodeHints;

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));

    let mut data_1 = Vec::new();
    std::fs::File::open("test_resources/blackbox/github_issue_cases/subtract-with-overflow-qrcode-detector-1-issue-78.bin")
        .unwrap()
        .read_to_end(&mut data_1)
        .unwrap();
    rxing::helpers::detect_multiple_in_luma_with_hints(data_1, 682, 504, &mut hints)
        .unwrap_or_default();

    let mut data_2 = Vec::new();
    std::fs::File::open("test_resources/blackbox/github_issue_cases/subtract-with-overflow-qrcode-detector-2-issue-78.bin")
        .unwrap()
        .read_to_end(&mut data_2)
        .unwrap();

    rxing::helpers::detect_multiple_in_luma_with_hints(data_2, 678, 504, &mut hints)
        .unwrap_or_default();

    let mut data_3 = Vec::new();
    std::fs::File::open(
        "test_resources/blackbox/github_issue_cases/subtract-with-overflow-version-issue-78.bin",
    )
    .unwrap()
    .read_to_end(&mut data_3)
    .unwrap();

    rxing::helpers::detect_multiple_in_luma_with_hints(data_3, 672, 504, &mut hints)
        .unwrap_or_default();
}

#[cfg(all(feature = "image", feature = "multi_barcode_readers"))]
#[test]
fn issue_83_subtract_with_overflow() {
    use rxing::DecodeHints;

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));

    let mut data = Vec::new();
    std::fs::File::open("test_resources/blackbox/github_issue_cases/subtract-with-overflow-readsymmetricpattern-issue-83.bin")
        .unwrap()
        .read_to_end(&mut data)
        .unwrap();
    rxing::helpers::detect_multiple_in_luma_with_hints(data, 75, 80, &mut hints)
        .unwrap_or_default();
}

#[cfg(all(feature = "image", feature = "multi_barcode_readers"))]
#[test]
fn test_zero_size_image_issue_86() {
    use rxing::DecodeHints;

    let mut hints: DecodeHints =
        DecodeHints::default().with(rxing::DecodeHintValue::TryHarder(true));

    let data = Vec::new();
    let res = rxing::helpers::detect_multiple_in_luma_with_hints(data, 0, 0, &mut hints);
    assert!(res.is_err());
}

#[cfg(all(feature = "image", feature = "aztec"))]
#[test]
fn issue_92() {
    use std::{sync::mpsc, thread, time::Duration};

    use rxing::BarcodeFormat;

    const IMAGE_1: &str = "test_resources/blackbox/github_issue_cases/issue_92_1.png";
    const IMAGE_2: &str = "test_resources/blackbox/github_issue_cases/issue_92_2.jpg";

    // Guard against a hang/deadlock regression, matching the original bug report, by running the
    // unrestricted (no format hint) decode on a background
    // thread with a timeout.
    for file_name in [IMAGE_1, IMAGE_2] {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            use std::panic::{AssertUnwindSafe, catch_unwind};
            let r = catch_unwind(AssertUnwindSafe(|| {
                let _ = rxing::helpers::detect_in_file(file_name, None);
            }));
            let _ = tx.send(r);
        });

        match rx.recv_timeout(Duration::from_secs(10)) {
            Ok(Ok(())) => {} // finished in time
            Ok(Err(e)) => panic!("{file_name}: decode panicked with: {e:?}"),
            Err(_) => panic!("{file_name}: decode timed out (hang regression)"),
        }
    }

    // Forcing Aztec specifically (bypassing the unrelated 1D false-positive risk above)
    // exercises the actual detector fix: image 1 should now decode.
    let result_1 = rxing::helpers::detect_in_file(IMAGE_1, Some(BarcodeFormat::AZTEC));
    assert!(
        result_1.is_ok(),
        "image 1 should now decode as Aztec: {result_1:?}"
    );
    assert_eq!(result_1.unwrap().getBarcodeFormat(), &BarcodeFormat::AZTEC);

    // Image 2 is a real photograph with distinct, more severe imaging noise not expected to
    // decode yet, just to fail cleanly rather than hang or panic (already covered above).
    let _ = rxing::helpers::detect_in_file(IMAGE_2, Some(BarcodeFormat::AZTEC));
}

/// <https://github.com/rxing-core/rxing/issues/62>
///
/// R7 (one-module-line-high) rMQR symbols failed to decode: `SampleRMQR`'s
/// `intersectQuads` must rotate the finder/sub pattern quads into canonical
/// orientation in place (as the C++ version does via pass-by-reference) because
/// the `dim.y <= 9` transform is built directly from their corner accessors.
#[cfg(feature = "image")]
#[test]
fn issue_62_rmqr_r7() {
    use rxing::{BarcodeFormat, DecodeHintValue, DecodeHints};

    const FILE_NAME: &str = "test_resources/blackbox/github_issue_cases/rmqr_R7x59_issue_62.png";

    let mut hints = DecodeHints::default().with(DecodeHintValue::TryHarder(true));
    let result = rxing::helpers::detect_in_file_with_hints(FILE_NAME, None, &mut hints)
        .expect("R7x59 rMQR symbol must decode");

    assert_eq!(
        result.getBarcodeFormat(),
        &BarcodeFormat::RECTANGULAR_MICRO_QR_CODE
    );
    assert_eq!(result.getText(), "This is ");
}

/// <https://github.com/rxing-core/rxing/issues/128>
///
/// Artistic QR code whose dark modules are drawn as thin wave strokes and small
/// dots, much smaller than the module cell. Detection succeeds, but centre-point
/// sampling reads ~29% of dark modules as light, exceeding EC level H capacity.
/// With `TryHarder`, the QR reader retries sampling from a dilated bit matrix.
#[cfg(feature = "image")]
#[test]
fn issue_128_stylized_qr() {
    use rxing::{BarcodeFormat, DecodeHintValue, DecodeHints};

    const FILE_NAME: &str = "test_resources/blackbox/github_issue_cases/stylized_qr_issue_128.jpg";

    let mut hints = DecodeHints::default().with(DecodeHintValue::TryHarder(true));
    let result = rxing::helpers::detect_in_file_with_hints(FILE_NAME, None, &mut hints)
        .expect("stylized QR code must decode with TryHarder");

    assert_eq!(result.getBarcodeFormat(), &BarcodeFormat::QR_CODE);
    assert_eq!(
        result.getText(),
        "WIFI:T:WPA;S:The Workshop Coffee;P:workshop27;;"
    );
}

/// Renders `content` as a stylized QR code: solid finder patterns, every other dark
/// module drawn as a small dot off the cell centre, so centre-point sampling misses it.
#[cfg(feature = "encoders")]
fn stylized_qr_luma(content: &str, module: u32) -> (Vec<u8>, u32) {
    use rxing::{BarcodeFormat, EncodeHintValue, EncodeHints, MultiFormatWriter};

    let hints = EncodeHints::default()
        .with(EncodeHintValue::Margin("0".into()))
        .with(EncodeHintValue::ErrorCorrection("H".into()));
    let bits = MultiFormatWriter
        .encode_with_hints(content, &BarcodeFormat::QR_CODE, 0, 0, &hints)
        .expect("encode");
    let n = bits.width();
    let quiet = 4 * module;
    let side = n * module + 2 * quiet;
    let mut luma = vec![255u8; (side * side) as usize];
    let in_finder = |x: u32, y: u32| (x < 7 || x >= n - 7) && y < 7 || x < 7 && y >= n - 7;
    for my in 0..n {
        for mx in 0..n {
            if !bits.get(mx, my) {
                continue;
            }
            let (from, to) = if in_finder(mx, my) {
                (0, module)
            } else {
                (module / 10, module * 4 / 10)
            };
            for py in from..to {
                for px in from..to {
                    let (x, y) = (quiet + mx * module + px, quiet + my * module + py);
                    luma[(y * side + x) as usize] = 0;
                }
            }
        }
    }
    (luma, side)
}

/// The dilation fallback for stylized QR codes (#128, PR #131) must also work when the
/// modules are large, e.g. a high-resolution photo of a code filling the frame.
#[cfg(feature = "encoders")]
#[test]
fn issue_128_stylized_qr_large_modules() {
    use rxing::{DecodeHintValue, DecodeHints};

    const CONTENT: &str = "https://example.com/stylized";
    for module in [20, 100, 170] {
        let (luma, side) = stylized_qr_luma(CONTENT, module);
        let mut hints = DecodeHints::default().with(DecodeHintValue::TryHarder(true));
        let result = rxing::helpers::detect_in_luma_with_hints(luma, side, side, None, &mut hints)
            .unwrap_or_else(|e| panic!("{module}px modules must decode with TryHarder: {e}"));
        assert_eq!(result.getText(), CONTENT, "{module}px modules");
    }
}

/// <https://github.com/rxing-core/rxing/issues/106>
///
/// DataMatrix input that does not fit the largest (144x144) symbol must be
/// rejected with an error instead of panicking.
#[cfg(all(feature = "encoders", feature = "datamatrix"))]
#[test]
fn issue_106_datamatrix_oversize() {
    use rxing::{BarcodeFormat, Exceptions, MultiFormatWriter};

    for (fits, too_big) in [
        ("x".repeat(2335), "x".repeat(2336)),
        ("9".repeat(3116), "9".repeat(3117)),
    ] {
        let matrix = MultiFormatWriter
            .encode(&fits, &BarcodeFormat::DATA_MATRIX, 0, 0)
            .expect("largest-symbol input must encode");
        assert_eq!((matrix.getWidth(), matrix.getHeight()), (144, 144));

        let result = MultiFormatWriter.encode(&too_big, &BarcodeFormat::DATA_MATRIX, 0, 0);
        assert!(
            matches!(result, Err(Exceptions::IllegalArgumentException(_))),
            "oversize input must be rejected: {:?}",
            result.map(|m| (m.getWidth(), m.getHeight()))
        );
    }
}

/// <https://github.com/rxing-core/rxing/issues/135>
///
/// Row run counts, run lengths and row widths must not be truncated to 16 bits.
#[cfg(feature = "qrcode")]
mod issue_135_wide_rows {
    use rxing::common::BitMatrix;
    use rxing::common::cpp_essentials::pattern::{GetPatternRowTP, PatternRow};
    use rxing::qrcode::cpp_port::detector::FindFinderPatterns;
    use rxing::{
        BinaryBitmap, Luma8LuminanceSource, MultiFormatReader, Reader, common::HybridBinarizer,
    };

    const MODULE: u32 = 8;
    const HEIGHT: u32 = 90;

    /// A matrix with `prefix` columns of one-pixel stripes (if `striped`) or white, followed by
    /// a single QR finder pattern of 7 modules at `x = prefix`, then a white quiet zone.
    fn finder_behind(prefix: u32, striped: bool) -> BitMatrix {
        let width = prefix + 7 * MODULE + 400;
        let mut m = BitMatrix::new(width, HEIGHT).unwrap();
        if striped {
            for y in 0..HEIGHT {
                for x in (1..prefix.saturating_sub(MODULE)).step_by(2) {
                    m.set(x, y);
                }
            }
        }
        let top = 10;
        for my in 0..7u32 {
            for mx in 0..7u32 {
                let ring = mx.min(my).min(6 - mx).min(6 - my);
                if ring != 1 {
                    for dy in 0..MODULE {
                        for dx in 0..MODULE {
                            m.set(prefix + mx * MODULE + dx, top + my * MODULE + dy);
                        }
                    }
                }
            }
        }
        m
    }

    fn assert_finds_finder(m: &BitMatrix, prefix: u32) {
        let found = FindFinderPatterns(m, true, 1);
        let expected_x = (prefix + 7 * MODULE / 2) as f32;
        assert!(
            found
                .iter()
                .any(|p| (p.p.x - expected_x).abs() < MODULE as f32),
            "finder pattern at x={expected_x} not found, got {:?}",
            found.iter().map(|p| p.p).collect::<Vec<_>>()
        );
    }

    #[test]
    fn row_with_65537_runs_does_not_panic() {
        let mut m = BitMatrix::new(65535, 16).unwrap();
        for y in 0..16 {
            for x in (0..65535).step_by(2) {
                m.set(x, y);
            }
        }
        let _ = FindFinderPatterns(&m, true, 1);
    }

    #[test]
    fn reader_on_65535_wide_stripes_does_not_panic() {
        let (w, h) = (65535u32, 16u32);
        let luma: Vec<u8> = (0..w * h)
            .map(|i| if (i % w) % 2 == 0 { 0 } else { 255 })
            .collect();
        let source = Luma8LuminanceSource::new(luma, w, h).unwrap();
        let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));
        assert!(MultiFormatReader::default().decode(&mut bitmap).is_err());
    }

    #[test]
    fn scan_reaches_pattern_beyond_65536_runs() {
        assert_finds_finder(&finder_behind(100_000, true), 100_000);
    }

    #[test]
    fn run_longer_than_u16_is_counted_exactly() {
        let m = BitMatrix::new(70_000, 1).unwrap();
        let mut row = PatternRow::default();
        GetPatternRowTP(&m, 0, &mut row, false);
        assert_eq!(
            row.into_iter().map(|r| r as u64).collect::<Vec<_>>(),
            vec![70_000]
        );
    }

    #[test]
    fn finder_behind_wide_margin_is_found() {
        assert_finds_finder(&finder_behind(4_464, false), 4_464);
        assert_finds_finder(&finder_behind(70_000, false), 70_000);
    }

    #[test]
    fn row_width_sum_is_not_truncated() {
        let mut m = BitMatrix::new(80_500, 1).unwrap();
        for x in (0..80_500).step_by(2) {
            m.set(x, 0);
        }
        let mut row = PatternRow::default();
        GetPatternRowTP(&m, 0, &mut row, false);
        assert_eq!(row.sum() as u64, 80_500);
    }
}
