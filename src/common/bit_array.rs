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

// package com.google.zxing.common;

// import java.util.Arrays;

use std::{cmp, fmt};

use crate::Exceptions;
use crate::common::Result;

type BaseType = super::BitFieldBaseType;
const BASE_BITS: usize = super::BIT_FIELD_BASE_BITS;
const SHIFT_BITS: usize = super::BIT_FIELD_SHIFT_BITS;

// replace your f32 LOAD_FACTOR with two integers:
const LF_NUM: usize = 3; // numerator of load‐factor
const LF_DEN: usize = 4; // denominator

/// A simple, fast array of bits, represented compactly by an array of ints internally.
///
/// Author: Sean Owen
#[derive(Debug, Clone)]
pub struct BitArray {
    bits: Vec<BaseType>,
    size: usize,
    read_offset: usize,
    reversed: Option<Vec<BaseType>>,
}

impl PartialEq for BitArray {
    fn eq(&self, other: &Self) -> bool {
        if self.size != other.size {
            return false;
        }
        let full_words = self.size / BASE_BITS;
        if self.bits[..full_words] != other.bits[..full_words] {
            return false;
        }
        let rem = self.size % BASE_BITS;
        if rem != 0 {
            let mask = ((1 as BaseType) << rem) - 1;
            if (self.bits[full_words] & mask) != (other.bits[full_words] & mask) {
                return false;
            }
        }
        true
    }
}

impl Eq for BitArray {}

impl BitArray {
    pub const fn new() -> Self {
        Self {
            bits: Vec::new(),
            size: 0,
            read_offset: 0,
            reversed: None,
        }
    }

    pub fn with_size(size: usize) -> Self {
        Self {
            bits: makeArray(size),
            size,
            read_offset: 0,
            reversed: None,
        }
    }

    pub fn with_capacity(size: usize) -> Self {
        Self {
            bits: makeArray(size),
            size: 0,
            read_offset: 0,
            reversed: None,
        }
    }

    /// For testing only
    #[cfg(test)]
    pub const fn with_initial_values(bits: Vec<BaseType>, size: usize) -> Self {
        Self {
            bits,
            size,
            read_offset: 0,
            reversed: None,
        }
    }

    pub const fn get_size(&self) -> usize {
        self.size
    }

    pub const fn getSizeInBytes(&self) -> usize {
        self.size.div_ceil(8)
    }

    #[inline]
    fn ensure_capacity(&mut self, new_size: usize) {
        // 1) compute target_size = ceil(new_size / (LF_NUM/LF_DEN))
        //    = ceil(new_size * LF_DEN / LF_NUM)
        let target_size = (new_size * LF_DEN).div_ceil(LF_NUM);

        // 2) compute how many BASE_BITS blocks we need, rounding up
        let array_desired_length = target_size.div_ceil(BASE_BITS);

        // 3) grow if necessary
        if self.bits.len() < array_desired_length {
            // either of these work; `resize` is a bit more direct:
            // let additional = array_desired_length - self.bits.len();
            // self.bits.extend(std::iter::repeat(0).take(additional));
            self.bits.resize(array_desired_length, 0);
        }
    }

    /// # Arguments
    ///
    /// - `i`: bit to get
    ///
    /// Returns true iff bit i is set.
    pub fn get(&self, i: usize) -> bool {
        (self.bits[i / BASE_BITS] & (1 << (i & SHIFT_BITS))) != 0
    }

    pub fn try_get(&self, i: usize) -> Option<bool> {
        if i >= self.size {
            None
        } else {
            Some(self.get(i))
        }
    }

    /// Sets bit i.
    ///
    /// # Arguments
    ///
    /// - `i`: bit to set
    pub fn set(&mut self, i: usize) {
        self.reversed = None;
        self.bits[i / BASE_BITS] |= 1 << (i & SHIFT_BITS);
    }

    /// Sets bit i.
    ///
    /// # Arguments
    ///
    /// - `i`: bit to set
    pub fn unset(&mut self, i: usize) {
        self.reversed = None;
        // self.bits[i / BASE_BITS] |= 0 << (i & SHIFT_BITS);
        self.bits[i / BASE_BITS] &= !(1 << (i & SHIFT_BITS));
    }

    /// Flips bit i.
    ///
    /// # Arguments
    ///
    /// - `i`: bit to set
    pub fn flip(&mut self, i: usize) {
        self.reversed = None;
        self.bits[i / BASE_BITS] ^= 1 << (i & SHIFT_BITS);
    }

