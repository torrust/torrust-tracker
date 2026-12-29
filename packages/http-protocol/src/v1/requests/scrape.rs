//! `Scrape` request for the HTTP tracker.
//!
//! Data structures and logic for parsing the `scrape` request.
use thiserror::Error;
use torrust_info_hash::InfoHash;

use crate::percent_encoding::{InfoHashDecodeError, MalformedPercentEncoding, percent_decode_info_hash};
use crate::v1::echo::echo;
use crate::v1::query::Query;
use crate::v1::responses;

// Query param names
const INFO_HASH: &str = "info_hash";

/// The maximum number of `info_hash` params kept from an HTTP scrape request.
///
/// An abuse-mitigation policy value that bounds the decoding and the lookup
/// work of one request. It does not bound the parsing of the query: every
/// param of the query is parsed before this limit applies. What bounds that is
/// the default limit of the HTTP library on the size of the request head; the
/// tracker sets none of its own. Unlike UDP, HTTP
/// has no transport reason for a limit. Params past the limit,
/// duplicates included, are ignored without being decoded; the request is
/// still served and [`Scrape::truncated`] reports the fact. A per-request cap
/// does not replace rate limiting: parallel requests bypass it.
///
/// This is a policy limit: BEP 48 allows more. It is registered, with the
/// behaviour above it and when to reconsider it, in the "Register of policy
/// limits" of
/// `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`.
/// See also `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`.
pub const MAX_SCRAPE_INFO_HASHES: usize = 100;

#[derive(Debug, PartialEq, Eq)]
pub struct Scrape {
    /// The info hashes to scrape: at most the first [`MAX_SCRAPE_INFO_HASHES`]
    /// of the request, in request order.
    pub info_hashes: Vec<InfoHash>,
    /// Whether the request had more `info_hash` params than
    /// [`MAX_SCRAPE_INFO_HASHES`], so `info_hashes` is not all of them.
    ///
    /// The response does not say so; the flag lets the layer above report the
    /// fact to the operator.
    pub truncated: bool,
}

/// Errors that can occur while parsing a scrape request.
///
/// Some variants retain raw query values, so this type must not be reused as an
/// event payload. See the [general error-events
/// EPIC](../../../../../docs/issues/drafts/generalize-error-events/EPIC.md) before
/// exposing parser failures through an event stream.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ParseScrapeQueryError {
    /// The request has no URL query at all.
    #[error("missing query params for scrape request: the URL has no query string")]
    MissingParams,
    /// The mandatory `info_hash` param is missing.
    #[error("missing param {param_name}")]
    MissingParam { param_name: String },
    /// An `info_hash` is invalid.
    ///
    /// The message does not print the source: its text comes from the
    /// `torrust-info-hash` crate, which this workspace does not control, and
    /// the message reaches the client.
    #[error(
        "invalid param value {} for {param_name}: it must percent-decode to exactly 20 bytes",
        echo(param_value)
    )]
    InvalidInfoHashParam {
        param_name: String,
        param_value: String,
        #[source]
        source: torrust_info_hash::ConversionError,
    },
    /// An `info_hash` holds a `%` that is not followed by two hexadecimal digits.
    ///
    /// It is a bad request the client can fix: the message names the parameter and repeats its value.
    #[error("invalid param value {} for {param_name}: {source}", echo(param_value))]
    MalformedPercentEncoding {
        param_name: String,
        param_value: String,
        #[source]
        source: MalformedPercentEncoding,
    },
}

impl From<ParseScrapeQueryError> for responses::error::Error {
    fn from(err: ParseScrapeQueryError) -> Self {
        Self {
            failure_reason: format!("Invalid scrape request: {err}"),
        }
    }
}

impl TryFrom<Query> for Scrape {
    type Error = ParseScrapeQueryError;

    fn try_from(query: Query) -> Result<Self, Self::Error> {
        let Some(raw_params) = query.get_param_vec(INFO_HASH) else {
            return Err(ParseScrapeQueryError::MissingParam {
                param_name: INFO_HASH.to_owned(),
            });
        };

        // Only the number of params past the limit is looked at: their values
        // are neither decoded nor validated.
        let truncated = raw_params.len() > MAX_SCRAPE_INFO_HASHES;

        let info_hashes = raw_params
            .into_iter()
            .take(MAX_SCRAPE_INFO_HASHES)
            .map(decode_info_hash)
            .collect::<Result<Vec<InfoHash>, ParseScrapeQueryError>>()?;

        Ok(Self { info_hashes, truncated })
    }
}

