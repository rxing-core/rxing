/*
 * Copyright (C) 2010 ZXing authors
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

/*
 * These authors would like to acknowledge the Spanish Ministry of Industry,
 * Tourism and Trade, for the support in the project TSI020301-2008-2
 * "PIRAmIDE: Personalizable Interactions with Resources on AmI-enabled
 * Mobile Dynamic Environments", led by Treelogic
 * ( http://www.treelogic.com/ ):
 *
 *   http://www.piramidepse.com/
 */

// package com.google.zxing.client.result;

// import java.util.Map;
// import java.util.Objects;

use std::collections::HashMap;

use super::{ParsedRXingResult, ParsedRXingResultType};

/// Represents a parsed result that encodes extended product information as encoded
/// by the RSS format, like weight, price, dates, etc.
///
/// Authors: Antonio Manuel Benjumea Conde, Servinform, S.A., Agustín Delgado, Servinform, S.A.
#[derive(PartialEq, Eq, Debug)]
pub struct ExpandedProductParsedRXingResult {
    rawText: String,
    productID: String,
    sscc: String,
    lotNumber: String,
    productionDate: String,
    packagingDate: String,
    bestBeforeDate: String,
    expirationDate: String,
    weight: String,
    weightType: String,
    weightIncrement: String,
    price: String,
    priceIncrement: String,
    priceCurrency: String,
    // For AIS that not exist in this object
    uncommonAIs: HashMap<String, String>,
}
impl ParsedRXingResult for ExpandedProductParsedRXingResult {
    fn getType(&self) -> super::ParsedRXingResultType {
        ParsedRXingResultType::Product
    }

    fn getDisplayRXingResult(&self) -> String {
        self.rawText.clone()
    }
}

impl ExpandedProductParsedRXingResult {
    /// [`getWeightType`](Self::getWeightType) for a weight in kilograms.
    pub const KILOGRAM: &'static str = "KG";
    /// [`getWeightType`](Self::getWeightType) for a weight in pounds.
    pub const POUND: &'static str = "LB";

    /// Creates a result. Parsing builds these for you; this is for custom parsers and tests.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rawText: String,
        productID: String,
        sscc: String,
        lotNumber: String,
        productionDate: String,
        packagingDate: String,
        bestBeforeDate: String,
        expirationDate: String,
        weight: String,
        weightType: String,
        weightIncrement: String,
        price: String,
        priceIncrement: String,
        priceCurrency: String,
        uncommonAIs: HashMap<String, String>,
    ) -> Self {
        Self {
            rawText,
            productID,
            sscc,
            lotNumber,
            productionDate,
            packagingDate,
            bestBeforeDate,
            expirationDate,
            weight,
            weightType,
            weightIncrement,
            price,
            priceIncrement,
            priceCurrency,
            uncommonAIs,
        }
    }

    /// Returns the decoded text the fields were read from.
    pub fn getRawText(&self) -> &str {
        &self.rawText
    }

    /// Returns the GTIN (application identifier 01), or an empty string.
    pub fn getProductID(&self) -> &str {
        &self.productID
    }

    /// Returns the serial shipping container code (AI 00), or an empty string.
    pub fn getSscc(&self) -> &str {
        &self.sscc
    }

    /// Returns the batch or lot number (AI 10), or an empty string.
    pub fn getLotNumber(&self) -> &str {
        &self.lotNumber
    }

    /// Returns the production date (AI 11) as `YYMMDD`, or an empty string.
    pub fn getProductionDate(&self) -> &str {
        &self.productionDate
    }

    /// Returns the packaging date (AI 13) as `YYMMDD`, or an empty string.
    pub fn getPackagingDate(&self) -> &str {
        &self.packagingDate
    }

    /// Returns the best-before date (AI 15) as `YYMMDD`, or an empty string.
    pub fn getBestBeforeDate(&self) -> &str {
        &self.bestBeforeDate
    }

    /// Returns the expiration date (AI 17) as `YYMMDD`, or an empty string.
    pub fn getExpirationDate(&self) -> &str {
        &self.expirationDate
    }

    /// Returns the net weight (AI 310n or 320n) as decoded, without its decimal point; see
    /// [`getWeightIncrement`](Self::getWeightIncrement). Empty if there is none.
    pub fn getWeight(&self) -> &str {
        &self.weight
    }

    /// Returns [`KILOGRAM`](Self::KILOGRAM) or [`POUND`](Self::POUND), or an empty string if there is
    /// no weight.
    pub fn getWeightType(&self) -> &str {
        &self.weightType
    }

    /// Returns the number of decimal places in [`getWeight`](Self::getWeight), a digit from `"0"`
    /// to `"9"` taken from the application identifier.
    pub fn getWeightIncrement(&self) -> &str {
        &self.weightIncrement
    }

    /// Returns the price (AI 392n or 393n) as decoded, without its decimal point; see
    /// [`getPriceIncrement`](Self::getPriceIncrement). Empty if there is none.
    pub fn getPrice(&self) -> &str {
        &self.price
    }

    /// Returns the number of decimal places in [`getPrice`](Self::getPrice), a digit from `"0"` to
    /// `"3"` taken from the application identifier.
    pub fn getPriceIncrement(&self) -> &str {
        &self.priceIncrement
    }

    /// Returns the ISO 4217 numeric currency code from AI 393n, such as `"978"` for euros, or an
    /// empty string.
    pub fn getPriceCurrency(&self) -> &str {
        &self.priceCurrency
    }

    /// Returns every other application identifier found, mapped to its value.
    pub fn getUncommonAIs(&self) -> &HashMap<String, String> {
        &self.uncommonAIs
    }
}
