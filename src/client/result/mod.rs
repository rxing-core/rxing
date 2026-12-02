mod AbstractDoCoMoResultParser;
mod AddressBookAUResultParser;
mod AddressBookDoCoMoResultParser;
mod AddressBookParsedResult;
mod BizcardResultParser;
mod BookmarkDoCoMoResultParser;
mod CalendarParsedResult;
mod EmailAddressParsedResult;
mod EmailAddressResultParser;
mod EmailDoCoMoResultParser;
mod ExpandedProductParsedResult;
mod ExpandedProductResultParser;
mod GeoParsedResult;
mod GeoResultParser;
mod ISBNParsedResult;
mod ISBNResultParser;
mod ParsedResult;
mod ParsedResultType;
#[cfg(feature = "oned")]
mod ProductParsedResult;
#[cfg(feature = "oned")]
mod ProductResultParser;
mod ResultParser;
mod SMSMMSResultParser;
mod SMSParsedResult;
mod SMSTOMMSTOResultParser;
mod SMTPResultParser;
mod TelParsedResult;
mod TelResultParser;
mod TextParsedResult;
mod URIParsedResult;
mod URIResultParser;
mod URLTOResultParser;
mod VCardResultParser;
mod VEventResultParser;
mod VINParsedResult;
mod VINResultParser;
mod WifiParsedResult;
mod WifiResultParser;

use std::fmt;

pub use ParsedResult::*;
pub use ParsedResultType::*;
pub use ResultParser::*;
pub use TelParsedResult::*;
pub use TextParsedResult::*;
// pub use TelResultParser::*;
pub use ISBNParsedResult::*;
// pub use ISBNResultParser::*;
pub use WifiParsedResult::*;
// pub use WifiResultParser::*;
pub use GeoParsedResult::*;
// pub use GeoResultParser::*;
pub use AddressBookParsedResult::*;
pub use CalendarParsedResult::*;
pub use EmailAddressParsedResult::*;
pub use ExpandedProductParsedResult::*;
#[cfg(feature = "oned")]
pub use ProductParsedResult::*;
pub use SMSParsedResult::*;
pub use URIParsedResult::*;
pub use VINParsedResult::*;

mod other_parsed_result;
pub use other_parsed_result::*;

#[cfg(test)]
mod AddressBookParsedResultTestCase;
#[cfg(test)]
mod CalendarParsedResultTestCase;
#[cfg(test)]
mod EmailAddressParsedResultTestCase;
#[cfg(test)]
mod ExpandedProductParsedResultTestCase;
#[cfg(test)]
mod GeoParsedResultTestCase;
#[cfg(test)]
mod ISBNParsedResultTestCase;
#[cfg(test)]
mod ParsedReaderResultTestCase;
#[cfg(test)]
#[cfg(feature = "oned")]
mod ProductParsedResultTestCase;
#[cfg(test)]
mod SMSMMSParsedResultTestCase;
#[cfg(test)]
mod TelParsedResultTestCase;
#[cfg(test)]
mod URIParsedResultTestCase;
#[cfg(test)]
mod VINParsedResultTestCase;
#[cfg(test)]
mod WifiParsedResultTestCase;

/// The structured data found in a decoded barcode's text, as returned by
/// [`parseRXingResult`]. Each variant holds the result type for one
/// kind of data.
#[derive(PartialEq, Eq, Debug)]
pub enum ParsedClientResult {
    /// Plain text: anything no other parser recognized.
    TextResult(TextParsedRXingResult),
    /// A phone number, from a `tel:` URI.
    TelResult(TelParsedRXingResult),
    /// A book's ISBN: an EAN-13 barcode starting with 978 or 979.
    ISBNResult(ISBNParsedRXingResult),
    /// Wi-Fi network settings, from a `WIFI:` string.
    WiFiResult(WifiParsedRXingResult),
    /// A location, from a `geo:` URI.
    GeoResult(GeoParsedRXingResult),
    /// An SMS or MMS message, from an `sms:`, `mms:`, `smsto:` or `mmsto:` URI.
    SMSResult(SMSParsedRXingResult),
    /// A product code from a UPC-A, UPC-E, EAN-8 or EAN-13 barcode. Requires the `oned` feature.
    #[cfg(feature = "oned")]
    ProductResult(ProductParsedRXingResult),
    /// A URI or bare web address, from plain text, a `URLTO:` string or a `MEBKM:` bookmark.
    URIResult(URIParsedRXingResult),
    /// An email message, from an address, a `mailto:` or `smtp:` URI, or a `MATMSG:` string.
    EmailResult(EmailAddressParsedRXingResult),
    /// A vehicle identification number, from a Code 39 barcode with a valid check digit.
    VINResult(VINParsedRXingResult),
    /// Contact details, from a `MECARD:`, `BIZCARD:`, vCard or KDDI AU address book entry.
    AddressBookResult(AddressBookParsedRXingResult),
    /// A calendar event, from an iCalendar `VEVENT`.
    CalendarEventResult(CalendarParsedRXingResult),
    /// GS1 product data, such as dates, weight and price, from an RSS Expanded (GS1 DataBar Expanded) barcode.
    ExpandedProductResult(ExpandedProductParsedRXingResult),
    /// Data from a custom parser passed to [`parse_result_with_parsers`] or [`parse_result_with_parser`].
    Other(OtherParsedResult),
}

impl ParsedRXingResult for ParsedClientResult {
    fn getType(&self) -> ParsedRXingResultType {
        match self {
            ParsedClientResult::TextResult(a) => a.getType(),
            ParsedClientResult::TelResult(a) => a.getType(),
            ParsedClientResult::ISBNResult(a) => a.getType(),
            ParsedClientResult::WiFiResult(a) => a.getType(),
            ParsedClientResult::GeoResult(a) => a.getType(),
            ParsedClientResult::SMSResult(a) => a.getType(),
            #[cfg(feature = "oned")]
            ParsedClientResult::ProductResult(a) => a.getType(),
            ParsedClientResult::URIResult(a) => a.getType(),
            ParsedClientResult::EmailResult(a) => a.getType(),
            ParsedClientResult::VINResult(a) => a.getType(),
            ParsedClientResult::AddressBookResult(a) => a.getType(),
            ParsedClientResult::CalendarEventResult(a) => a.getType(),
            ParsedClientResult::ExpandedProductResult(a) => a.getType(),
            ParsedClientResult::Other(a) => a.getType(),
        }
    }

    fn getDisplayRXingResult(&self) -> String {
        match self {
            ParsedClientResult::TextResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::TelResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::ISBNResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::WiFiResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::GeoResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::SMSResult(a) => a.getDisplayRXingResult(),
            #[cfg(feature = "oned")]
            ParsedClientResult::ProductResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::URIResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::EmailResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::VINResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::AddressBookResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::CalendarEventResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::ExpandedProductResult(a) => a.getDisplayRXingResult(),
            ParsedClientResult::Other(a) => a.getDisplayRXingResult(),
        }
    }
}

impl fmt::Display for ParsedClientResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.getDisplayRXingResult())
    }
}
