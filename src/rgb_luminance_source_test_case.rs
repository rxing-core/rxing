/*
 * Copyright 2014 ZXing authors
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

// package com.google.zxing;

// import org.junit.Assert;
// import org.junit.Test;

// /**
//  * Tests {@link RGBLuminanceSource}.
//  */
// public final class RGBLuminanceSourceTestCase extends Assert {

use std::borrow::Cow;

use crate::{LuminanceSource, RGBLuminanceSource};

const SRC_DATA: [u32; 9] = [
    0x000000, 0x7F7F7F, 0xFFFFFF, 0xFF0000, 0x00FF00, 0x0000FF, 0x0000FF, 0x00FF00, 0xFF0000,
];

#[test]
fn testCrop() {
    let SOURCE = RGBLuminanceSource::new_with_width_height_pixels(3, 3, SRC_DATA.as_ref()).unwrap();

    assert!(SOURCE.is_crop_supported());
    let cropped = SOURCE.crop(1, 1, 1, 1).unwrap();
    assert_eq!(1, cropped.get_height());
    assert_eq!(1, cropped.get_width());
    assert_eq!(Some(Cow::Owned(vec![0x7F])), cropped.get_row(0));
}

#[test]
fn testMatrix() {
    let SOURCE = RGBLuminanceSource::new_with_width_height_pixels(3, 3, SRC_DATA.as_ref()).unwrap();

    assert_eq!(
        &[0x00, 0x7F, 0xFF, 0x3F, 0x7F, 0x3F, 0x3F, 0x7F, 0x3F],
        &*SOURCE.get_matrix()
    );
    let croppedFullWidth = SOURCE.crop(0, 1, 3, 2).unwrap();
    assert_eq!(
        &[0x3F, 0x7F, 0x3F, 0x3F, 0x7F, 0x3F],
        &*croppedFullWidth.get_matrix()
    );
    let croppedCorner = SOURCE.crop(1, 1, 2, 2).unwrap();
    assert_eq!(&[0x7F, 0x3F, 0x7F, 0x3F], &*croppedCorner.get_matrix());
}

#[test]
fn testGetRow() {
    let SOURCE = RGBLuminanceSource::new_with_width_height_pixels(3, 3, SRC_DATA.as_ref()).unwrap();

    assert_eq!(Some(Cow::Owned(vec![0x3F, 0x7F, 0x3F])), SOURCE.get_row(2));
}

/// A crop narrower than its source must read every row with its own width.
#[test]
fn testGetRowOfCrop() {
    // luminance of each pixel is 10 * y + x
    let pixels: Vec<u32> = (0..36).map(|i| (10 * (i / 6) + i % 6) * 0x010101).collect();
    let source = RGBLuminanceSource::new_with_width_height_pixels(6, 6, &pixels).unwrap();

    let crop = source.crop(1, 2, 4, 3).unwrap();
    assert_eq!(Some(Cow::Owned(vec![21, 22, 23, 24])), crop.get_row(0));
    assert_eq!(Some(Cow::Owned(vec![31, 32, 33, 34])), crop.get_row(1));
    assert_eq!(Some(Cow::Owned(vec![41, 42, 43, 44])), crop.get_row(2));
    assert_eq!(None, crop.get_row(3));
    assert_eq!(42, crop.get_luma8_point(1, 2));

    // a crop of the crop
    let inner = crop.crop(1, 1, 2, 2).unwrap();
    assert_eq!(Some(Cow::Owned(vec![32, 33])), inner.get_row(0));
    assert_eq!(Some(Cow::Owned(vec![42, 43])), inner.get_row(1));
    assert_eq!(&[32, 33, 42, 43], &*inner.get_matrix());
}

#[test]
fn testCropKeepsInvert() {
    let mut source =
        RGBLuminanceSource::new_with_width_height_pixels(3, 3, SRC_DATA.as_ref()).unwrap();
    source.invert();

    let crop = source.crop(1, 1, 2, 1).unwrap();
    assert_eq!(
        source.get_row(1).unwrap()[1..],
        crop.get_row(0).unwrap()[..]
    );
}

#[test]
fn testCropOutsideImage() {
    let SOURCE = RGBLuminanceSource::new_with_width_height_pixels(3, 3, SRC_DATA.as_ref()).unwrap();

    assert!(SOURCE.crop(0, 0, 3, 3).is_ok());
    assert!(SOURCE.crop(1, 0, 3, 1).is_err());
    assert!(SOURCE.crop(0, 1, 1, 3).is_err());
    assert!(SOURCE.crop(4, 0, 1, 1).is_err());
}

// #[test]
// fn testToString() {
//   let SOURCE = RGBLuminanceSource::new_with_width_height_pixels(3,3,&src_data.to_vec());

//   assert_eq!("#+ \n#+#\n#+#\n", SOURCE.toString());
// }

// }
