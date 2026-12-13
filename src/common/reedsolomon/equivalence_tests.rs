//! The decoder must decide exactly as the textbook version it replaced: same blocks decoded,
//! same corrected codewords, same correction count, same failures. The reference below is the
//! previous decoder kept verbatim (a new polynomial object for every step and a Chien search
//! over every non-zero field element), run side by side with the current one on encoded blocks
//! with up to twice the correctable errors and on blocks of random words, which is what a
//! decoder meets on a misread symbol. The field product they share is checked separately
//! against the remainder form it replaced, on every pair of elements.
//!
//! One decision differs on purpose: the textbook version accepted a block beyond the correction
//! capacity whose corrections do not reach a codeword (a locator of degree 0 accepts it with no
//! correction at all); the current one refuses it, and only it.

use crate::Exceptions;
use crate::common::Result;

use super::{
    GenericGF, GenericGFPoly, GenericGFRef, PredefinedGenericGF, ReedSolomonDecoder,
    ReedSolomonEncoder,
};

/// A small deterministic generator (xorshift64*), so every run checks the same cases.
struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

/// The field product as it was computed before: the sum of the logarithms reduced with `%`.
fn reference_multiply(field: GenericGFRef, a: i32, b: i32) -> i32 {
    if a == 0 || b == 0 {
        return 0;
    }
    let order = field.getSize() as i32 - 1;
    let log_a = field.log(a).expect("in-field element");
    let log_b = field.log(b).expect("in-field element");
    field.exp((log_a + log_b) % order)
}

/// The previous decoder, verbatim but for the names.
struct ReferenceDecoder {
    field: GenericGFRef,
}

impl ReferenceDecoder {
    fn decode(&self, received: &mut [i32], two_s: i32) -> Result<usize> {
        let poly = GenericGFPoly::new(self.field, received)?;
        let corrections = self.compute_corrections(&poly, received.len(), two_s)?;
        for &(position, error_magnitude) in &corrections {
            received[position] = GenericGF::addOrSubtract(received[position], error_magnitude);
        }
        Ok(corrections.len())
    }

