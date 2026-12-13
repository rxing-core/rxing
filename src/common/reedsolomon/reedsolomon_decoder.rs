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

use crate::Exceptions;
use crate::common::Result;

use super::{GenericGF, GenericGFPoly, GenericGFRef};

/**
 * <p>Implements Reed-Solomon decoding, as the name implies.</p>
 *
 * <p>The algorithm will not be explained here, but the following references were helpful
 * in creating this implementation:</p>
 *
 * <ul>
 * <li>Bruce Maggs.
 * <a href="http://www.cs.cmu.edu/afs/cs.cmu.edu/project/pscico-guyb/realworld/www/rs_decode.ps">
 * "Decoding Reed-Solomon Codes"</a> (see discussion of Forney's Formula)</li>
 * <li>J.I. Hall. <a href="www.mth.msu.edu/~jhall/classes/codenotes/GRS.pdf">
 * "Chapter 5. Generalized Reed-Solomon Codes"</a>
 * (see discussion of Euclidean algorithm)</li>
 * </ul>
 *
 * <p>Much credit is due to William Rucklidge since portions of this code are an indirect
 * port of his C++ Reed-Solomon implementation.</p>
 *
 * @author Sean Owen
 * @author William Rucklidge
 * @author sanfordsquires
 */
pub struct ReedSolomonDecoder {
    field: GenericGFRef,
}

impl ReedSolomonDecoder {
    pub const fn new(field: GenericGFRef) -> Self {
        Self { field }
    }

    /**
     * <p>Decodes given set of received codewords, which include both data and error-correction
     * codewords. Really, this means it uses Reed-Solomon to detect and correct errors, in-place,
     * in the input.</p>
     *
     * @param received data and error-correction codewords
     * @param twoS number of error-correction codewords available
     * @throws ReedSolomonException if decoding fails for any reason
     */
    pub fn decode<T: Copy>(&self, received: &mut [T], twoS: i32) -> Result<usize>
    where
        i32: From<T>,
        T: TryFrom<i32>,
    {
        let poly = GenericGFPoly::new(self.field, received)?;
        // The error-location/magnitude search is `i32`-only; keep it monomorphization-free.
        let corrections = self.computeCorrections(&poly, received.len(), twoS)?;
        for &(position, error_magnitude) in &corrections {
            let updated = GenericGF::addOrSubtract(i32::from(received[position]), error_magnitude);
            received[position] = T::try_from(updated)
                .map_err(|_| Exceptions::reed_solomon_with("error magnitude out of range"))?;
        }
        Ok(corrections.len())
    }

    /// Detect errors in `poly` and return the `(position, magnitude)` corrections to apply to the
    /// received codewords. Returns an empty list when no errors are present. Non-generic so it is
    /// compiled once regardless of the codeword type passed to [`decode`].
    fn computeCorrections(
        &self,
        poly: &GenericGFPoly,
        received_len: usize,
        twoS: i32,
    ) -> Result<Vec<(usize, i32)>> {
        let mut syndromeCoefficients = vec![0; twoS as usize];
        let mut noError = true;
        for i in 0..twoS {
            //for (int i = 0; i < twoS; i++) {
            let eval = poly.evaluateAt(self.field.exp(i + self.field.getGeneratorBase()) as usize);
            let len = syndromeCoefficients.len();
            syndromeCoefficients[len - 1 - i as usize] = eval;
            if eval != 0 {
                noError = false;
            }
        }
        if noError {
            return Ok(Vec::new());
        }
        let Ok(syndrome) = GenericGFPoly::new::<i32>(self.field, &syndromeCoefficients) else {
            return Err(Exceptions::REED_SOLOMON);
        };
        let (sigma, omega) = self.runEuclideanAlgorithm(
            &GenericGF::buildMonomial(self.field, twoS as usize, 1),
            &syndrome,
            twoS as usize,
        )?;
        let errorLocations = self.findErrorLocations(&sigma, received_len)?;
        let errorMagnitudes = self.findErrorMagnitudes(&omega, &errorLocations)?;
        let mut corrections = Vec::with_capacity(errorLocations.len());
        for (error_location, error_magnitude) in errorLocations.iter().zip(errorMagnitudes) {
            // for i in 0..errorLocations.len() {
            //for (int i = 0; i < errorLocations.length; i++) {
            let log_value = self.field.log(*error_location as i32)?;
            if log_value > received_len as i32 - 1 {
                return Err(Exceptions::reed_solomon_with("Bad error location"));
            }
            let position: isize = received_len as isize - 1 - log_value as isize;
            if position < 0 {
                return Err(Exceptions::reed_solomon_with("Bad error location"));
            }
            corrections.push((position as usize, error_magnitude));
        }
        // Beyond the correction capacity, the locator's corrections may not reach a codeword.
        // The plainest case is a locator of degree 0 for syndromes that are not all zero: it
        // has no root, nothing is corrected, and the block would pass unchanged. So a block is
        // accepted only when every syndrome of the corrected block is zero. Syndromes are
        // linear, so each correction adds its own term to the received block's syndrome. A
        // block within the capacity decodes to its codeword and is never refused here. (Words
        // outside the field, which no symbol reader passes, have no codeword to reach: the
        // check then only repeats the arithmetic their received syndromes went through.)
        let order = self.field.getSize() as i64 - 1;
        for i in 0..twoS {
            let point = i64::from(i + self.field.getGeneratorBase());
            let mut syndrome = syndromeCoefficients[syndromeCoefficients.len() - 1 - i as usize];
            for &(position, magnitude) in &corrections {
                let power = (received_len - 1 - position) as i64;
                let term = self.field.exp(((point * power) % order) as i32);
                syndrome = GenericGF::addOrSubtract(syndrome, self.field.multiply(magnitude, term));
            }
            if syndrome != 0 {
                return Err(Exceptions::reed_solomon_with(
                    "Corrected block is not a codeword",
                ));
            }
        }
        Ok(corrections)
    }

