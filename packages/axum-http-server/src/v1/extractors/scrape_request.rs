//! Axum [`extractor`](axum::extract) for the [`Scrape`]
//! request.
//!
//! It parses the query parameters returning an [`Scrape`]
//! request.
//!
//! Refer to [`Scrape`](torrust_tracker_http_protocol::v1::requests::scrape)  for more
//! information about the returned structure.
//!
//! It returns a bencoded [`Error`](torrust_tracker_http_protocol::v1::responses::error)
//! response with HTTP status `200 OK` if the query parameters are missing or invalid.
//!
//! **Sample scrape request**
//!
//! <http://0.0.0.0:7070/scrape?info_hash=%81%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00>
//!
//! **Sample error response**
//!
//! Missing query params for scrape request: <http://0.0.0.0:7070/scrape>
//!
//! ```text
//! d14:failure reason92:Invalid scrape request: missing query params for scrape request: the URL has no query stringe
//! ```
//!
//! Invalid query params for scrape request: <http://0.0.0.0:7070/scrape?info_hash=invalid>
//!
//! ```text
//! d14:failure reason109:Invalid scrape request: invalid param value invalid for info_hash: it must percent-decode to exactly 20 bytese
//! ```
// cspell:ignore bytese stringe
use std::future::Future;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use futures::FutureExt;
use hyper::StatusCode;
use torrust_tracker_http_protocol::v1::query::Query;
use torrust_tracker_http_protocol::v1::requests::scrape::{ParseScrapeQueryError, Scrape};
use torrust_tracker_http_protocol::v1::responses;

/// Extractor for the [`Scrape`]
/// request.
pub struct ExtractRequest(pub Scrape);

impl<S> FromRequestParts<S> for ExtractRequest
where
    S: Send + Sync,
{
    type Rejection = Response;

    fn from_request_parts(parts: &mut Parts, _state: &S) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        async {
            match extract_scrape_from(parts.uri.query()) {
                Ok(scrape_request) => Ok(Self(scrape_request)),
                Err(error) => Err((StatusCode::OK, error.write()).into_response()),
            }
        }
        .boxed()
    }
}

fn extract_scrape_from(maybe_raw_query: Option<&str>) -> Result<Scrape, responses::error::Error> {
    if maybe_raw_query.is_none() {
        return Err(responses::error::Error::from(ParseScrapeQueryError::MissingParams));
    }

    let query = maybe_raw_query.unwrap().parse::<Query>();

    if let Err(error) = query {
        return Err(responses::error::Error::from(error));
    }

    let scrape_request = Scrape::try_from(query.unwrap());

    if let Err(error) = scrape_request {
        return Err(responses::error::Error::from(error));
    }

    Ok(scrape_request.unwrap())
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use torrust_info_hash::InfoHash;
    use torrust_tracker_http_protocol::v1::requests::scrape::Scrape;
    use torrust_tracker_http_protocol::v1::responses::error::Error;
    use torrust_tracker_test_helpers::assertions::assert_names_no_source_path;

    use super::extract_scrape_from;

    struct TestInfoHash {
        pub bencoded: String,
        pub value: InfoHash,
    }

    fn test_info_hash() -> TestInfoHash {
        TestInfoHash {
            bencoded: "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0".to_owned(),
            value: InfoHash::from_str("3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0").unwrap(), // DevSkim: ignore DS173237
        }
    }

    fn assert_error_response(error: &Error, error_message: &str) {
        assert!(
            error.failure_reason.contains(error_message),
            "Error response does not contain message: '{error_message}'. Error: {error:?}"
        );
    }

    #[test]
    fn it_should_extract_the_scrape_request_from_the_url_query_params() {
        let info_hash = test_info_hash();

        let raw_query = format!("info_hash={}", info_hash.bencoded);

        let scrape = extract_scrape_from(Some(&raw_query)).unwrap();

        assert_eq!(
            scrape,
            Scrape {
                info_hashes: vec![info_hash.value],
                truncated: false,
            }
        );
    }

    #[test]
    fn it_should_extract_the_scrape_request_from_the_url_query_params_with_more_than_one_info_hash() {
        let info_hash = test_info_hash();

        let raw_query = format!("info_hash={}&info_hash={}", info_hash.bencoded, info_hash.bencoded);

        let scrape = extract_scrape_from(Some(&raw_query)).unwrap();

        assert_eq!(
            scrape,
            Scrape {
                info_hashes: vec![info_hash.value, info_hash.value],
                truncated: false,
            }
        );
    }

    #[test]
    fn it_should_reject_a_request_without_query_params() {
        let response = extract_scrape_from(None).unwrap_err();

        assert_error_response(&response, "Invalid scrape request: missing query params for scrape request");
    }

    #[test]
    fn it_should_say_that_a_request_without_query_params_has_no_query_string_and_name_no_source_path() {
        let response = extract_scrape_from(None).unwrap_err();

        assert_names_no_source_path(&response.failure_reason);
        assert_eq!(
            response.failure_reason,
            "Invalid scrape request: \
             missing query params for scrape request: the URL has no query string"
        );
    }

    #[test]
    fn it_should_reject_a_request_with_a_query_that_cannot_be_parsed() {
        let invalid_query = "param1=value1=value2";
        let response = extract_scrape_from(Some(invalid_query)).unwrap_err();

        assert_error_response(&response, "Invalid request");
    }

    #[test]
    fn it_should_reject_a_request_with_a_query_that_cannot_be_parsed_into_a_scrape_request() {
        let response = extract_scrape_from(Some("param1=value1")).unwrap_err();

        assert_error_response(&response, "Invalid scrape request");
    }

    /// The limit of 100 `info_hash` params applies to decoding and validating
    /// the info hashes. The syntax of the query is checked for the whole
    /// query, before the limit. Counts are literals so that changing the limit
    /// fails here; see the "Register of policy limits" in
    /// `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`.
    mod with_more_info_hashes_than_the_limit {
        use super::{extract_scrape_from, test_info_hash};

        fn raw_query_with_valid_info_hashes(count: usize) -> String {
            vec![format!("info_hash={}", test_info_hash().bencoded); count].join("&")
        }

        #[test]
        fn it_should_extract_the_first_100_info_hashes_and_report_the_truncation_when_the_request_has_101() {
            // Arrange
            let raw_query = raw_query_with_valid_info_hashes(101);

            // Act
            let scrape = extract_scrape_from(Some(&raw_query)).unwrap();

            // Assert
            assert_eq!(scrape.info_hashes.len(), 100);
            assert!(scrape.truncated);
        }

        #[test]
        fn it_should_not_report_a_truncation_when_the_request_has_exactly_100() {
            // Arrange
            let raw_query = raw_query_with_valid_info_hashes(100);

            // Act
            let scrape = extract_scrape_from(Some(&raw_query)).unwrap();

            // Assert
            assert_eq!(scrape.info_hashes.len(), 100);
            assert!(!scrape.truncated);
        }

        #[test]
        fn it_should_reject_a_query_param_that_is_not_a_name_value_pair_after_the_first_100_info_hashes() {
            // Arrange
            let raw_query = format!("{}&info_hash=a=b", raw_query_with_valid_info_hashes(100));

            // Act
            let response = extract_scrape_from(Some(&raw_query)).unwrap_err();

            // Assert
            assert_eq!(
                response.failure_reason,
                "Invalid request: malformed query param info_hash=a=b"
            );
        }
    }
}
