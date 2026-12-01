//! Macros that implement the standard [`Reader`](crate::Reader) and [`Writer`](crate::Writer)
//! traits for one-dimensional barcode symbologies.
//!
//! A 1D symbology implements the format-specific trait ([`OneDReader`](crate::oned::OneDReader),
//! [`UPCEANReader`](crate::oned::UPCEANReader) or
//! [`OneDimensionalCodeWriter`](crate::oned::OneDimensionalCodeWriter)), and these macros fill in
//! the generic trait on top of it. They only delegate to plain functions in [`crate::oned`]
//! ([`decode_with_rotation`](crate::oned::decode_with_rotation) and
//! [`encode_with_checks`](crate::oned::encode_with_checks)), so a type that needs something
//! different, such as generics or a custom `reset`, can write the same short impl by hand.
//!
//! All paths go through `$crate`, so the macros work from other crates without extra imports.

/// Implements [`Reader`](crate::Reader) for a type that implements
/// [`OneDReader`](crate::oned::OneDReader).
///
/// `decode_with_hints` calls [`decode_with_rotation`](crate::oned::decode_with_rotation), which
/// scans the image and, with [`DecodeHints::TryHarder`](crate::DecodeHints::TryHarder), retries
/// on the image rotated 90°. `decode` and `reset` use the trait defaults.
///
/// For UPC/EAN readers, use [`impl_upcean_reader!`](crate::oned::impl_upcean_reader) instead.
///
/// # Example
///
/// ```
/// use rxing::{BarcodeFormat, DecodeHints, Exceptions, RXingResult, common::{BitArray, Result}};
/// use rxing::oned::OneDReader;
///
/// #[derive(Default)]
/// struct MyReader;
///
/// impl OneDReader for MyReader {
///     fn decode_row(&mut self, _row_number: u32, _row: &BitArray, _hints: &DecodeHints) -> Result<RXingResult> {
///         Err(Exceptions::NOT_FOUND)
///     }
/// }
///
/// rxing::oned::impl_oned_reader!(MyReader);
/// ```
#[cfg(feature = "decoders")]
#[doc(hidden)]
#[macro_export]
macro_rules! __rxing_impl_oned_reader {
    ($reader:ty) => {
        impl $crate::Reader for $reader {
            fn decode_with_hints<B: $crate::Binarizer>(
                &mut self,
                image: &mut $crate::BinaryBitmap<B>,
                hints: &$crate::DecodeHints,
            ) -> $crate::common::Result<$crate::RXingResult> {
                $crate::oned::decode_with_rotation(self, image, hints)
            }
        }
    };
}

/// Implements [`Reader`](crate::Reader) and [`OneDReader`](crate::oned::OneDReader) for a type
/// that implements [`UPCEANReader`](crate::oned::UPCEANReader).
///
/// `Reader` is implemented as in [`impl_oned_reader!`](crate::oned::impl_oned_reader).
/// `OneDReader::decode_row` finds the start guard pattern with
/// [`UPCEANReader::find_start_guard_pattern`](crate::oned::UPCEANReader::find_start_guard_pattern)
/// and decodes from there with
/// [`UPCEANReader::decodeRowWithGuardRange`](crate::oned::UPCEANReader::decodeRowWithGuardRange).
#[cfg(feature = "decoders")]
#[doc(hidden)]
#[macro_export]
macro_rules! __rxing_impl_upcean_reader {
    ($reader:ty) => {
        $crate::oned::impl_oned_reader!($reader);

        impl $crate::oned::OneDReader for $reader {
            fn decode_row(
                &mut self,
                row_number: u32,
                row: &$crate::common::BitArray,
                hints: &$crate::DecodeHints,
            ) -> $crate::common::Result<$crate::RXingResult> {
                let start_guard_range =
                    <Self as $crate::oned::UPCEANReader>::find_start_guard_pattern(self, row)?;
                <Self as $crate::oned::UPCEANReader>::decodeRowWithGuardRange(
                    self,
                    row_number,
                    row,
                    &start_guard_range,
                    hints,
                )
            }
        }
    };
}

/// Implements [`Writer`](crate::Writer) for a type that implements
/// [`OneDimensionalCodeWriter`](crate::oned::OneDimensionalCodeWriter).
///
/// `encode_with_hints` calls [`encode_with_checks`](crate::oned::encode_with_checks), which
/// validates the arguments, encodes the contents and renders them with the margin from the hints.
/// `encode` uses the trait default.
///
/// # Example
///
/// ```
/// use rxing::{BarcodeFormat, Writer, common::Result};
/// use rxing::oned::OneDimensionalCodeWriter;
///
/// struct MyWriter;
///
/// impl OneDimensionalCodeWriter for MyWriter {
///     fn encode_oned(&self, contents: &str) -> Result<Vec<bool>> {
///         Ok(contents.chars().map(|c| c == '1').collect())
///     }
/// }
///
/// rxing::oned::impl_oned_writer!(MyWriter);
///
/// let matrix = MyWriter.encode("1011", &BarcodeFormat::CODE_128, 0, 0).unwrap();
/// assert_eq!(matrix.getWidth(), 4 + 10); // the code plus the default margin
/// ```
#[cfg(feature = "encoders")]
#[doc(hidden)]
#[macro_export]
macro_rules! __rxing_impl_oned_writer {
    ($writer:ty) => {
        impl $crate::Writer for $writer {
            fn encode_with_hints(
                &self,
                contents: &str,
                format: &$crate::BarcodeFormat,
                width: i32,
                height: i32,
                hints: &$crate::EncodeHints,
            ) -> $crate::common::Result<$crate::common::BitMatrix> {
                $crate::oned::encode_with_checks(self, contents, format, width, height, hints)
            }
        }
    };
}

#[cfg(feature = "decoders")]
#[doc(inline)]
pub use crate::__rxing_impl_oned_reader as impl_oned_reader;

#[cfg(feature = "decoders")]
#[doc(inline)]
pub use crate::__rxing_impl_upcean_reader as impl_upcean_reader;

#[cfg(feature = "encoders")]
#[doc(inline)]
pub use crate::__rxing_impl_oned_writer as impl_oned_writer;