    /// Returns `(sigma, omega)`: the error locator and the error evaluator.
    ///
    /// The polynomials live in plain coefficient buffers (most significant first, without a
    /// leading zero except in the zero polynomial `[0]`, exactly as [`GenericGFPoly`] normalizes
    /// them) that the steps update in place, instead of a new polynomial for every monomial,
    /// sum and product. Every coefficient goes through the same field operations as before.
    fn runEuclideanAlgorithm(
        &self,
        a: &GenericGFPoly,
        b: &GenericGFPoly,
        R: usize,
    ) -> Result<(GenericGFPoly, GenericGFPoly)> {
        // Assume a's degree is >= b's
        let (mut rLast, mut r) = if a.getDegree() < b.getDegree() {
            (b.getCoefficients().clone(), a.getCoefficients().clone())
        } else {
            (a.getCoefficients().clone(), b.getCoefficients().clone())
        };
        let mut tLast = vec![0];
        let mut t = vec![1];
        let mut q: Vec<i32> = Vec::new();
        let mut product: Vec<i32> = Vec::new();

        // Run Euclidean algorithm until r's degree is less than R/2
        while 2 * degree(&r) >= R {
            // rLastLast = rLast, rLast = r, then r starts as rLastLast; the same for t.
            std::mem::swap(&mut rLast, &mut r);
            std::mem::swap(&mut tLast, &mut t);

            // Divide rLastLast by rLast, with quotient in q and remainder in r
            if is_zero(&rLast) {
                // Oops, Euclidean algorithm already terminated?
                return Err(Exceptions::reed_solomon_with("r_{i-1} was zero"));
            }
            // An empty `q` is the zero polynomial: no quotient term yet.
            q.clear();
            let rLastDegree = degree(&rLast);
            let dltInverse = self.field.inverse(rLast[0])?;
            while degree(&r) >= rLastDegree && !is_zero(&r) {
                let degreeDiff = degree(&r) - rLastDegree;
                let scale = self.field.multiply(r[0], dltInverse);
                // The remainder's degree falls at every step, so the first term is the
                // quotient's leading one and every later term lands on a zero coefficient.
                if q.is_empty() {
                    q.resize(degreeDiff + 1, 0);
                }
                let quotientLength = q.len();
                q[quotientLength - 1 - degreeDiff] ^= scale;
                // r -= scale * x^degreeDiff * rLast, both aligned on their leading term.
                for (coefficient, &divisor) in r.iter_mut().zip(&rLast) {
                    *coefficient ^= self.field.multiply(divisor, scale);
                }
                normalize(&mut r);
            }

            // t = q * tLast + tLastLast, where t still holds tLastLast.
            if !q.is_empty() && !is_zero(&tLast) {
                product.clear();
                product.resize(q.len() + tLast.len() - 1, 0);
                for (i, &quotient) in q.iter().enumerate() {
                    if quotient == 0 {
                        continue;
                    }
                    for (sum, &factor) in product[i..].iter_mut().zip(&tLast) {
                        *sum ^= self.field.multiply(quotient, factor);
                    }
                }
                if is_zero(&t) {
                    std::mem::swap(&mut t, &mut product);
                } else {
                    // Add the shorter polynomial into the longer one, aligned on x^0.
                    if product.len() >= t.len() {
                        std::mem::swap(&mut t, &mut product);
                    }
                    let offset = t.len() - product.len();
                    for (sum, &addend) in t[offset..].iter_mut().zip(&product) {
                        *sum ^= addend;
                    }
                    normalize(&mut t);
                }
            }

            if degree(&r) >= rLastDegree {
                let r = GenericGFPoly::from_coefficients(self.field, r)?;
                let rLast = GenericGFPoly::from_coefficients(self.field, rLast)?;
                return Err(Exceptions::reed_solomon_with(format!(
                    "Division algorithm failed to reduce polynomial? r: {r}, rLast: {rLast}"
                )));
            }
        }

        let sigmaTildeAtZero = t[t.len() - 1];
        if sigmaTildeAtZero == 0 {
            return Err(Exceptions::reed_solomon_with("sigmaTilde(0) was zero"));
        }

        let Ok(inverse) = self.field.inverse(sigmaTildeAtZero) else {
            return Err(Exceptions::reed_solomon_with("ArithmetricException"));
        };
        let sigma = GenericGFPoly::from_coefficients(self.field, t)?.multiply_with_scalar(inverse);
        let omega = GenericGFPoly::from_coefficients(self.field, r)?.multiply_with_scalar(inverse);
        Ok((sigma, omega))
    }