fn decode_info_hash(raw_param: String) -> Result<InfoHash, ParseScrapeQueryError> {
    percent_decode_info_hash(&raw_param).map_err(|err| match err {
        InfoHashDecodeError::InvalidLength(source) => ParseScrapeQueryError::InvalidInfoHashParam {
            param_name: INFO_HASH.to_owned(),
            param_value: raw_param,
            source,
        },
        InfoHashDecodeError::MalformedPercentEncoding(source) => ParseScrapeQueryError::MalformedPercentEncoding {
            param_name: INFO_HASH.to_owned(),
            param_value: raw_param,
            source,
        },
    })
}

#[cfg(test)]
mod tests {

    mod scrape_request {

        use torrust_info_hash::InfoHash;

        use crate::v1::query::Query;
        use crate::v1::requests::scrape::Scrape;

        #[test]
        fn it_should_be_instantiated_from_the_url_query_with_only_one_infohash() {
            let raw_query = "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0";

            let query = raw_query.parse::<Query>().unwrap();

            let scrape_request = Scrape::try_from(query).unwrap();

            assert_eq!(
                scrape_request,
                Scrape {
                    info_hashes: vec!["3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0".parse::<InfoHash>().unwrap()],
                    truncated: false,
                }
            );
        }

        mod when_it_is_instantiated_from_the_url_query_params {

            use crate::v1::query::Query;
            use crate::v1::requests::scrape::{ParseScrapeQueryError, Scrape};

            #[test]
            fn it_should_fail_if_the_query_does_not_include_the_info_hash_param() {
                let query = "another_param=NOT_RELEVANT".parse::<Query>().unwrap();

                let error = Scrape::try_from(query).unwrap_err();

                assert!(
                    matches!(&error, ParseScrapeQueryError::MissingParam { param_name } if param_name == "info_hash"),
                    "expected a missing info_hash error, got {error:?}"
                );
            }

            /// A scrape asks for several swarms by repeating `info_hash`
            /// (BEP 48); the refusal of a repeated announce param does not
            /// apply to it.
            mod and_info_hash_is_repeated {

                use torrust_info_hash::InfoHash;

                use crate::v1::query::Query;
                use crate::v1::requests::scrape::Scrape;

                const HASH_1: &str = "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0";
                const HASH_2: &str = "%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA";

                fn info_hashes_of(raw_query: &str) -> Vec<InfoHash> {
                    Scrape::try_from(raw_query.parse::<Query>().unwrap()).unwrap().info_hashes
                }

                #[test]
                fn it_should_return_every_different_info_hash_in_request_order() {
                    let info_hashes = info_hashes_of(&format!("info_hash={HASH_1}&info_hash={HASH_2}"));

                    assert_eq!(
                        info_hashes,
                        vec![
                            "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0".parse::<InfoHash>().unwrap(),
                            InfoHash([0xAA; 20]),
                        ]
                    );
                }

                #[test]
                fn it_should_keep_identical_info_hashes_as_they_are_asked() {
                    let info_hashes = info_hashes_of(&format!("info_hash={HASH_1}&info_hash={HASH_1}"));

                    assert_eq!(
                        info_hashes,
                        vec![
                            "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0".parse::<InfoHash>().unwrap(),
                            "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0".parse::<InfoHash>().unwrap(),
                        ]
                    );
                }

                #[test]
                fn it_should_ignore_an_unknown_param_that_is_repeated() {
                    let info_hashes = info_hashes_of(&format!("info_hash={HASH_1}&foo=1&foo=2"));

                    assert_eq!(
                        info_hashes,
                        vec!["3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0".parse::<InfoHash>().unwrap()]
                    );
                }
            }

            #[test]
            fn it_should_fail_if_the_info_hash_param_does_not_decode_to_20_bytes() {
                let query = "info_hash=INVALID_INFO_HASH_VALUE".parse::<Query>().unwrap();

                let error = Scrape::try_from(query).unwrap_err();

                assert!(
                    matches!(
                        &error,
                        ParseScrapeQueryError::InvalidInfoHashParam { param_name, param_value, .. }
                            if param_name == "info_hash" && param_value == "INVALID_INFO_HASH_VALUE"
                    ),
                    "expected an invalid info_hash error with the raw value, got {error:?}"
                );
            }
        }

