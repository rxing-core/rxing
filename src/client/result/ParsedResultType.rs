/*
 * Copyright 2010 ZXing authors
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

/// Represents the type of data encoded by a barcode -- from plain text, to a
/// URI, to an e-mail address, etc.
///
/// Author: Sean Owen
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum ParsedRXingResultType {
    /// Contact details: [`AddressBookParsedRXingResult`](super::AddressBookParsedRXingResult).
    Addressbook,
    /// An email message: [`EmailAddressParsedRXingResult`](super::EmailAddressParsedRXingResult).
    EmailAddress,
    /// A product code: `ProductParsedRXingResult` or [`ExpandedProductParsedRXingResult`](super::ExpandedProductParsedRXingResult).
    Product,
    /// A URI: [`URIParsedRXingResult`](super::URIParsedRXingResult).
    Uri,
    /// Plain text: [`TextParsedRXingResult`](super::TextParsedRXingResult).
    Text,
    /// A location: [`GeoParsedRXingResult`](super::GeoParsedRXingResult).
    Geo,
    /// A phone number: [`TelParsedRXingResult`](super::TelParsedRXingResult).
    Tel,
    /// An SMS or MMS message: [`SMSParsedRXingResult`](super::SMSParsedRXingResult).
    Sms,
    /// A calendar event: [`CalendarParsedRXingResult`](super::CalendarParsedRXingResult).
    Calendar,
    /// Wi-Fi network settings: [`WifiParsedRXingResult`](super::WifiParsedRXingResult).
    Wifi,
    /// A book's ISBN: [`ISBNParsedRXingResult`](super::ISBNParsedRXingResult).
    Isbn,
    /// A vehicle identification number: [`VINParsedRXingResult`](super::VINParsedRXingResult).
    Vin,
    /// Data from a custom parser: [`OtherParsedResult`](super::OtherParsedResult).
    Other,
}
