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

// package com.google.zxing.client.result;

use super::{ParsedRXingResult, ParsedRXingResultType, ResultParser};

/// Represents a parsed result that encodes an email message including recipients, subject
/// and body text.
///
/// Author: Sean Owen
#[derive(PartialEq, Eq, Hash, Debug)]
pub struct EmailAddressParsedRXingResult {
    tos: Vec<String>,
    ccs: Vec<String>,
    bccs: Vec<String>,
    subject: String,
    body: String,
}
impl ParsedRXingResult for EmailAddressParsedRXingResult {
    fn getType(&self) -> super::ParsedRXingResultType {
        ParsedRXingResultType::EmailAddress
    }

    fn getDisplayRXingResult(&self) -> String {
        let mut result = String::with_capacity(30);
        ResultParser::maybe_append_multiple(&self.tos, &mut result);
        ResultParser::maybe_append_multiple(&self.ccs, &mut result);
        ResultParser::maybe_append_multiple(&self.bccs, &mut result);
        ResultParser::maybe_append_string(&self.subject, &mut result);
        ResultParser::maybe_append_string(&self.body, &mut result);

        result
    }
}

impl EmailAddressParsedRXingResult {
    /// Creates a result. Parsing builds these for you; this is for custom parsers and tests. Creates a message to one recipient.
    pub fn new(to: String) -> Self {
        Self::with_details(
            vec![to],
            Vec::new(),
            Vec::new(),
            String::default(),
            String::default(),
        )
    }

    /// Creates a result. Parsing builds these for you; this is for custom parsers and tests.
    pub fn with_details(
        tos: Vec<String>,
        ccs: Vec<String>,
        bccs: Vec<String>,
        subject: String,
        body: String,
    ) -> Self {
        Self {
            tos,
            ccs,
            bccs,
            subject,
            body,
        }
    }

    /// **Deprecated:** use `getTos()`
    ///
    /// Returns the first recipient of [`getTos`](Self::getTos), or an empty string if there is none.
    #[deprecated]
    pub fn getEmailAddress(&self) -> &str {
        if self.tos.is_empty() {
            ""
        } else {
            &self.tos[0]
        }
        // return tos == null || tos.length == 0 ? null : tos[0];
    }

    /// Returns the recipients.
    pub fn getTos(&self) -> &[String] {
        &self.tos
    }

    /// Returns the carbon-copy recipients.
    pub fn getCCs(&self) -> &[String] {
        &self.ccs
    }

    /// Returns the blind carbon-copy recipients.
    pub fn getBCCs(&self) -> &[String] {
        &self.bccs
    }

    /// Returns the subject, or an empty string.
    pub fn getSubject(&self) -> &str {
        &self.subject
    }

    /// Returns the body text, or an empty string.
    pub fn getBody(&self) -> &str {
        &self.body
    }

    /// **Deprecated:** without replacement
    ///
    /// Returns "mailto:".
    #[deprecated]
    pub fn getMailtoURI() -> &'static str {
        "mailto:"
    }
}