        /// The text of a rejected scrape query reaches the client as the
        /// `failure reason` of the response, so it must name what failed and
        /// hold no source path (see
        /// `docs/adrs/20261118045443_errors_do_not_record_source_locations.md`).
        mod describing_a_rejected_query {
            use rstest::rstest;

            use crate::test_helpers::assert_names_no_source_path;
            use crate::v1::query::Query;
            use crate::v1::requests::scrape::{ParseScrapeQueryError, Scrape};
            use crate::v1::responses;

            fn rejection_message(raw_query: &str) -> String {
                Scrape::try_from(raw_query.parse::<Query>().unwrap()).unwrap_err().to_string()
            }

            #[test]
            fn it_should_give_a_rejected_scrape_the_failure_reason_of_an_invalid_scrape_request() {
                let error = ParseScrapeQueryError::MissingParams;

                let response = responses::error::Error::from(error);

                assert_eq!(
                    response.failure_reason,
                    "Invalid scrape request: missing query params for scrape request: the URL has no query string"
                );
            }

            /// Each value has a line break and is longer than the 64 characters a reply may repeat.
            #[rstest]
            #[case::a_wrong_length(
                format!("\n{}", "v".repeat(100)),
                format!("invalid param value \\n{}... for info_hash: it must percent-decode to exactly 20 bytes", "v".repeat(63))
            )]
            #[case::a_malformed_percent_escape(
                format!("%zz\n{}", "v".repeat(100)),
                format!("invalid param value %zz\\n{}... for info_hash: a '%' must be followed by two hexadecimal digits", "v".repeat(60))
            )]
            fn it_should_cut_and_escape_the_info_hash_that_a_message_repeats(#[case] value: String, #[case] expected: String) {
                let message = rejection_message(&format!("info_hash={value}"));

                assert_eq!(message, expected);
            }

            #[test]
            fn it_should_name_the_missing_info_hash_param_and_no_source_path() {
                let message = rejection_message("another_param=NOT_RELEVANT");

                assert_names_no_source_path(&message);
                assert_eq!(message, "missing param info_hash");
            }

            #[test]
            fn it_should_name_a_short_info_hash_and_the_expected_length_and_no_source_path() {
                let message = rejection_message("info_hash=0123456789");

                assert_names_no_source_path(&message);
                assert_eq!(
                    message,
                    "invalid param value 0123456789 for info_hash: it must percent-decode to exactly 20 bytes"
                );
            }

            #[test]
            fn it_should_name_a_malformed_percent_escape_in_the_info_hash_and_echo_the_value_and_no_source_path() {
                let message = rejection_message("info_hash=%zzaaaaaaaaaaaaaaaaa");

                assert_names_no_source_path(&message);
                assert_eq!(
                    message,
                    "invalid param value %zzaaaaaaaaaaaaaaaaa for info_hash: a '%' must be followed by two hexadecimal digits"
                );
            }
        }

        /// HTTP keeps the first 100 `info_hash` params, an abuse-mitigation
        /// policy value with no transport reason (unlike UDP's 74). Counts are
        /// literals so that changing the limit fails here; see
        /// `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`.
        mod limiting_the_number_of_info_hashes {

            use torrust_info_hash::InfoHash;

            use crate::v1::query::Query;
            use crate::v1::requests::scrape::{ParseScrapeQueryError, Scrape};
            use crate::v1::requests::scrape_builder;

            fn distinct_info_hashes(count: u16) -> Vec<InfoHash> {
                (0..count)
                    .map(|index| {
                        let mut bytes = [0u8; 20];
                        bytes[..2].copy_from_slice(&index.to_be_bytes());
                        InfoHash(bytes)
                    })
                    .collect()
            }

            fn raw_query_for(info_hashes: &[InfoHash]) -> String {
                scrape_builder::Query {
                    info_hash: info_hashes.to_vec(),
                }
                .to_string()
            }

            fn parse_scrape(raw_query: &str) -> Result<Scrape, ParseScrapeQueryError> {
                Scrape::try_from(raw_query.parse::<Query>().unwrap())
            }

            #[test]
            fn it_should_keep_all_100_info_hashes_when_the_request_has_exactly_100() {
                // Arrange
                let info_hashes = distinct_info_hashes(100);

                // Act
                let scrape_request = parse_scrape(&raw_query_for(&info_hashes)).unwrap();

                // Assert
                assert_eq!(scrape_request.info_hashes, info_hashes);
            }

            #[test]
            fn it_should_keep_only_the_first_100_info_hashes_in_request_order_when_the_request_has_101() {
                // Arrange
                let info_hashes = distinct_info_hashes(101);

                // Act
                let scrape_request = parse_scrape(&raw_query_for(&info_hashes)).unwrap();

                // Assert
                assert_eq!(scrape_request.info_hashes, info_hashes[..100]);
            }

            #[test]
            fn it_should_ignore_an_invalid_info_hash_after_the_first_100_without_validating_it() {
                // Arrange
                let info_hashes = distinct_info_hashes(100);
                let raw_query = format!("{}&info_hash=INVALID_INFO_HASH_VALUE", raw_query_for(&info_hashes));

                // Act
                let scrape_request = parse_scrape(&raw_query).unwrap();

                // Assert
                assert_eq!(scrape_request.info_hashes, info_hashes);
            }

            #[test]
            fn it_should_not_report_a_truncation_when_the_request_has_exactly_100_info_hashes() {
                // Arrange
                let raw_query = raw_query_for(&distinct_info_hashes(100));

                // Act
                let scrape_request = parse_scrape(&raw_query).unwrap();

                // Assert
                assert!(!scrape_request.truncated);
            }

            #[test]
            fn it_should_report_a_truncation_when_the_request_has_101_info_hashes() {
                // Arrange
                let raw_query = raw_query_for(&distinct_info_hashes(101));

                // Act
                let scrape_request = parse_scrape(&raw_query).unwrap();

                // Assert
                assert!(scrape_request.truncated);
            }

            #[test]
            fn it_should_report_a_truncation_when_the_101st_info_hash_is_invalid() {
                // Arrange
                let raw_query = format!(
                    "{}&info_hash=INVALID_INFO_HASH_VALUE",
                    raw_query_for(&distinct_info_hashes(100))
                );

                // Act
                let scrape_request = parse_scrape(&raw_query).unwrap();

                // Assert
                assert!(scrape_request.truncated);
            }

            #[test]
            fn it_should_still_fail_for_an_invalid_info_hash_within_the_first_100() {
                // Arrange
                let raw_query = format!(
                    "info_hash=INVALID_INFO_HASH_VALUE&{}",
                    raw_query_for(&distinct_info_hashes(100))
                );

                // Act
                let result = parse_scrape(&raw_query);

                // Assert
                assert!(
                    matches!(result, Err(ParseScrapeQueryError::InvalidInfoHashParam { .. })),
                    "expected an invalid info_hash error, got {result:?}"
                );
            }

            #[test]
            fn it_should_fail_for_a_malformed_percent_escape_within_the_first_100() {
                // Arrange
                let raw_query = format!("info_hash=%zzaaaaaaaaaaaaaaaaa&{}", raw_query_for(&distinct_info_hashes(99)));

                // Act
                let result = parse_scrape(&raw_query);

                // Assert
                assert!(
                    matches!(result, Err(ParseScrapeQueryError::MalformedPercentEncoding { .. })),
                    "a malformed percent escape in the first of 100 info_hashes must be rejected, got {result:?}"
                );
            }

            #[test]
            fn it_should_ignore_a_malformed_percent_escape_after_the_first_100_without_validating_it() {
                // Arrange
                let info_hashes = distinct_info_hashes(100);
                let raw_query = format!("{}&info_hash=%zzaaaaaaaaaaaaaaaaa", raw_query_for(&info_hashes));

                // Act
                let scrape_request = parse_scrape(&raw_query).unwrap();

                // Assert
                assert_eq!(scrape_request.info_hashes, info_hashes);
            }

            #[test]
            fn it_should_count_repeated_info_hashes_toward_the_limit_of_100() {
                // Arrange
                let distinct = distinct_info_hashes(100);
                let info_hashes_with_first_repeated: Vec<InfoHash> =
                    std::iter::once(distinct[0]).chain(distinct.iter().copied()).collect();

                // Act
                let scrape_request = parse_scrape(&raw_query_for(&info_hashes_with_first_repeated)).unwrap();

                // Assert
                assert_eq!(scrape_request.info_hashes, info_hashes_with_first_repeated[..100]);
            }
        }
    }
}