    /// # Arguments
    ///
    /// - `from`: first bit to check
    ///
    /// Returns index of first bit that is set, starting from the given index, or size if none are
    /// set at or beyond this given index.
    ///
    /// See also: `#getNextUnset(int)`
    pub fn getNextSet(&self, from: usize) -> usize {
        if from >= self.size {
            return self.size;
        }
        let mut bitsOffset = from / BASE_BITS;
        let mut currentBits = self.bits[bitsOffset];
        // mask off lesser bits first
        currentBits &= !((1 << (from % BASE_BITS)) - 1);
        while currentBits == 0 {
            bitsOffset += 1;
            if bitsOffset == self.bits.len() {
                return self.size;
            }
            currentBits = self.bits[bitsOffset];
        }
        let result = (bitsOffset * BASE_BITS) + currentBits.trailing_zeros() as usize;
        cmp::min(result, self.size)
    }

    /// # Arguments
    ///
    /// - `from`: index to start looking for unset bit
    ///
    /// Returns index of next unset bit, or `size` if none are unset until the end.
    ///
    /// See also: `#getNextSet(int)`
    pub fn getNextUnset(&self, from: usize) -> usize {
        if from >= self.size {
            return self.size;
        }
        let mut bitsOffset = from / BASE_BITS;
        let mut currentBits = !self.bits[bitsOffset];
        // mask off lesser bits first
        currentBits &= !((1 << (from % BASE_BITS)) - 1);
        while currentBits == 0 {
            bitsOffset += 1;
            if bitsOffset == self.bits.len() {
                return self.size;
            }
            currentBits = !self.bits[bitsOffset];
        }
        let result = (bitsOffset * BASE_BITS) + currentBits.trailing_zeros() as usize;
        cmp::min(result, self.size)
    }

    /// Sets a block of 32 bits, starting at bit i.
    ///
    /// # Arguments
    ///
    /// - `i`: first bit to set
    /// - `newBits`: the new value of the next 32 bits. Note again that the least-significant bit
    ///   corresponds to bit i, the next-least-significant to i+1, and so on.
    pub fn setBulk(&mut self, i: usize, newBits: BaseType) {
        self.reversed = None;
        let shift = i & SHIFT_BITS;
        let bits = if shift != 0 {
            newBits << shift
        } else {
            newBits
        };
        self.bits[i / BASE_BITS] = bits;
    }

    /// Sets a range of bits.
    ///
    /// # Arguments
    ///
    /// - `start`: start of range, inclusive.
    /// - `end`: end of range, exclusive
    pub fn setRange(&mut self, start: usize, end: usize) -> Result<()> {
        self.reversed = None;
        let mut end = end;
        if end < start || end > self.size {
            return Err(Exceptions::ILLEGAL_ARGUMENT);
        }
        if end == start {
            return Ok(());
        }
        end -= 1; // will be easier to treat this as the last actually set bit -- inclusive
        let firstInt = start / BASE_BITS;
        let lastInt = end / BASE_BITS;
        for i in firstInt..=lastInt {
            let firstBit = if i > firstInt { 0 } else { start & SHIFT_BITS };
            let lastBit = if i < lastInt {
                SHIFT_BITS
            } else {
                end & SHIFT_BITS
            };
            // Ones from firstBit to lastBit, inclusive
            let mask: BaseType =
                ((2 as BaseType) << lastBit).wrapping_sub((1 as BaseType) << firstBit);
            self.bits[i] |= mask;
        }
        Ok(())
    }

    /// Clears all bits (sets to false).
    #[inline]
    pub fn clear(&mut self) {
        self.reversed = None;
        self.bits.fill(0);
    }