    fn compute_corrections(
        &self,
        poly: &GenericGFPoly,
        received_len: usize,
        two_s: i32,
    ) -> Result<Vec<(usize, i32)>> {
        let mut syndrome_coefficients = vec![0; two_s as usize];
        let mut no_error = true;
        for i in 0..two_s {
            let eval = poly.evaluateAt(self.field.exp(i + self.field.getGeneratorBase()) as usize);
            let len = syndrome_coefficients.len();
            syndrome_coefficients[len - 1 - i as usize] = eval;
            if eval != 0 {
                no_error = false;
            }
        }
        if no_error {
            return Ok(Vec::new());
        }
        let Ok(syndrome) = GenericGFPoly::new::<i32>(self.field, &syndrome_coefficients) else {
            return Err(Exceptions::REED_SOLOMON);
        };
        let sigma_omega = self.run_euclidean_algorithm(
            &GenericGF::buildMonomial(self.field, two_s as usize, 1),
            &syndrome,
            two_s as usize,
        )?;
        let sigma = &sigma_omega[0];
        let omega = &sigma_omega[1];
        let error_locations = self.find_error_locations(sigma)?;
        let error_magnitudes = self.find_error_magnitudes(omega, &error_locations)?;
        let mut corrections = Vec::with_capacity(error_locations.len());
        for (error_location, error_magnitude) in error_locations.iter().zip(error_magnitudes) {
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
        Ok(corrections)
    }

    fn run_euclidean_algorithm(
        &self,
        a: &GenericGFPoly,
        b: &GenericGFPoly,
        big_r: usize,
    ) -> Result<Vec<GenericGFPoly>> {
        let mut a = a.clone();
        let mut b = b.clone();
        if a.getDegree() < b.getDegree() {
            std::mem::swap(&mut a, &mut b);
        }
        let mut r_last = a;
        let mut r = b;
        let mut t_last = r_last.getZero();
        let mut t = r_last.getOne();
        while 2 * r.getDegree() >= big_r {
            let r_last_last = r_last;
            let t_last_last = t_last;
            r_last = r;
            t_last = t;
            if r_last.isZero() {
                return Err(Exceptions::reed_solomon_with("r_{i-1} was zero"));
            }
            r = r_last_last;
            let mut q = r.getZero();
            let denominator_leading_term = r_last.getCoefficient(r_last.getDegree());
            let dlt_inverse = self.field.inverse(denominator_leading_term)?;
            while r.getDegree() >= r_last.getDegree() && !r.isZero() {
                let degree_diff = r.getDegree() - r_last.getDegree();
                let scale = self
                    .field
                    .multiply(r.getCoefficient(r.getDegree()), dlt_inverse);
                q = q.addOrSubtract(&GenericGF::buildMonomial(self.field, degree_diff, scale))?;
                r = r.addOrSubtract(&r_last.multiply_by_monomial(degree_diff, scale)?)?;
            }
            t = (q.multiply(&t_last)?).addOrSubtract(&t_last_last)?;
            if r.getDegree() >= r_last.getDegree() {
                return Err(Exceptions::reed_solomon_with(format!(
                    "Division algorithm failed to reduce polynomial? r: {r}, rLast: {r_last}"
                )));
            }
        }
        let sigma_tilde_at_zero = t.getCoefficient(0);
        if sigma_tilde_at_zero == 0 {
            return Err(Exceptions::reed_solomon_with("sigmaTilde(0) was zero"));
        }
        let Ok(inverse) = self.field.inverse(sigma_tilde_at_zero) else {
            return Err(Exceptions::reed_solomon_with("ArithmetricException"));
        };
        let sigma = t.multiply_with_scalar(inverse);
        let omega = r.multiply_with_scalar(inverse);
        Ok(vec![sigma, omega])
    }

    fn find_error_locations(&self, error_locator: &GenericGFPoly) -> Result<Vec<usize>> {
        let num_errors = error_locator.getDegree();
        if num_errors == 1 {
            return Ok(vec![error_locator.getCoefficient(1) as usize]);
        }
        let mut result: Vec<usize> = vec![0; num_errors];
        let mut e = 0;
        for i in 1..self.field.getSize() {
            if e >= num_errors {
                break;
            }
            if error_locator.evaluateAt(i) == 0 {
                result[e] = self.field.inverse(i as i32)? as usize;
                e += 1;
            }
        }
        if e != num_errors {
            return Err(Exceptions::reed_solomon_with(
                "Error locator degree does not match number of roots",
            ));
        }
        Ok(result)
    }

    fn find_error_magnitudes(
        &self,
        error_evaluator: &GenericGFPoly,
        error_locations: &[usize],
    ) -> Result<Vec<i32>> {
        let s = error_locations.len();
        let mut result = vec![0; s];
        for i in 0..s {
            let xi_inverse = self.field.inverse(error_locations[i] as i32)?;
            let mut denominator = 1;
            for (j, loc) in error_locations.iter().enumerate().take(s) {
                if i != j {
                    let term = self.field.multiply(*loc as i32, xi_inverse);
                    let term_plus_1 = if (term & 0x1) == 0 {
                        term | 1
                    } else {
                        term & !1
                    };
                    denominator = self.field.multiply(denominator, term_plus_1);
                }
            }
            result[i] = self.field.multiply(
                error_evaluator.evaluateAt(xi_inverse as usize),
                self.field.inverse(denominator)?,
            );
            if self.field.getGeneratorBase() != 0 {
                result[i] = self.field.multiply(result[i], xi_inverse);
            }
        }
        Ok(result)
    }
}

const BAD_LOCATION: &str = "Bad error location";
const MISSING_ROOTS: &str = "Error locator degree does not match number of roots";
const NOT_A_CODEWORD: &str = "Corrected block is not a codeword";

/// What one block taught: decoded, refused the same way, refused with the message that
/// changed on purpose (roots that exist but lie outside the block), or refused because the
/// reference's corrections left it outside the code.
#[derive(Default, Debug)]
struct Tally {
    decoded: usize,
    refused: usize,
    out_of_block: usize,
    not_a_codeword: usize,
}

/// Whether every word is an element of the field. A word outside it stays outside after any
/// correction, and the field product reads an unused table entry for it, so the syndromes of
/// such a block are not a linear function of its words and say nothing about the code.
fn in_field(field: GenericGFRef, words: &[i32]) -> bool {
    let size = field.getSize() as i32;
    words.iter().all(|&word| (0..size).contains(&word))
}

/// Whether every syndrome of `words` is zero, that is, whether they form a codeword.
fn is_codeword(field: GenericGFRef, words: &[i32], two_s: usize) -> bool {
    let Ok(poly) = GenericGFPoly::new(field, words) else {
        return false;
    };
    (0..two_s as i32)
        .all(|i| poly.evaluateAt(field.exp(i + field.getGeneratorBase()) as usize) == 0)
}

/// Decode one block with both decoders and require the same decision, except that a block the
/// reference accepted outside the code must now be refused, unchanged.
fn compare(field: GenericGFRef, received: &[i32], two_s: usize, tally: &mut Tally) {
    let mut expected_words = received.to_vec();
    let expected = ReferenceDecoder { field }.decode(&mut expected_words, two_s as i32);
    let mut actual_words = received.to_vec();
    let actual = ReedSolomonDecoder::new(field).decode(&mut actual_words, two_s as i32);
    match (&expected, &actual) {
        (Ok(expected_count), Ok(actual_count)) => {
            assert_eq!(
                expected_count, actual_count,
                "{field}: correction count, {received:?}"
            );
            assert_eq!(
                expected_words, actual_words,
                "{field}: corrected words, {received:?}"
            );
            assert!(
                !in_field(field, received) || is_codeword(field, &actual_words, two_s),
                "{field}: an accepted block is a codeword, {received:?}"
            );
            tally.decoded += 1;
        }
        (Ok(_), Err(actual_error))
            if *actual_error == Exceptions::reed_solomon_with(NOT_A_CODEWORD) =>
        {
            assert!(
                !in_field(field, received) || !is_codeword(field, &expected_words, two_s),
                "{field}: refused a block the reference corrected into the code, {received:?}"
            );
            assert_eq!(actual_words, received, "{field}: refused block was changed");
            tally.not_a_codeword += 1;
        }
        (Err(expected_error), Err(actual_error)) => {
            assert_eq!(
                expected_words, actual_words,
                "{field}: refused block was changed"
            );
            if expected_error == actual_error {
                tally.refused += 1;
            } else {
                assert_eq!(
                    (expected_error, actual_error),
                    (
                        &Exceptions::reed_solomon_with(BAD_LOCATION),
                        &Exceptions::reed_solomon_with(MISSING_ROOTS)
                    ),
                    "{field}: only an out-of-block root may change the message, {received:?}"
                );
                tally.out_of_block += 1;
            }
        }
        _ => panic!("{field}: reference {expected:?} but decoder {actual:?} for {received:?}"),
    }
}

/// Encoded blocks with 0 to 2 * capacity errors, then blocks of random words.
fn check_shape(
    field: GenericGFRef,
    data: usize,
    ec: usize,
    cases: usize,
    random: &mut Xorshift,
) -> Tally {
    let size = field.getSize();
    let mut tally = Tally::default();
    let mut encoder = ReedSolomonEncoder::new(field).expect("encoder");
    for case in 0..cases {
        let mut block = vec![0; data + ec];
        for word in block.iter_mut().take(data) {
            *word = random.below(size) as i32;
        }
        encoder.encode(&mut block, ec).expect("encode");
        let errors = case % (ec + 1);
        for _ in 0..errors {
            let position = random.below(block.len());
            block[position] ^= 1 + random.below(size - 1) as i32;
        }
        compare(field, &block, ec, &mut tally);

        let garbage: Vec<i32> = (0..data + ec).map(|_| random.below(size) as i32).collect();
        compare(field, &garbage, ec, &mut tally);
    }
    tally
}

#[test]
fn field_product_matches_the_remainder_form() {
    for field in [
        PredefinedGenericGF::AztecParam,
        PredefinedGenericGF::AztecData6,
        PredefinedGenericGF::QrCodeField256,
        PredefinedGenericGF::DataMatrixField256,
        PredefinedGenericGF::AztecData10,
        PredefinedGenericGF::AztecData12,
    ] {
        let field: GenericGFRef = field.into();
        let size = field.getSize() as i32;
        // Every pair up to GF(1024); every 7th right operand in GF(4096) (2.4 million pairs).
        let stride = if size > 1024 { 7 } else { 1 };
        for a in 0..size {
            for b in (0..size).step_by(stride) {
                assert_eq!(
                    field.multiply(a, b),
                    reference_multiply(field, a, b),
                    "{field}: {a} * {b}"
                );
            }
        }
    }
}

#[test]
fn qr_blocks_decide_as_before() {
    let field = PredefinedGenericGF::QrCodeField256.into();
    let mut random = Xorshift(0x51A5_0001);
    let mut total = Tally::default();
    // (data, error correction) codewords of QR blocks from version 1 to 40, all levels.
    for (data, ec) in [
        (19, 7),
        (16, 10),
        (13, 13),
        (9, 17),
        (34, 10),
        (22, 22),
        (15, 26),
        (11, 28),
        (55, 15),
        (43, 24),
        (97, 24),
        (116, 30),
        (118, 30),
        (122, 30),
        (45, 30),
        (15, 30),
    ] {
        let tally = check_shape(field, data, ec, 400, &mut random);
        total.decoded += tally.decoded;
        total.refused += tally.refused;
        total.out_of_block += tally.out_of_block;
    }
    // Both outcomes are exercised, most random blocks are refused, as a misread symbol is, and
    // some refusals come from roots outside the block (3724, 8975 and 101 on 13 December 2026).
    assert!(total.decoded > 2_000, "{total:?}");
    assert!(total.refused > 6_000, "{total:?}");
    assert!(total.out_of_block > 0, "{total:?}");
}

#[test]
fn data_matrix_blocks_decide_as_before() {
    let field = PredefinedGenericGF::DataMatrixField256.into();
    let mut random = Xorshift(0xDA7A_0002);
    for (data, ec) in [
        (3, 5),
        (5, 7),
        (8, 10),
        (12, 12),
        (18, 14),
        (22, 18),
        (30, 20),
        (44, 28),
        (62, 36),
        (114, 48),
        (174, 68),
    ] {
        check_shape(field, data, ec, 300, &mut random);
    }
}

#[test]
fn aztec_and_maxicode_blocks_decide_as_before() {
    let mut random = Xorshift(0xA27E_0003);
    let param = PredefinedGenericGF::AztecParam.into();
    check_shape(param, 2, 5, 2_000, &mut random);
    check_shape(param, 4, 6, 2_000, &mut random);
    let data6 = PredefinedGenericGF::AztecData6.into();
    check_shape(data6, 10, 7, 1_000, &mut random);
    check_shape(data6, 20, 12, 1_000, &mut random);
    // MaxiCode: primary message, then one interleaved half of the secondary message.
    check_shape(
        PredefinedGenericGF::MaxicodeField64.into(),
        10,
        10,
        1_000,
        &mut random,
    );
    check_shape(
        PredefinedGenericGF::MaxicodeField64.into(),
        34,
        28,
        1_000,
        &mut random,
    );
    check_shape(
        PredefinedGenericGF::AztecData10.into(),
        60,
        40,
        100,
        &mut random,
    );
    check_shape(
        PredefinedGenericGF::AztecData12.into(),
        80,
        40,
        40,
        &mut random,
    );
}

/// A received word outside the field follows the arithmetic the tables give it, not field
/// arithmetic; it never reaches the error locator, and the decoder decides as before. The field
/// asserts its operands in a debug build, so this runs where the release tests do.
#[cfg(not(debug_assertions))]
#[test]
fn words_outside_the_field_decide_as_before() {
    let mut random = Xorshift(0x0F1E_0004);
    let shapes: [(GenericGFRef, usize, usize); 3] = [
        (PredefinedGenericGF::AztecParam.into(), 4, 6),
        (PredefinedGenericGF::AztecData6.into(), 20, 12),
        (PredefinedGenericGF::QrCodeField256.into(), 19, 7),
    ];
    for (field, data, ec) in shapes {
        let size = field.getSize();
        let mut tally = Tally::default();
        for _ in 0..2_000 {
            let block: Vec<i32> = (0..data + ec)
                .map(|_| random.below(2 * size) as i32)
                .collect();
            compare(field, &block, ec, &mut tally);
        }
        assert!(tally.refused > 0, "{field}: {tally:?}");
    }
}

/// A block whose upper syndromes all vanish while a lower one does not: the error polynomial
/// `e(x)`, the product of `x - alpha^(i + b)` over the upper syndrome indices `i`, added to a
/// codeword. The syndrome polynomial then has a degree below half the error-correction count,
/// the Euclidean algorithm stops before its first step, and the locator has degree 0. The
/// textbook decoder accepted such a block with no correction; it is not a codeword.
#[test]
fn a_block_the_locator_leaves_outside_the_code_is_refused() {
    let shapes: [(GenericGFRef, usize, usize); 8] = [
        (PredefinedGenericGF::QrCodeField256.into(), 19, 7),
        (PredefinedGenericGF::QrCodeField256.into(), 16, 10),
        (PredefinedGenericGF::QrCodeField256.into(), 122, 30),
        (PredefinedGenericGF::DataMatrixField256.into(), 3, 5),
        (PredefinedGenericGF::DataMatrixField256.into(), 44, 28),
        (PredefinedGenericGF::AztecParam.into(), 4, 6),
        (PredefinedGenericGF::AztecData6.into(), 20, 12),
        (PredefinedGenericGF::MaxicodeField64.into(), 10, 10),
    ];
    let mut random = Xorshift(0xC0DE_0005);
    for (field, data, ec) in shapes {
        let base = field.getGeneratorBase();
        let first_zero = (ec as i32 - 1) / 2 + 1;
        let mut error = GenericGFPoly::new(field, &[1]).expect("one");
        for i in first_zero..ec as i32 {
            let factor = GenericGFPoly::new(field, &[1, field.exp(i + base)]).expect("factor");
            error = error.multiply(&factor).expect("product");
        }
        let error = error.getCoefficients();
        assert_eq!(
            error.len() - 1,
            ec - first_zero as usize,
            "{field}: e(x) degree"
        );

        let size = field.getSize();
        let mut encoder = ReedSolomonEncoder::new(field).expect("encoder");
        for _ in 0..20 {
            let mut block = vec![0; data + ec];
            for word in block.iter_mut().take(data) {
                *word = random.below(size) as i32;
            }
            encoder.encode(&mut block, ec).expect("encode");
            let offset = block.len() - error.len();
            for (word, &term) in block[offset..].iter_mut().zip(error) {
                *word ^= term;
            }
            assert!(
                !is_codeword(field, &block, ec),
                "{field}: e(x) leaves the code"
            );

            let mut reference_words = block.clone();
            let reference = ReferenceDecoder { field }.decode(&mut reference_words, ec as i32);
            assert_eq!(
                reference.as_ref().ok(),
                Some(&0),
                "{field}: the textbook decoder accepted it with no correction"
            );
            assert_eq!(reference_words, block, "{field}: and left it unchanged");

            let mut words = block.clone();
            let decoded = ReedSolomonDecoder::new(field).decode(&mut words, ec as i32);
            assert_eq!(
                decoded,
                Err(Exceptions::reed_solomon_with(NOT_A_CODEWORD)),
                "{field}: {block:?}"
            );
            assert_eq!(words, block, "{field}: a refused block is unchanged");
        }
    }
}
