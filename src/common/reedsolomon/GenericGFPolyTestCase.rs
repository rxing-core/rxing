/*
 * Copyright 2018 ZXing authors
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

//! Tests `GenericGFPoly`.

//package com.google.zxing.common.reedsolomon;

//import org.junit.Assert;
//import org.junit.Test;

use super::{GenericGF, GenericGFPoly};

//const FIELD: GenericGF = super::QR_CODE_FIELD_256;

#[test]
fn testPolynomialString() {
    let FIELD = super::PredefinedGenericGF::QrCodeField256.into();
    let fz = super::GenericGFPoly::new(FIELD, &[0; 1]).unwrap();

    assert_eq!("0", fz.getZero().to_string());
    let n1mono = GenericGF::buildMonomial(FIELD, 0, -1);
    assert_eq!("-1", n1mono.to_string());
    let p = GenericGFPoly::new(FIELD, &[3, 0, -2, 1, 1]).unwrap();
    assert_eq!("a^25x^4 - ax^2 + x + 1", p.to_string());
    let p = GenericGFPoly::new(FIELD, &[3]).unwrap();
    assert_eq!("a^25", p.to_string());
}

#[test]
fn testZero() {
    let FIELD = super::PredefinedGenericGF::QrCodeField256.into();
    let fz = super::GenericGFPoly::new(FIELD, &[0; 1]).unwrap();

    assert_eq!(fz.getZero(), GenericGF::buildMonomial(FIELD, 1, 0));
    assert_eq!(
        fz.getZero(),
        GenericGF::buildMonomial(FIELD, 1, 2).multiply_with_scalar(0)
    );
}

#[test]
fn testEvaluate() {
    let FIELD = super::PredefinedGenericGF::QrCodeField256.into();

    assert_eq!(3, GenericGF::buildMonomial(FIELD, 0, 3).evaluateAt(0));
}

mod fast_paths {
    //! The polynomial operations look up `exp`/`log` tables directly instead of calling
    //! `GenericGF::multiply`. These tests compare them with naive versions built on `multiply`
    //! (itself checked against an independent oracle in `generic_gf`).

    use super::super::{GenericGF, GenericGFPoly, GenericGFRef, PredefinedGenericGF};

    fn fields() -> [GenericGFRef; 4] {
        [
            PredefinedGenericGF::AztecParam.into(),
            PredefinedGenericGF::MaxicodeField64.into(),
            PredefinedGenericGF::QrCodeField256.into(),
            PredefinedGenericGF::AztecData12.into(),
        ]
    }

    /// Deterministic coefficient vectors that include zeros (exercising the skip branches),
    /// ones, and the largest element.
    fn sample_polys(field: GenericGFRef) -> Vec<Vec<i32>> {
        let max = field.getSize() as i32 - 1;
        let mut x = 0x9E37_79B9_u32;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x
        };
        let mut polys = vec![
            vec![0],
            vec![1],
            vec![max],
            vec![1, 0, 0, max],
            vec![max, 0, 1, 0, 0, 2],
        ];
        for len in [3, 7, 16] {
            let mut p: Vec<i32> = (0..len)
                .map(|_| {
                    let r = next();
                    if r % 4 == 0 { 0 } else { (r >> 8) as i32 & max }
                })
                .collect();
            if p[0] == 0 {
                p[0] = 1;
            }
            polys.push(p);
        }
        polys
    }

    fn naive_multiply(field: GenericGFRef, a: &[i32], b: &[i32]) -> Vec<i32> {
        let mut out = vec![0; a.len() + b.len() - 1];
        for (i, &x) in a.iter().enumerate() {
            for (j, &y) in b.iter().enumerate() {
                out[i + j] ^= field.multiply(x, y);
            }
        }
        out
    }

    fn poly(field: GenericGFRef, coefficients: &[i32]) -> GenericGFPoly {
        GenericGFPoly::new(field, coefficients).unwrap()
    }

    #[test]
    fn multiply_matches_naive() {
        for field in fields() {
            let polys = sample_polys(field);
            for a in &polys {
                for b in &polys {
                    let fast = poly(field, a).multiply(&poly(field, b)).unwrap();
                    let naive = poly(field, &naive_multiply(field, a, b));
                    assert_eq!(
                        fast.getCoefficients(),
                        naive.getCoefficients(),
                        "{field} {a:?} * {b:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn multiply_with_scalar_matches_naive() {
        for field in fields() {
            let max = field.getSize() as i32 - 1;
            for a in sample_polys(field) {
                for scalar in [0, 1, 2, max, field.exp(max - 1)] {
                    let fast = poly(field, &a).multiply_with_scalar(scalar);
                    let naive: Vec<i32> = a.iter().map(|&c| field.multiply(c, scalar)).collect();
                    assert_eq!(
                        fast.getCoefficients(),
                        poly(field, &naive).getCoefficients(),
                        "{field} {a:?} * {scalar}"
                    );
                }
            }
        }
    }

    #[test]
    fn multiply_by_monomial_matches_naive() {
        for field in fields() {
            let max = field.getSize() as i32 - 1;
            for a in sample_polys(field) {
                for degree in [0, 1, 5] {
                    for coefficient in [0, 1, 3, max] {
                        let fast = poly(field, &a)
                            .multiply_by_monomial(degree, coefficient)
                            .unwrap();
                        let mut naive: Vec<i32> =
                            a.iter().map(|&c| field.multiply(c, coefficient)).collect();
                        naive.resize(a.len() + degree, 0);
                        assert_eq!(
                            fast.getCoefficients(),
                            poly(field, &naive).getCoefficients(),
                            "{field} {a:?} * {coefficient}x^{degree}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn evaluate_at_matches_horner_with_multiply() {
        for field in fields() {
            let size = field.getSize();
            let points: Vec<usize> = if size <= 256 {
                (0..size).collect()
            } else {
                vec![0, 1, 2, 3, size / 2, size - 2, size - 1]
            };
            for a in sample_polys(field) {
                let p = poly(field, &a);
                for &x in &points {
                    let expected = p.getCoefficients().iter().fold(0, |acc, &c| {
                        GenericGF::addOrSubtract(field.multiply(acc, x as i32), c)
                    });
                    assert_eq!(p.evaluateAt(x), expected, "{field} {a:?} at {x}");
                }
            }
        }
    }
}