    /// Efficient method to check if a range of bits is set, or not set.
    ///
    /// # Arguments
    ///
    /// - `start`: start of range, inclusive.
    /// - `end`: end of range, exclusive
    /// - `value`: if true, checks that bits in range are set, otherwise checks that they are not
    ///   set
    ///
    /// Returns true iff all bits are set or not set in range, according to value argument.
    ///
    /// # Errors
    ///
    /// - `Exceptions::ILLEGAL_ARGUMENT` if end is less than start or the range is not contained in
    ///   the array
    pub fn isRange(&self, start: usize, end: usize, value: bool) -> Result<bool> {
        let mut end = end;
        if end < start || end > self.size {
            return Err(Exceptions::ILLEGAL_ARGUMENT);
        }
        if end == start {
            return Ok(true); // empty range matches
        }
        end -= 1; // will be easier to treat this as the last actually set bit -- inclusive
        let firstInt = start / BASE_BITS;
        let lastInt = end / BASE_BITS;
        for i in firstInt..=lastInt {
            //for (int i = firstInt; i <= lastInt; i++) {
            let firstBit = if i > firstInt { 0 } else { start & SHIFT_BITS };
            let lastBit = if i < lastInt {
                SHIFT_BITS
            } else {
                end & SHIFT_BITS
            };
            // Ones from firstBit to lastBit, inclusive
            let mask: BaseType =
                ((2 as BaseType) << lastBit).wrapping_sub((1 as BaseType) << firstBit);

            // Return false if we're looking for 1s and the masked bits[i] isn't all 1s (that is,
            // equals the mask, or we're looking for 0s and the masked portion is not all 0s
            if (self.bits[i] & mask) != (if value { mask } else { 0 }) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn appendBit(&mut self, bit: bool) {
        self.reversed = None;
        self.ensure_capacity(self.size + 1);
        if bit {
            self.bits[self.size / BASE_BITS] |= 1 << (self.size & SHIFT_BITS);
        }
        self.size += 1;
    }

    /// Appends the least-significant bits, from value, in order from most-significant to
    /// least-significant. For example, appending 6 bits from 0x000001E will append the bits
    /// 0, 1, 1, 1, 1, 0 in that order.
    ///
    /// # Arguments
    ///
    /// - `value`: `int` containing bits to append
    /// - `numBits`: bits from value to append
    pub fn appendBits(&mut self, value: BaseType, num_bits: usize) -> Result<()> {
        self.reversed = None;
        if num_bits > BASE_BITS {
            return Err(Exceptions::illegal_argument_with(format!(
                "num bits must be between 0 and {}",
                BaseType::BITS
            )));
        }

        if num_bits == 0 {
            return Ok(());
        }

        let mut next_size = self.size;
        self.ensure_capacity(next_size + num_bits);
        for numBitsLeft in (0..num_bits).rev() {
            if (value & (1 << numBitsLeft)) != 0 {
                self.bits[next_size / BASE_BITS] |= 1 << (next_size & SHIFT_BITS);
            }
            next_size += 1;
        }
        self.size = next_size;
        Ok(())
    }

    pub fn appendBitArray(&mut self, other: BitArray) {
        self.appendBitArrayRef(&other)
    }

    pub fn appendBitArrayRef(&mut self, other: &BitArray) {
        let otherSize = other.size;
        self.ensure_capacity(self.size + otherSize);

        for i in 0..otherSize {
            self.appendBit(other.get(i));
        }
    }

    pub fn xor(&mut self, other: &BitArray) -> Result<()> {
        self.reversed = None;
        if self.size != other.size {
            return Err(Exceptions::illegal_argument_with("Sizes don't match"));
        }
        for (lhs, rhs) in self.bits.iter_mut().zip(other.bits.iter()) {
            //for (int i = 0; i < bits.length; i++) {
            // The last int could be incomplete (i.e. not have 32 bits in
            // it) but there is no problem since 0 XOR 0 == 0.
            *lhs ^= rhs;
        }
        Ok(())
    }

    /// # Arguments
    ///
    /// - `bitOffset`: first bit to start writing
    /// - `array`: array to write into. Bytes are written most-significant byte first. This is the
    ///   opposite of the internal representation, which is exposed by `getBitArray()`
    /// - `offset`: position in array to start writing
    /// - `numBytes`: how many bytes to write
    pub fn toBytes(&self, bitOffset: usize, array: &mut [u8], offset: usize, numBytes: usize) {
        let mut bitOffset = bitOffset;
        for i in 0..numBytes {
            //for (int i = 0; i < numBytes; i++) {
            let mut the_byte = 0;
            for j in 0..8 {
                if self.try_get(bitOffset).unwrap_or(false) {
                    the_byte |= 1 << (7 - j);
                }
                bitOffset += 1;
            }
            array[offset + i] = the_byte;
        }
    }

    /// Returns underlying array of ints. The first element holds the first 32 bits, and the least
    /// significant bit is bit 0.
    pub fn getBitArray(&self) -> &[BaseType] {
        &self.bits
    }

    /// Reverses all bits in the array.
    pub fn reverse(&mut self) {
        if self.size == 0 {
            return;
        }

        // check if we've already done the reverse operation once
        if let Some(reversed) = self.reversed.as_mut() {
            std::mem::swap(&mut self.bits, reversed);
            return;
        }

        // first we save off the current version as the reversed version
        self.reversed = Some(self.bits.clone());

        // reverse all int's first
        let len = (self.size - 1) / BASE_BITS;
        let oldBitsLen = len + 1;

        self.bits[..oldBitsLen].reverse();
        self.bits[..oldBitsLen]
            .iter_mut()
            .for_each(|bit_store| *bit_store = bit_store.reverse_bits());
        self.bits[oldBitsLen..].fill(0);

        // now correct the int's if the bit size isn't a multiple of 32
        if self.size != oldBitsLen * BASE_BITS {
            let leftOffset = oldBitsLen * BASE_BITS - self.size;
            let mut currentInt = self.bits[0] >> leftOffset;
            for i in 1..oldBitsLen {
                //for (int i = 1; i < oldBitsLen; i++) {
                let nextInt = self.bits[i];
                currentInt |= nextInt << (BASE_BITS - leftOffset);
                self.bits[i - 1] = currentInt;
                currentInt = nextInt >> leftOffset;
            }
            self.bits[oldBitsLen - 1] = currentInt;
        }
    }
}

impl fmt::Display for BitArray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut str = String::with_capacity(self.size + (self.size / 8) + 1);
        for i in 0..self.size {
            //for (int i = 0; i < size; i++) {
            if (i & 0x07) == 0 {
                str.push(' ');
            }
            str.push_str(if self.get(i) { "X" } else { "." });
        }
        write!(f, "{str}")
    }
}

