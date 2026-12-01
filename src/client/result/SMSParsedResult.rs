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

use super::{ParsedRXingResult, ParsedRXingResultType, ResultParser};

/// Represents a parsed result that encodes an SMS message, including recipients, subject
/// and body text.
///
/// Author: Sean Owen
#[derive(PartialEq, Eq, Hash, Debug)]
pub struct SMSParsedRXingResult {
    numbers: Vec<String>,
    vias: Vec<String>,
    subject: String,
    body: String,
}

impl ParsedRXingResult for SMSParsedRXingResult {
    fn getType(&self) -> super::ParsedRXingResultType {
        ParsedRXingResultType::Sms
    }

    fn getDisplayRXingResult(&self) -> String {
        let mut result = String::with_capacity(100);
        ResultParser::maybe_append_multiple(&self.numbers, &mut result);
        ResultParser::maybe_append_string(&self.subject, &mut result);
        ResultParser::maybe_append_string(&self.body, &mut result);
        result
    }
}

impl SMSParsedRXingResult {
    /// Creates a result. Parsing builds these for you; this is for custom parsers and tests. Creates a message to one number; an empty `via` means none.
    pub fn with_singles(number: String, via: String, subject: String, body: String) -> Self {
        let vias = if via.is_empty() {
            Vec::new()
        } else {
            vec![via]
        };
        Self {
            numbers: vec![number],
            vias,
            subject,
            body,
        }
    }

    /// Creates a result. Parsing builds these for you; this is for custom parsers and tests. `vias[i]`, if present, is the route for `numbers[i]`.
    pub fn with_arrays(
        numbers: Vec<String>,
        vias: Vec<String>,
        subject: String,
        body: String,
    ) -> Self {
        Self {
            numbers,
            vias,
            subject,
            body,
        }
    }

    /// Rebuilds an `sms:` URI from the numbers, routes, body and subject.
    pub fn getSMSURI(&self) -> String {
        let mut result = String::new();
        result.push_str("sms:");
        let mut first = true;
        for (i, number) in self.numbers.iter().enumerate() {
            if first {
                first = false;
            } else {
                result.push(',');
            }
            result.push_str(number);
            if let Some(via) = self.vias.get(i)
                && !via.is_empty()
            {
                result.push_str(";via=");
                result.push_str(via);
            }
        }
        let has_body = !self.body.is_empty();
        let has_subject = !self.subject.is_empty();
        if has_body || has_subject {
            result.push('?');
            if has_body {
                result.push_str("body=");
                result.push_str(&self.body);
            }
            if has_subject {
                if has_body {
                    result.push('&');
                }
                result.push_str("subject=");
                result.push_str(&self.subject);
            }
        }
        result
    }

    /// Returns the recipient phone numbers.
    pub fn getNumbers(&self) -> &Vec<String> {
        &self.numbers
    }

    /// Returns the `;via=` route for each number that has one. This is not part of the `sms:` URI
    /// standard, but appears in earlier drafts.
    pub fn getVias(&self) -> &Vec<String> {
        &self.vias
    }

    /// Returns the subject, or an empty string.
    pub fn getSubject(&self) -> &str {
        &self.subject
    }

    /// Returns the message text, or an empty string.
    pub fn getBody(&self) -> &str {
        &self.body
    }
}
