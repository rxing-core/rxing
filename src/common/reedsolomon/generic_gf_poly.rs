/*
 * Copyright 2007 ZXing authors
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

//package com.google.zxing.common.reedsolomon;

use std::fmt;

use crate::Exceptions;
use crate::common::Result;

use super::{GenericGF, GenericGFRef};

/// Represents a polynomial whose coefficients are elements of a GF.
/// Instances of this class are immutable.
///
/// Much credit is due to William Rucklidge since portions of this code are an indirect
/// port of his C++ Reed-Solomon implementation.
///
/// Author: Sean Owen
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenericGFPoly {
    field: GenericGFRef,
    coefficients: Vec<i32>,
}

impl GenericGFPoly {
    /// # Arguments
    ///
    /// - `field`: the `GenericGF` instance representing the field to use to perform computations
    /// - `coefficients`: coefficients as ints representing elements of GF(size), arranged from most
    ///   significant (highest-power term) coefficient to least significant
    ///
    /// # Errors
    ///
    /// - `Exceptions::ILLEGAL_ARGUMENT` if argument is null or empty, or if leading coefficient is
    ///   0 and this is not a constant polynomial (that is, it is not the monomial "0")
    pub fn new<T: Copy>(field: GenericGFRef, coefficients: &[T]) -> Result<Self>
    where
        i32: From<T>,
    {
        if coefficients.is_empty() {
            return Err(Exceptions::illegal_argument_with(
                "coefficients cannot be empty",
            ));
        }
        // The only generic work is widening to `i32`; trimming is done once in `from_coefficients`.
        Self::from_coefficients(field, coefficients.iter().map(|&c| i32::from(c)).collect())
    }

    /// Build a polynomial from owned `i32` coefficients (most-significant first), stripping any
    /// leading zeros. Non-generic so it is compiled once regardless of the input codeword type.
    pub(super) fn from_coefficients(
        field: GenericGFRef,
        mut coefficients: Vec<i32>,
    ) -> Result<Self> {
        if coefficients.is_empty() {
            return Err(Exceptions::illegal_argument_with(
                "coefficients cannot be empty",
            ));
        }
        if coefficients.len() > 1 && coefficients[0] == 0 {
            // Leading term must be non-zero for anything except the constant polynomial "0"
            match coefficients.iter().position(|&c| c != 0) {
                // All zero: collapse to the monomial "0".
                None => coefficients.truncate(1),
                Some(first_non_zero) => {
                    coefficients.drain(..first_non_zero);
                }
            }
        }
        Ok(Self {
            field,
            coefficients,
        })
    }

    pub const fn getCoefficients(&self) -> &Vec<i32> {
        &self.coefficients
    }

    /// Returns degree of this polynomial.
    pub fn getDegree(&self) -> usize {
        self.coefficients.len() - 1
    }

    /// Returns true iff this polynomial is the monomial "0".
    pub fn isZero(&self) -> bool {
        self.coefficients[0] == 0
    }

    /// Returns coefficient of x^degree term in this polynomial.
    pub fn getCoefficient(&self, degree: usize) -> i32 {
        self.coefficients[self.coefficients.len() - 1 - degree]
    }

    /// Returns evaluation of this polynomial at a given point.
    pub fn evaluateAt(&self, a: usize) -> i32 {
        if a == 0 {
            // Just return the x^0 coefficient
            return self.getCoefficient(0);
        }
        if a == 1 {
            // Just the sum of the coefficients
            let mut result = 0;
            for coefficient in &self.coefficients {
                //for (int coefficient : coefficients) {
                result = GenericGF::addOrSubtract(result, *coefficient);
            }
            return result;
        }
        let log = self.field.log_table();
        let exp = self.field.exp_table();
        let log_a = log[a] as usize;
        let mut result = self.coefficients[0];
        for &coeff in &self.coefficients[1..] {
            let prod = if result == 0 {
                0
            } else {
                exp[log[result as usize] as usize + log_a] as i32
            };
            result = GenericGF::addOrSubtract(prod, coeff);
        }
        result
    }

    pub fn addOrSubtract(&self, other: &GenericGFPoly) -> Result<GenericGFPoly> {
        if self.field != other.field {
            return Err(Exceptions::illegal_argument_with(
                "GenericGFPolys do not have same GenericGF field",
            ));
        }
        if self.isZero() {
            return Ok(other.clone());
        }
        if other.isZero() {
            return Ok(self.clone());
        }

        let (smallerCoefficients, largerCoefficients) =
            if self.coefficients.len() > other.coefficients.len() {
                (other.coefficients.as_slice(), self.coefficients.as_slice())
            } else {
                (self.coefficients.as_slice(), other.coefficients.as_slice())
            };

        let mut sumDiff = vec![0; largerCoefficients.len()];
        let lengthDiff = largerCoefficients.len() - smallerCoefficients.len();
        // Copy high-order terms only found in higher-degree polynomial's coefficients
        sumDiff[0..lengthDiff].clone_from_slice(&largerCoefficients[0..lengthDiff]);

        for i in lengthDiff..largerCoefficients.len() {
            sumDiff[i] = GenericGF::addOrSubtract(
                smallerCoefficients[i - lengthDiff],
                largerCoefficients[i],
            );
        }

        GenericGFPoly::from_coefficients(self.field, sumDiff)
    }

    pub fn multiply(&self, other: &GenericGFPoly) -> Result<GenericGFPoly> {
        if self.field != other.field {
            return Err(Exceptions::illegal_argument_with(
                "GenericGFPolys do not have same GenericGF field",
            ));
        }
        if self.isZero() || other.isZero() {
            return Ok(self.getZero());
        }
        let aCoefficients = &self.coefficients;
        let aLength = aCoefficients.len();
        let bCoefficients = &other.coefficients;
        let bLength = bCoefficients.len();
        let mut product = vec![0; aLength + bLength - 1];
        let log = self.field.log_table();
        let exp = self.field.exp_table();
        for (i, &aCoeff) in aCoefficients.iter().enumerate() {
            if aCoeff == 0 {
                continue;
            }
            let log_a = log[aCoeff as usize] as usize;
            let prod_slice = &mut product[i..i + bLength];
            for (prod, &bCoeff) in prod_slice.iter_mut().zip(bCoefficients.iter()) {
                if bCoeff != 0 {
                    *prod = GenericGF::addOrSubtract(
                        *prod,
                        exp[log_a + log[bCoeff as usize] as usize] as i32,
                    );
                }
            }
        }
        GenericGFPoly::from_coefficients(self.field, product)
    }

    pub fn multiply_with_scalar(&self, scalar: i32) -> GenericGFPoly {
        if scalar == 0 {
            return self.getZero();
        }
        if scalar == 1 {
            return self.clone();
        }
        let log = self.field.log_table();
        let exp = self.field.exp_table();
        let log_scalar = log[scalar as usize] as usize;
        let product = self
            .coefficients
            .iter()
            .map(|&c| {
                if c == 0 {
                    0
                } else {
                    exp[log[c as usize] as usize + log_scalar] as i32
                }
            })
            .collect();
        GenericGFPoly::from_coefficients(self.field, product).unwrap()
    }

    pub fn getZero(&self) -> Self {
        GenericGFPoly::from_coefficients(self.field, vec![0]).unwrap()
    }

    pub fn getOne(&self) -> Self {
        GenericGFPoly::from_coefficients(self.field, vec![1]).unwrap()
    }

    pub fn multiply_by_monomial(&self, degree: usize, coefficient: i32) -> Result<GenericGFPoly> {
        if coefficient == 0 {
            return Ok(self.getZero());
        }
        let size = self.coefficients.len();
        let mut product = vec![0; size + degree];
        if coefficient == 1 {
            product[..size].copy_from_slice(&self.coefficients);
        } else {
            let log = self.field.log_table();
            let exp = self.field.exp_table();
            let log_coeff = log[coefficient as usize] as usize;
            for (prod, &c) in product[..size].iter_mut().zip(self.coefficients.iter()) {
                if c != 0 {
                    *prod = exp[log[c as usize] as usize + log_coeff] as i32;
                }
            }
        }
        GenericGFPoly::from_coefficients(self.field, product)
    }

    pub fn divide(&self, other: &GenericGFPoly) -> Result<(GenericGFPoly, GenericGFPoly)> {
        if self.field != other.field {
            return Err(Exceptions::illegal_argument_with(
                "GenericGFPolys do not have same GenericGF field",
            ));
        }
        if other.isZero() {
            return Err(Exceptions::illegal_argument_with("Divide by 0"));
        }

        let mut quotient = self.getZero();
        let mut remainder = self.clone();

        let denominator_leading_term = other.getCoefficient(other.getDegree());
        let inverse_denominator_leading_term = match self.field.inverse(denominator_leading_term) {
            Ok(val) => val,
            Err(_issue) => return Err(Exceptions::illegal_argument_with("arithmetic issue")),
        };

        while remainder.getDegree() >= other.getDegree() && !remainder.isZero() {
            let degree_difference = remainder.getDegree() - other.getDegree();
            let scale = self.field.multiply(
                remainder.getCoefficient(remainder.getDegree()),
                inverse_denominator_leading_term,
            );
            let term = other.multiply_by_monomial(degree_difference, scale)?;
            let iteration_quotient = GenericGF::buildMonomial(self.field, degree_difference, scale);
            quotient = quotient.addOrSubtract(&iteration_quotient)?;
            remainder = remainder.addOrSubtract(&term)?;
        }

        Ok((quotient, remainder))
    }
}

impl fmt::Display for GenericGFPoly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.isZero() {
            return write!(f, "0");
        }
        let mut result = String::with_capacity(8 * self.getDegree());
        for degree in (0..=self.getDegree()).rev() {
            //for (int degree = getDegree(); degree >= 0; degree--) {
            let mut coefficient = self.getCoefficient(degree);
            if coefficient != 0 {
                if coefficient < 0 {
                    if degree == self.getDegree() {
                        result.push('-');
                    } else {
                        result.push_str(" - ");
                    }
                    coefficient = -coefficient;
                } else if !result.is_empty() {
                    result.push_str(" + ");
                }
                if (degree == 0 || coefficient != 1)
                    && let Ok(alpha_power) = self.field.log(coefficient)
                {
                    if alpha_power == 0 {
                        result.push('1');
                    } else if alpha_power == 1 {
                        result.push('a');
                    } else {
                        result.push_str("a^");
                        result.push_str(&format!("{alpha_power}"));
                    }
                }
                if degree != 0 {
                    if degree == 1 {
                        result.push('x');
                    } else {
                        result.push_str("x^");
                        result.push_str(&format!("{degree}"));
                    }
                }
            }
        }
        write!(f, "{result}")
    }
}
