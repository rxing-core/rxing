use std::fmt;

use crate::Exceptions;
use crate::common::Result;

use super::{GenericGFPoly, GenericGFRef};

/// This class contains utility methods for performing mathematical operations over
/// the Galois Fields. Operations use a given primitive polynomial in calculations.
///
/// Throughout this package, elements of the GF are represented as an `int`
/// for convenience and speed (but at the cost of memory).
///
/// Authors: Sean Owen, David Olivier
/// `u16` is sufficient for all fields up to GF(65536) and halves the footprint of the tables
/// versus `i32`.
type InternalTableType = u16;

struct GfTables<const SIZE: usize> {
    // Doubled exp table (`2 * SIZE` entries) so `exp[log[a] + log[b]]` avoids `% (SIZE - 1)`
    // in `GenericGF::multiply` while keeping `.rodata` sized per field.
    exp: [[InternalTableType; SIZE]; 2],
    log: [InternalTableType; SIZE],
}

impl<const SIZE: usize> GfTables<SIZE> {
    const fn generate(primitive: i32) -> Self {
        const {
            assert!(SIZE >= 2, "GenericGF field size must be at least 2");
            assert!(
                SIZE.is_power_of_two(),
                "GenericGF field size must be a power of two"
            );
            assert!(
                SIZE <= (InternalTableType::MAX as usize) + 1,
                "GenericGF field size exceeds u16 table capacity"
            );
        }
        let mut exp = [[0; SIZE]; 2];
        let mut log = [0; SIZE];
        let mut x: i32 = 1;
        let mask: i32 = SIZE as i32 - 1;

        let mut i = 0;
        while i < SIZE - 1 {
            exp[0][i] = x as InternalTableType;
            log[x as usize] = i as InternalTableType;
            x *= 2; // we're assuming the generator alpha is 2
            if x >= SIZE as i32 {
                x ^= primitive;
                x &= mask;
            }
            i += 1;
        }
        // `exp[SIZE - 1]` wraps to `alpha^0 = 1`, and the second half continues the period
        // `SIZE - 1` so any `log[a] + log[b] <= 2 * (SIZE - 2)` indexes directly without modulo.
        let period = SIZE - 1;
        exp[0][period] = exp[0][0];
        let mut j = 0;
        while j < SIZE {
            exp[1][j] = exp[0][(j + 1) % period];
            j += 1;
        }
        log[0] = 0;

        Self { exp, log }
    }
}

#[derive(Debug)]
pub struct GenericGF {
    // Exact-sized static lookup tables generated via `GfTables<SIZE>` so smaller fields (e.g.
    // `AztecParam`, GF(16)) only store `SIZE` entries in `.rodata` instead of padding to a global
    // maximum size.
    expTable: &'static [InternalTableType],
    logTable: &'static [InternalTableType],
    // zero: Box<GenericGFPoly>,
    // one: Box<GenericGFPoly>,
    size: usize,
    primitive: i32,
    generatorBase: i32,
}

impl PartialEq for GenericGF {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
            || (self.size == other.size
                && self.primitive == other.primitive
                && self.generatorBase == other.generatorBase)
    }
}

impl Eq for GenericGF {}

impl GenericGF {
    /// Create a representation of GF(`SIZE`) using the given primitive polynomial.
    ///
    /// # Type Parameters
    ///
    /// - `PRIMITIVE`: irreducible polynomial whose coefficients are represented by the bits of an
    ///   int, where the least-significant bit represents the constant coefficient
    /// - `SIZE`: the size of the field (must be in `2..=65536`)
    ///
    /// # Arguments
    ///
    /// - `b`: the factor b in the generator polynomial can be 0- or 1-based (g(x) =
    ///   (x+a^b)(x+a^(b+1))...(x+a^(b+2t-1))). In most cases it should be 1, but for QR code it is
    ///   0.
    pub const fn new<const PRIMITIVE: i32, const SIZE: usize>(b: i32) -> Self {
        let tables = const { &GfTables::<SIZE>::generate(PRIMITIVE) };
        Self {
            expTable: tables.exp.as_flattened(),
            logTable: &tables.log,
            size: SIZE,
            primitive: PRIMITIVE,
            generatorBase: b,
        }
    }

