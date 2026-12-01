/*
 * Copyright 2008 ZXing authors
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

// package com.google.zxing.client.result;

use super::ParsedRXingResult;

/// Represents a parsed result that encodes a product ISBN number.
///
/// Author: jbreiden@google.com (Jeff Breidenbach)
#[derive(PartialEq, Eq, Hash, Debug)]
pub struct ISBNParsedRXingResult {
    isbn: String,
}
impl ParsedRXingResult for ISBNParsedRXingResult {
    fn getType(&self) -> super::ParsedRXingResultType {
        super::ParsedRXingResultType::Isbn
    }

    fn getDisplayRXingResult(&self) -> String {
        self.isbn.clone()
    }
}

impl ISBNParsedRXingResult {
    /// Creates a result. Parsing builds these for you; this is for custom parsers and tests.
    pub fn new(isbn: String) -> Self {
        Self { isbn }
    }

    /// Returns the 13-digit ISBN.
    pub fn getISBN(&self) -> &str {
        &self.isbn
    }
}
