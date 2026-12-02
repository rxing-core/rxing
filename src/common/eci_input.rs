/*
 * Copyright 2021 ZXing authors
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

//package com.google.zxing.common;

use std::fmt::Display;

use crate::common::Result;

use super::Eci;

/// Interface to navigate a sequence of ECIs and bytes.
///
/// Author: Alex Geller
pub trait ECIInput: Display {
    /// Returns the length of this input.  The length is the number
    /// of `byte`s in or ECIs in the sequence.
    ///
    /// Returns the number of `char`s in this sequence.
    fn length(&self) -> usize;

    /// Returns the `byte` value at the specified index.  An index ranges from zero
    /// to `length() - 1`.  The first `byte` value of the sequence is at
    /// index zero, the next at index one, and so on, as for array
    /// indexing.
    ///
    /// # Arguments
    ///
    /// - `index`: the index of the `byte` value to be returned
    ///
    /// Returns the specified `byte` value as character or the FNC1 character.
    ///
    /// # Errors
    ///
    /// - `Exceptions::INDEX_OUT_OF_BOUNDS` if the `index` argument is negative or not less than
    ///   `length()`
    /// - `Exceptions::ILLEGAL_ARGUMENT` if the value at the `index` argument is an ECI (see
    ///   `isECI`)
    fn charAt(&self, index: usize) -> Result<char>;

    /// Returns a `CharSequence` that is a subsequence of this sequence.
    /// The subsequence starts with the `char` value at the specified index and
    /// ends with the `char` value at index `end - 1`.  The length
    /// (in `char`s) of the
    /// returned sequence is `end - start`, so if `start == end`
    /// then an empty sequence is returned.
    ///
    /// # Arguments
    ///
    /// - `start`: the start index, inclusive
    /// - `end`: the end index, exclusive
    ///
    /// Returns the specified subsequence.
    ///
    /// # Errors
    ///
    /// - `Exceptions::INDEX_OUT_OF_BOUNDS` if `start` or `end` are negative, if `end` is greater
    ///   than `length()`, or if `start` is greater than `end`
    /// - `Exceptions::ILLEGAL_ARGUMENT` if a value in the range `start`-`end` is an ECI (see
    ///   `isECI`)
    fn subSequence(&self, start: usize, end: usize) -> Result<Vec<char>>;

    /// Determines if a value is an ECI
    ///
    /// # Arguments
    ///
    /// - `index`: the index of the value
    ///
    /// Returns true if the value at position `index` is an ECI.
    ///
    /// # Errors
    ///
    /// - `Exceptions::INDEX_OUT_OF_BOUNDS` if the `index` argument is negative or not less than
    ///   `length()`
    fn isECI(&self, index: u32) -> Result<bool>;

    /// Returns the `int` ECI value at the specified index.  An index ranges from zero
    /// to `length() - 1`.  The first `byte` value of the sequence is at
    /// index zero, the next at index one, and so on, as for array
    /// indexing.
    ///
    /// # Arguments
    ///
    /// - `index`: the index of the `int` value to be returned
    ///
    /// Returns the specified `int` ECI value. The ECI specified the encoding of all bytes with a
    /// higher index until the next ECI or until the end of the input if no other ECI follows.
    ///
    /// # Errors
    ///
    /// - `Exceptions::INDEX_OUT_OF_BOUNDS` if the `index` argument is negative or not less than
    ///   `length()`
    /// - `Exceptions::ILLEGAL_ARGUMENT` if the value at the `index` argument is not an ECI (see
    ///   `isECI`)
    fn getECIValue(&self, index: usize) -> Result<Eci>;
    fn haveNCharacters(&self, index: usize, n: usize) -> Result<bool>;
}