    #[inline(always)]
    pub(super) const fn exp_table(&self) -> &'static [InternalTableType] {
        self.expTable
    }

    #[inline(always)]
    pub(super) const fn log_table(&self) -> &'static [InternalTableType] {
        self.logTable
    }

    /// Returns the monomial representing coefficient * x^degree.
    pub fn buildMonomial(source: GenericGFRef, degree: usize, coefficient: i32) -> GenericGFPoly {
        if coefficient == 0 {
            return GenericGFPoly::from_coefficients(source, vec![0]).unwrap();
        }
        let mut coefficients = vec![0; degree + 1];
        coefficients[0] = coefficient;
        GenericGFPoly::from_coefficients(source, coefficients).unwrap()
    }

    /// Implements both addition and subtraction -- they are the same in GF(size).
    ///
    /// Returns sum/difference of a and b.
    #[inline(always)]
    pub const fn addOrSubtract(a: i32, b: i32) -> i32 {
        a ^ b
    }

    /// Returns 2 to the power of a in GF(size).
    #[inline]
    pub const fn exp(&self, a: i32) -> i32 {
        debug_assert!((a as usize) < self.size, "GF element out of range");
        self.expTable[a as usize] as i32
    }

    /// Returns base 2 log of a in GF(size).
    #[inline]
    pub const fn log(&self, a: i32) -> Result<i32> {
        if a == 0 {
            return Err(Exceptions::ILLEGAL_ARGUMENT);
        }
        if (a as usize) >= self.size {
            return Err(Exceptions::ILLEGAL_ARGUMENT);
        }
        Ok(self.logTable[a as usize] as i32)
    }

    /// Returns multiplicative inverse of a.
    #[inline]
    pub const fn inverse(&self, a: i32) -> Result<i32> {
        if a == 0 {
            return Err(Exceptions::ARITHMETIC);
        }
        let log_t_loc: usize = a as usize;
        if log_t_loc >= self.size {
            return Err(Exceptions::ILLEGAL_ARGUMENT);
        }
        let loc: usize = ((self.size as i32) - self.logTable[log_t_loc] as i32 - 1) as usize;
        Ok(self.expTable[loc] as i32)
    }

    /// Returns product of a and b in GF(size).
    #[inline]
    pub const fn multiply(&self, a: i32, b: i32) -> i32 {
        if a == 0 || b == 0 {
            return 0;
        }
        let a_loc: usize = a as usize;
        let b_loc: usize = b as usize;
        debug_assert!(
            a_loc < self.size && b_loc < self.size,
            "GF element out of range"
        );
        let comb_loc: usize = self.logTable[a_loc] as usize + self.logTable[b_loc] as usize;
        self.expTable[comb_loc] as i32
    }

    pub const fn getSize(&self) -> usize {
        self.size
    }

    pub const fn getGeneratorBase(&self) -> i32 {
        self.generatorBase
    }
}

impl fmt::Display for GenericGF {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GF({:#06x},{}", self.primitive, self.size)
    }
}

#[cfg(test)]
mod tests {
    use super::super::PredefinedGenericGF;
    use super::*;

    fn all_fields() -> [GenericGFRef; 6] {
        [
            PredefinedGenericGF::AztecParam.into(),
            PredefinedGenericGF::AztecData6.into(),
            PredefinedGenericGF::QrCodeField256.into(),
            PredefinedGenericGF::DataMatrixField256.into(),
            PredefinedGenericGF::AztecData10.into(),
            PredefinedGenericGF::AztecData12.into(),
        ]
    }

    /// Multiplication in GF(2^m) by shift-and-xor, reduced by the primitive polynomial. It does
    /// not use the lookup tables, so it is an independent oracle for them.
    fn carryless_multiply(field: &GenericGF, mut a: i32, mut b: i32) -> i32 {
        let size = field.size as i32;
        let mut product = 0;
        while b != 0 {
            if b & 1 != 0 {
                product ^= a;
            }
            b >>= 1;
            a <<= 1;
            if a >= size {
                a ^= field.primitive;
            }
        }
        product
    }

    #[test]
    fn tables_are_sized_per_field() {
        for field in all_fields() {
            assert_eq!(field.logTable.len(), field.size);
            assert_eq!(field.expTable.len(), 2 * field.size, "exp table is doubled");
        }
    }

    #[test]
    fn exp_table_continues_the_cycle_across_both_halves() {
        for field in all_fields() {
            let period = field.size - 1;
            let mut alpha_i = 1;
            for i in 0..2 * field.size {
                assert_eq!(
                    field.expTable[i] as i32, alpha_i,
                    "GF({}) exp[{i}]",
                    field.size
                );
                assert_eq!(field.expTable[i], field.expTable[i % period]);
                alpha_i = carryless_multiply(field, alpha_i, 2);
            }
        }
    }

    #[test]
    fn log_inverts_exp() {
        for field in all_fields() {
            for i in 0..field.size as i32 - 1 {
                assert_eq!(field.log(field.exp(i)), Ok(i), "GF({}) i={i}", field.size);
            }
            assert!(field.log(0).is_err());
            assert!(field.log(field.size as i32).is_err());
        }
    }

    #[test]
    fn multiply_matches_carryless_oracle_exhaustively_for_small_fields() {
        for field in all_fields().into_iter().filter(|f| f.size <= 256) {
            for a in 0..field.size as i32 {
                for b in 0..field.size as i32 {
                    assert_eq!(
                        field.multiply(a, b),
                        carryless_multiply(field, a, b),
                        "GF({}) {a} * {b}",
                        field.size
                    );
                }
            }
        }
    }

    #[test]
    fn multiply_matches_carryless_oracle_for_large_fields() {
        for field in all_fields().into_iter().filter(|f| f.size > 256) {
            let max = field.size as i32 - 1;
            // Every element against 0, 1, 2, the two largest elements and the element with the
            // largest log (`exp(max - 1)`, which drives products into the top of the doubled exp
            // table), plus a deterministic pseudo-random sweep of pairs.
            let mut pairs: Vec<(i32, i32)> = Vec::new();
            for a in 0..=max {
                for b in [0, 1, 2, max - 1, max, field.exp(max - 1)] {
                    pairs.push((a, b));
                }
            }
            let mut x = 1u32;
            for _ in 0..200_000 {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                pairs.push(((x as i32) & max, ((x >> 16) as i32) & max));
            }
            for (a, b) in pairs {
                assert_eq!(
                    field.multiply(a, b),
                    carryless_multiply(field, a, b),
                    "GF({}) {a} * {b}",
                    field.size
                );
            }
        }
    }

    #[test]
    fn inverse_is_multiplicative_inverse() {
        for field in all_fields() {
            for a in 1..field.size as i32 {
                let inv = field.inverse(a).unwrap();
                assert_eq!(field.multiply(a, inv), 1, "GF({}) a={a}", field.size);
            }
            assert!(field.inverse(0).is_err());
        }
    }
}