impl Default for BitArray {
    fn default() -> Self {
        Self::new()
    }
}

impl From<BitArray> for Vec<u8> {
    fn from(value: BitArray) -> Self {
        (&value).into()
    }
}

impl From<&BitArray> for Vec<u8> {
    fn from(value: &BitArray) -> Self {
        let mut array = vec![0; value.getSizeInBytes()];
        value.toBytes(0, &mut array, 0, value.getSizeInBytes());
        array
    }
}

impl From<BitArray> for Vec<bool> {
    fn from(value: BitArray) -> Self {
        Self::from(&value)
    }
}

impl From<&BitArray> for Vec<bool> {
    fn from(value: &BitArray) -> Self {
        let mut array = vec![false; value.size];

        for (pixel, element) in array.iter_mut().enumerate().take(value.size) {
            *element = value.get(pixel);
        }

        array
    }
}

impl From<Vec<u8>> for BitArray {
    fn from(val: Vec<u8>) -> Self {
        let mut new_array = BitArray::with_size(val.len());
        for (pos, byte) in val.into_iter().enumerate() {
            if byte == 0 {
                new_array.set(pos)
            }
        }
        new_array
    }
}

fn makeArray(size: usize) -> Vec<BaseType> {
    vec![0; size.div_ceil(BASE_BITS)]
}

impl std::io::Read for BitArray {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let available_bits = self.size.saturating_sub(self.read_offset);
        let available_bytes = available_bits.div_ceil(8);
        let to_read = buf.len().min(available_bytes);

        self.toBytes(self.read_offset, buf, 0, to_read);
        self.read_offset = (self.read_offset + to_read * 8).min(self.size);

        Ok(to_read)
    }
}

impl std::io::Write for BitArray {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        for byte in buf {
            self.appendBits(*byte as BaseType, 8)
                .map_err(|e| std::io::Error::other(e.to_string()))?
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl std::io::Seek for BitArray {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        let byte_len = self.size / 8;
        let cur_byte = self.read_offset / 8;
        let new_byte: i128 = match pos {
            std::io::SeekFrom::Start(s) => s as i128,
            std::io::SeekFrom::End(e) => byte_len as i128 + e as i128,
            std::io::SeekFrom::Current(c) => cur_byte as i128 + c as i128,
        };
        if new_byte < 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid seek to a negative position",
            ));
        }
        let new_byte = usize::try_from(new_byte).map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "seek position overflow")
        })?;
        self.read_offset = new_byte.saturating_mul(8);
        Ok(new_byte as u64)
    }
}
