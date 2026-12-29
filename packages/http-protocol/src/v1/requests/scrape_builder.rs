//! `Scrape` request builder for the HTTP tracker.
//!
//! Types for building scrape request URLs to send to an HTTP tracker.
use std::error::Error;
use std::fmt;
use std::str::FromStr;

use torrust_info_hash::InfoHash;

use crate::percent_encoding::percent_encode_byte_array;

/// The scrape request query string builder.
pub struct Query {
    pub info_hash: Vec<InfoHash>,
}

impl fmt::Display for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.build())
    }
}

impl Query {
    /// It builds the URL query component for the scrape request.
    #[must_use]
    pub fn build(&self) -> String {
        self.params().to_string()
    }

    #[must_use]
    pub fn params(&self) -> QueryParams {
        QueryParams::from(self)
    }
}

/// Builder for constructing a scrape `Query`.
pub struct QueryBuilder {
    scrape_query: Query,
}

impl Default for QueryBuilder {
    fn default() -> Self {
        let default_scrape_query = Query {
            info_hash: vec![InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap()], // DevSkim: ignore DS173237
        };
        Self {
            scrape_query: default_scrape_query,
        }
    }
}

impl QueryBuilder {
    #[must_use]
    pub fn with_one_info_hash(mut self, info_hash: &InfoHash) -> Self {
        self.scrape_query.info_hash = vec![*info_hash];
        self
    }

    #[must_use]
    pub fn add_info_hash(mut self, info_hash: &InfoHash) -> Self {
        self.scrape_query.info_hash.push(*info_hash);
        self
    }

    #[must_use]
    pub fn query(self) -> Query {
        self.scrape_query
    }
}

/// Query parameters for a HTTP Scrape request.
pub struct QueryParams {
    pub info_hash: Vec<String>,
}

impl QueryParams {
    pub fn set_one_info_hash_param(&mut self, info_hash: &str) {
        self.info_hash = vec![info_hash.to_string()];
    }
}

impl std::fmt::Display for QueryParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let query = self
            .info_hash
            .iter()
            .map(|info_hash| format!("info_hash={info_hash}"))
            .collect::<Vec<String>>()
            .join("&");

        write!(f, "{query}")
    }
}

impl QueryParams {
    #[must_use]
    pub fn from(scrape_query: &Query) -> Self {
        let info_hashes = scrape_query
            .info_hash
            .iter()
            .map(|info_hash| percent_encode_byte_array(&info_hash.bytes()))
            .collect::<Vec<String>>();

        Self { info_hash: info_hashes }
    }
}

#[derive(Debug)]
pub struct ConversionError(String);

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid infohash: {}", self.0)
    }
}

impl Error for ConversionError {}

impl TryFrom<&[String]> for Query {
    type Error = ConversionError;

    fn try_from(info_hashes: &[String]) -> Result<Self, Self::Error> {
        let mut validated_info_hashes: Vec<InfoHash> = Vec::new();

        for info_hash in info_hashes {
            let validated_info_hash = InfoHash::from_str(info_hash).map_err(|_| ConversionError(info_hash.clone()))?;
            validated_info_hashes.push(validated_info_hash);
        }

        Ok(Self {
            info_hash: validated_info_hashes,
        })
    }
}

impl TryFrom<Vec<String>> for Query {
    type Error = ConversionError;

    fn try_from(info_hashes: Vec<String>) -> Result<Self, Self::Error> {
        let mut validated_info_hashes: Vec<InfoHash> = Vec::new();

        for info_hash in info_hashes {
            let validated_info_hash = InfoHash::from_str(&info_hash).map_err(|_| ConversionError(info_hash.clone()))?;
            validated_info_hashes.push(validated_info_hash);
        }

        Ok(Self {
            info_hash: validated_info_hashes,
        })
    }
}

#[cfg(test)]
mod tests {

    use torrust_info_hash::InfoHash;

    const HASH_1: InfoHash = InfoHash([0x11; 20]);
    const HASH_2: InfoHash = InfoHash([0x22; 20]);

    mod the_query_string {

        use torrust_info_hash::InfoHash;

        use crate::v1::requests::scrape_builder::Query;

        #[test]
        fn it_should_repeat_the_info_hash_param_for_each_info_hash_in_order() {
            let query = Query {
                info_hash: vec![
                    "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0".parse::<InfoHash>().unwrap(), // DevSkim: ignore DS173237
                    InfoHash([0xAA; 20]),
                ],
            };

            let query_string = query.to_string();

            assert_eq!(
                query_string,
                "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0\
                 &info_hash=%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA"
            );
        }
    }

    /// The console client converts what the user typed, so one mistyped
    /// info-hash must refuse the whole list instead of being skipped.
    mod converting_hexadecimal_texts {

        use super::{HASH_1, HASH_2};
        use crate::v1::requests::scrape_builder::Query;

        const HASH_1_TEXT: &str = "1111111111111111111111111111111111111111";
        const HASH_2_TEXT: &str = "2222222222222222222222222222222222222222";

        #[test]
        fn it_should_keep_every_info_hash_of_a_slice_in_order() {
            let texts = [HASH_1_TEXT.to_string(), HASH_2_TEXT.to_string()];

            let query = Query::try_from(texts.as_slice()).unwrap();

            assert_eq!(query.info_hash, vec![HASH_1, HASH_2]);
        }

        #[test]
        fn it_should_keep_every_info_hash_of_a_vec_in_order() {
            let texts = vec![HASH_1_TEXT.to_string(), HASH_2_TEXT.to_string()];

            let query = Query::try_from(texts).unwrap();

            assert_eq!(query.info_hash, vec![HASH_1, HASH_2]);
        }

        #[test]
        fn it_should_refuse_a_slice_with_one_invalid_info_hash_and_name_it() {
            let texts = [HASH_1_TEXT.to_string(), "mistyped".to_string(), HASH_2_TEXT.to_string()];

            let error = Query::try_from(texts.as_slice()).err().unwrap();

            assert_eq!(error.to_string(), "Invalid infohash: mistyped");
        }

        #[test]
        fn it_should_refuse_a_vec_with_one_invalid_info_hash_and_name_it() {
            let texts = vec![HASH_1_TEXT.to_string(), "mistyped".to_string(), HASH_2_TEXT.to_string()];

            let error = Query::try_from(texts).err().unwrap();

            assert_eq!(error.to_string(), "Invalid infohash: mistyped");
        }
    }

    mod the_query_builder {

        use super::{HASH_1, HASH_2};
        use crate::v1::requests::scrape_builder::QueryBuilder;

        #[test]
        fn it_should_hold_only_the_given_info_hash_when_it_is_set_with_one() {
            let builder = QueryBuilder::default();

            let query = builder.with_one_info_hash(&HASH_1).query();

            assert_eq!(query.info_hash, vec![HASH_1]);
        }

        #[test]
        fn it_should_add_an_info_hash_after_the_one_it_already_holds() {
            let builder = QueryBuilder::default().with_one_info_hash(&HASH_1);

            let query = builder.add_info_hash(&HASH_2).query();

            assert_eq!(query.info_hash, vec![HASH_1, HASH_2]);
        }
    }
}
