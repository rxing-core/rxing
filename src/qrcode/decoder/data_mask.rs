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

use crate::{Exceptions, common::BitMatrix};

/// Encapsulates data masks for the data bits in a QR code, per ISO 18004:2006 6.8. Implementations
/// of this class can un-mask a raw BitMatrix. For simplicity, they will unmask the entire
/// BitMatrix, including areas used for finder patterns, timing patterns, etc. These areas should be
/// unused after the point they are unmasked anyway.
///  Note that the diagram in section 6.8.1 is misleading since it indicates that i is column
/// position and j is row position. In fact, as the text says, i is row position and j is column
/// position.
///
/// Author: Sean Owen
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum DataMask {
    // See ISO 18004:2006 6.8.1
    /// 000: mask bits for which (x + y) mod 2 == 0
    DATA_MASK_000,

    /// 001: mask bits for which x mod 2 == 0
    DATA_MASK_001,

    /// 010: mask bits for which y mod 3 == 0
    DATA_MASK_010,

    /// 011: mask bits for which (x + y) mod 3 == 0
    DATA_MASK_011,

    /// 100: mask bits for which (x/2 + y/3) mod 2 == 0
    DATA_MASK_100,

    /// 101: mask bits for which xy mod 2 + xy mod 3 == 0
    /// equivalently, such that xy mod 6 == 0
    DATA_MASK_101,

    /// 110: mask bits for which (xy mod 2 + xy mod 3) mod 2 == 0
    /// equivalently, such that xy mod 6 < 3
    DATA_MASK_110,

    /// 111: mask bits for which ((x+y)mod 2 + xy mod 3) mod 2 == 0
    /// equivalently, such that (x + y + xy mod 3) mod 2 == 0
    DATA_MASK_111,
    // End of enum constants.
}

impl DataMask {
    #[inline(always)]
    const fn is_masked_const<const MASK: u8>(i: u32, j: u32) -> bool {
        const {
            assert!(MASK < 8, "QR data mask index must be in 0..=7");
        }
        match MASK {
            0 => ((i + j) & 0x01) == 0,
            1 => (i & 0x01) == 0,
            2 => j.is_multiple_of(3),
            3 => (i + j).is_multiple_of(3),
            4 => (((i / 2) + (j / 3)) & 0x01) == 0,
            5 => (i * j).is_multiple_of(6),
            6 => ((i * j) % 6) < 3,
            7 => ((i + j + ((i * j) % 3)) & 0x01) == 0,
            _ => unreachable!(),
        }
    }

    fn unmask_const<const MASK: u8>(bits: &mut BitMatrix, dimension: u32) {
        for i in 0..dimension {
            for j in 0..dimension {
                if Self::is_masked_const::<MASK>(i, j) {
                    bits.flip_coords(j, i);
                }
            }
        }
    }

    /// Implementations of this method reverse the data masking process applied to a QR Code and
    /// make its bits ready to read.
    ///
    /// # Arguments
    ///
    /// - `bits`: representation of QR Code bits
    /// - `dimension`: dimension of QR Code, represented by bits, being unmasked
    pub fn unmaskBitMatrix(&self, bits: &mut BitMatrix, dimension: u32) {
        match self {
            DataMask::DATA_MASK_000 => Self::unmask_const::<0>(bits, dimension),
            DataMask::DATA_MASK_001 => Self::unmask_const::<1>(bits, dimension),
            DataMask::DATA_MASK_010 => Self::unmask_const::<2>(bits, dimension),
            DataMask::DATA_MASK_011 => Self::unmask_const::<3>(bits, dimension),
            DataMask::DATA_MASK_100 => Self::unmask_const::<4>(bits, dimension),
            DataMask::DATA_MASK_101 => Self::unmask_const::<5>(bits, dimension),
            DataMask::DATA_MASK_110 => Self::unmask_const::<6>(bits, dimension),
            DataMask::DATA_MASK_111 => Self::unmask_const::<7>(bits, dimension),
        }
    }