    /// Chien's search for the roots of the error locator, returned as error locations.
    ///
    /// The caller refuses any location outside the `received_len` codewords, so only the
    /// inverses of `alpha^l` for an in-block logarithm `l` are visited, and the search stops
    /// as soon as the roots still missing outnumber the positions left. Each term
    /// `sigma_j * x^j` is carried from one point to the next in the log domain, which costs one
    /// addition per term instead of a full evaluation of the polynomial.
    ///
    /// The locations found are the same set as a search over the whole field followed by the
    /// caller's range check would accept, so a block that decodes gets the same corrections.
    /// A locator whose roots exist but fall outside the block was refused with "Bad error
    /// location" and is now refused here, with the message for missing roots.
    fn findErrorLocations(
        &self,
        errorLocator: &GenericGFPoly,
        received_len: usize,
    ) -> Result<Vec<usize>> {
        let numErrors = errorLocator.getDegree();
        if numErrors == 0 {
            return Ok(Vec::new());
        }
        if numErrors == 1 {
            // shortcut
            return Ok(vec![errorLocator.getCoefficient(1) as usize]);
        }
        // Every coefficient of the locator is a field product, even when a received word lies
        // outside the field, so each non-zero one has a logarithm.
        let order = self.field.getSize() - 1;
        let positions = received_len.min(order);
        // (log of sigma_j * x^j at the current point, log of x^-j) for each non-zero sigma_j.
        let mut terms: Vec<(usize, usize)> = Vec::with_capacity(numErrors);
        for j in 1..=numErrors {
            let coefficient = errorLocator.getCoefficient(j);
            if coefficient != 0 {
                terms.push((
                    self.field.log(coefficient)? as usize,
                    (order - j % order) % order,
                ));
            }
        }
        let constant = errorLocator.getCoefficient(0);
        let mut result: Vec<usize> = Vec::with_capacity(numErrors);
        for l in 0..positions {
            if positions - l < numErrors - result.len() {
                break;
            }
            // sigma evaluated at alpha^-l
            let mut value = constant;
            for (log, step) in terms.iter_mut() {
                value ^= self.field.exp(*log as i32);
                *log += *step;
                if *log >= order {
                    *log -= order;
                }
            }
            if value == 0 {
                // The location is the inverse of the root alpha^-l.
                result.push(self.field.exp(l as i32) as usize);
                if result.len() == numErrors {
                    break;
                }
            }
        }
        if result.len() != numErrors {
            return Err(Exceptions::reed_solomon_with(
                "Error locator degree does not match number of roots",
            ));
        }
        Ok(result)
    }

    fn findErrorMagnitudes(
        &self,
        errorEvaluator: &GenericGFPoly,
        errorLocations: &[usize],
    ) -> Result<Vec<i32>> {
        // This is directly applying Forney's Formula
        let s = errorLocations.len();
        let mut result = vec![0; s];
        for i in 0..s {
            //for (int i = 0; i < s; i++) {
            let xiInverse = self.field.inverse(errorLocations[i] as i32)?;
            let mut denominator = 1;
            for (j, loc) in errorLocations.iter().enumerate().take(s) {
                // for j in 0..s {
                //for (int j = 0; j < s; j++) {
                if i != j {
                    //denominator = field.multiply(denominator,
                    //    GenericGF.addOrSubtract(1, field.multiply(errorLocations[j], xiInverse)));
                    // Above should work but fails on some Apple and Linux JDKs due to a Hotspot bug.
                    // Below is a funny-looking workaround from Steven Parkes
                    let term = self.field.multiply(*loc as i32, xiInverse);
                    let termPlus1 = if (term & 0x1) == 0 {
                        term | 1
                    } else {
                        term & !1
                    };
                    denominator = self.field.multiply(denominator, termPlus1);
                }
            }
            result[i] = self.field.multiply(
                errorEvaluator.evaluateAt(xiInverse as usize),
                self.field.inverse(denominator)?,
            );
            if self.field.getGeneratorBase() != 0 {
                result[i] = self.field.multiply(result[i], xiInverse);
            }
        }
        Ok(result)
    }
}

/// Degree of a normalized coefficient buffer (most significant first).
fn degree(coefficients: &[i32]) -> usize {
    coefficients.len() - 1
}

/// Whether a normalized coefficient buffer is the zero polynomial `[0]`.
fn is_zero(coefficients: &[i32]) -> bool {
    coefficients[0] == 0
}

/// Strip leading zeros the way [`GenericGFPoly`] does: all zero collapses to `[0]`.
fn normalize(coefficients: &mut Vec<i32>) {
    if coefficients.len() > 1 && coefficients[0] == 0 {
        match coefficients.iter().position(|&c| c != 0) {
            None => coefficients.truncate(1),
            Some(first_non_zero) => {
                coefficients.drain(..first_non_zero);
            }
        }
    }
}
