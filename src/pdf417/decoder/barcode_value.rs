/*
 * Copyright 2013 ZXing authors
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

use std::collections::BTreeMap;

/**
 * @author Guenther Grau
 */
// An ordered map, as in zxing-cpp, so that getValue returns tied values in ascending order
// rather than in an order that changes with the hasher's random seed.
#[derive(Clone, Default)]
pub struct BarcodeValue(BTreeMap<u32, u32>);

impl BarcodeValue {
    pub fn new() -> Self {
        Self::default()
    }

    /**
     * Add an occurrence of a value
     */
    pub fn setValue(&mut self, value: u32) {
        self.0
            .entry(value)
            .and_modify(|confidence| *confidence += 1)
            .or_insert(1);
    }

    /**
     * Determines the maximum occurrence of a set value and returns all values which were set with this occurrence.
     * @return an array of int, containing the values with the highest occurrence in ascending order, or an empty
     * array if no value was set
     */
    pub fn getValue(&self) -> Vec<u32> {
        let mut maxConfidence = -1_i32;
        let mut result = Vec::new();
        for (key, value) in &self.0 {
            match (*value as i32).cmp(&maxConfidence) {
                std::cmp::Ordering::Greater => {
                    maxConfidence = *value as i32;
                    result.clear();
                    result.push(*key);
                }
                std::cmp::Ordering::Equal => result.push(*key),
                std::cmp::Ordering::Less => {}
            }
        }

        result
    }

    pub fn getConfidence(&self, value: u32) -> u32 {
        *self.0.get(&value).unwrap_or(&0)
    }
}

#[cfg(test)]
mod tests {
    use super::BarcodeValue;

    /// Callers use the order of the tied values: the row indicator columns keep `getValue()[0]`,
    /// and the scanning decoder tries ambiguous codewords in this order, within a fixed number
    /// of attempts. The order must therefore depend only on the values. It is ascending, as in
    /// zxing-cpp, whose `BarcodeValue` holds a `std::map`.
    ///
    /// This test is meaningful because a `HashMap` with the standard library's randomly seeded
    /// hasher gives each new `BarcodeValue` its own iteration order: five tied values come out
    /// ascending in about one instance in 120, so 64 instances cannot all pass by chance.
    #[test]
    fn tied_values_come_out_in_ascending_order() {
        for _ in 0..64 {
            let mut value = BarcodeValue::new();
            for v in [900, 17, 5, 512, 42] {
                value.setValue(v);
                value.setValue(v);
            }
            value.setValue(3);

            assert_eq!(value.getValue(), vec![5, 17, 42, 512, 900]);
            assert_eq!(value.getConfidence(42), 2);
            assert_eq!(value.getConfidence(3), 1);
            assert_eq!(value.getConfidence(4), 0);
        }
    }

    #[test]
    fn a_single_highest_confidence_wins() {
        let mut value = BarcodeValue::new();
        for v in [7, 300, 7, 12, 7, 300] {
            value.setValue(v);
        }

        assert_eq!(value.getValue(), vec![7]);
    }

    #[test]
    fn no_value_set_gives_no_value() {
        assert_eq!(BarcodeValue::new().getValue(), Vec::<u32>::new());
    }
}