    pub fn isMasked(&self, i: u32, j: u32) -> bool {
        match self {
            DataMask::DATA_MASK_000 => Self::is_masked_const::<0>(i, j),
            DataMask::DATA_MASK_001 => Self::is_masked_const::<1>(i, j),
            DataMask::DATA_MASK_010 => Self::is_masked_const::<2>(i, j),
            DataMask::DATA_MASK_011 => Self::is_masked_const::<3>(i, j),
            DataMask::DATA_MASK_100 => Self::is_masked_const::<4>(i, j),
            DataMask::DATA_MASK_101 => Self::is_masked_const::<5>(i, j),
            DataMask::DATA_MASK_110 => Self::is_masked_const::<6>(i, j),
            DataMask::DATA_MASK_111 => Self::is_masked_const::<7>(i, j),
        }
    }
}

/*

  /**
   * 000: mask bits for which (x + y) mod 2 == 0
   */
  DATA_MASK_000() {
    @Override
    boolean isMasked(int i, int j) {
      return ((i + j) & 0x01) == 0;
    }
  },

  /**
   * 001: mask bits for which x mod 2 == 0
   */
  DATA_MASK_001() {
    @Override
    boolean isMasked(int i, int j) {
      return (i & 0x01) == 0;
    }
  },

  /**
   * 010: mask bits for which y mod 3 == 0
   */
  DATA_MASK_010() {
    @Override
    boolean isMasked(int i, int j) {
      return j % 3 == 0;
    }
  },

  /**
   * 011: mask bits for which (x + y) mod 3 == 0
   */
  DATA_MASK_011() {
    @Override
    boolean isMasked(int i, int j) {
      return (i + j) % 3 == 0;
    }
  },

  /**
   * 100: mask bits for which (x/2 + y/3) mod 2 == 0
   */
  DATA_MASK_100() {
    @Override
    boolean isMasked(int i, int j) {
      return (((i / 2) + (j / 3)) & 0x01) == 0;
    }
  },

  /**
   * 101: mask bits for which xy mod 2 + xy mod 3 == 0
   * equivalently, such that xy mod 6 == 0
   */
  DATA_MASK_101() {
    @Override
    boolean isMasked(int i, int j) {
      return (i * j) % 6 == 0;
    }
  },

  /**
   * 110: mask bits for which (xy mod 2 + xy mod 3) mod 2 == 0
   * equivalently, such that xy mod 6 < 3
   */
  DATA_MASK_110() {
    @Override
    boolean isMasked(int i, int j) {
      return ((i * j) % 6) < 3;
    }
  },

  /**
   * 111: mask bits for which ((x+y)mod 2 + xy mod 3) mod 2 == 0
   * equivalently, such that (x + y + xy mod 3) mod 2 == 0
   */
  DATA_MASK_111() {
    @Override
    boolean isMasked(int i, int j) {
      return ((i + j + ((i * j) % 3)) & 0x01) == 0;
    }
  };

  // End of enum constants.


  /**
   * <p>Implementations of this method reverse the data masking process applied to a QR Code and
   * make its bits ready to read.</p>
   *
   * @param bits representation of QR Code bits
   * @param dimension dimension of QR Code, represented by bits, being unmasked
   */
  final void unmaskBitMatrix(BitMatrix bits, int dimension) {
    for (int i = 0; i < dimension; i++) {
      for (int j = 0; j < dimension; j++) {
        if (isMasked(i, j)) {
          bits.flip(j, i);
        }
      }
    }
  }

  abstract boolean isMasked(int i, int j);
*/

impl TryFrom<u8> for DataMask {
    type Error = Exceptions;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(DataMask::DATA_MASK_000),
            1 => Ok(DataMask::DATA_MASK_001),
            2 => Ok(DataMask::DATA_MASK_010),
            3 => Ok(DataMask::DATA_MASK_011),
            4 => Ok(DataMask::DATA_MASK_100),
            5 => Ok(DataMask::DATA_MASK_101),
            6 => Ok(DataMask::DATA_MASK_110),
            7 => Ok(DataMask::DATA_MASK_111),
            _ => Err(Exceptions::illegal_argument_with(format!(
                "{value} is not between 0 and 7"
            ))),
        }
    }
}
