use std::panic::Location;

use reqwest::Response;
use torrust_tracker_http_protocol::v1::responses::announce::deserialization::{
    DeserializedCompact, DeserializedCompactParsed, DeserializedNormal,
};
use torrust_tracker_http_protocol::v1::responses::error::Error;
use torrust_tracker_http_protocol::v1::responses::scrape::deserialization;

pub fn assert_bencoded_error(response_text: &String, expected_failure_reason: &str, location: &'static Location<'static>) {
    let error_failure_reason = serde_bencode::from_str::<Error>(response_text)
    .unwrap_or_else(|_| panic!(
                "response body should be a valid bencoded string for the '{expected_failure_reason}' error, got \"{response_text}\""
    )
        )
        .failure_reason;

    assert!(
        error_failure_reason.contains(expected_failure_reason),
        r#":
  response: `"{error_failure_reason}"`
  does not contain: `"{expected_failure_reason}"`, {location}"#
    );
}

/// Returns the `failure reason` of a bencoded error response, after checking
/// that the response uses HTTP 200 as the tracker protocol requires.
pub async fn failure_reason_of(response: Response) -> String {
    assert_eq!(response.status(), 200);

    let response_text = response.text().await.unwrap();

    serde_bencode::from_str::<Error>(&response_text)
        .unwrap_or_else(|_| panic!("response body should be a valid bencoded error, got \"{response_text}\""))
        .failure_reason
}

#[allow(dead_code)]
pub async fn assert_empty_announce_response(response: Response) {
    assert_eq!(response.status(), 200);
    let announce_response: DeserializedNormal = serde_bencode::from_str(&response.text().await.unwrap()).unwrap();
    assert_eq!(announce_response.peers, Vec::new());
}

pub async fn assert_announce_response(response: Response, expected_announce_response: &DeserializedNormal) {
    assert_eq!(response.status(), 200);

    let body = response.bytes().await.unwrap();

    let announce_response: DeserializedNormal = serde_bencode::from_bytes(&body)
        .unwrap_or_else(|_| panic!("response body should be a valid announce response, got \"{body:#?}\""));

    assert_eq!(announce_response, *expected_announce_response);
}

pub async fn assert_compact_announce_response(response: Response, expected_response: &DeserializedCompactParsed) {
    assert_eq!(response.status(), 200);

    let bytes = response.bytes().await.unwrap();

    let compact_announce = DeserializedCompact::from_bytes(&bytes)
        .unwrap_or_else(|_| panic!("response body should be a valid compact announce response, got \"{bytes:?}\""));

    let actual_response = DeserializedCompactParsed::try_from(compact_announce)
        .unwrap_or_else(|error| panic!("compact announce response should decode its peers: {error}"));

    assert_eq!(actual_response, *expected_response);
}

/// Sample bencoded scrape response as byte array:
///
/// ```text
/// b"d5:filesd20:\x9c8B\"\x13\xe3\x0b\xff!+0\xc3`\xd2o\x9a\x02\x13d\"d8:completei1e10:downloadedi0e10:incompletei0eeee"
/// ```
pub async fn assert_scrape_response(response: Response, expected_response: &deserialization::Response) {
    assert_eq!(response.status(), 200);

    let scrape_response = deserialization::Response::try_from_bencoded(&response.bytes().await.unwrap()).unwrap();

    assert_eq!(scrape_response, *expected_response);
}

pub async fn assert_is_announce_response(response: Response) {
    assert_eq!(response.status(), 200);
    let bytes = response.bytes().await.unwrap();
    if serde_bencode::from_bytes::<DeserializedNormal>(&bytes).is_err() {
        let _compact_response: DeserializedCompact = serde_bencode::from_bytes(&bytes)
            .unwrap_or_else(|_| panic!("response body should be a valid announce response, got {bytes:02x?}"));
    }
}

// Error responses

// Specific errors for announce request

pub async fn assert_missing_query_params_for_announce_request_error_response(response: Response) {
    assert_eq!(response.status(), 200);

    assert_bencoded_error(
        &response.text().await.unwrap(),
        "missing query params for announce request",
        Location::caller(),
    );
}

pub async fn assert_bad_announce_request_error_response(response: Response, failure: &str) {
    assert_failure_reason_contains(response, &format!("Invalid announce request: {failure}")).await;
}

/// Checks that the request was refused as unparsable: the `failure reason` starts with the prefix of an
/// announce query, a scrape query or a malformed query string.
pub async fn assert_invalid_request_error_response(response: Response) {
    assert_eq!(response.status(), 200);

    let failure_reason = failure_reason_of(response).await;
    assert!(
        ["Invalid announce request: ", "Invalid scrape request: ", "Invalid request: "]
            .iter()
            .any(|prefix| failure_reason.starts_with(prefix)),
        "expected an unparsable-request refusal, got: {failure_reason}"
    );
}

/// Checks the status and that the `failure reason` holds `expected_failure_reason`.
pub async fn assert_failure_reason_contains(response: Response, expected_failure_reason: &str) {
    assert_eq!(response.status(), 200);

    assert_bencoded_error(&response.text().await.unwrap(), expected_failure_reason, Location::caller());
}

// Specific errors for scrape request

pub async fn assert_missing_query_params_for_scrape_request_error_response(response: Response) {
    assert_eq!(response.status(), 200);

    assert_bencoded_error(
        &response.text().await.unwrap(),
        "missing query params for scrape request",
        Location::caller(),
    );
}

// Other errors

pub async fn assert_torrent_not_in_whitelist_error_response(response: Response) {
    assert_eq!(response.status(), 200);

    assert_bencoded_error(&response.text().await.unwrap(), "is not whitelisted", Location::caller());
}

pub async fn assert_could_not_find_remote_address_on_x_forwarded_for_header_error_response(response: Response) {
    assert_eq!(response.status(), 200);

    assert_bencoded_error(
        &response.text().await.unwrap(),
        "missing or invalid right-most IP in the X-Forwarded-For header",
        Location::caller(),
    );
}

pub async fn assert_cannot_parse_query_param_error_response(response: Response, failure: &str) {
    assert_cannot_parse_query_params_error_response(response, &format!(": {failure}")).await;
}

pub async fn assert_cannot_parse_query_params_error_response(response: Response, failure: &str) {
    assert_eq!(response.status(), 200);

    assert_bencoded_error(
        &response.text().await.unwrap(),
        &format!("Invalid request{failure}"),
        Location::caller(),
    );
}

pub async fn assert_authentication_error_response(response: Response) {
    // Every refusal of the key check names the authentication key: missing, invalid, not registered or expired.
    // `failure_reason_of` also checks the status and that the body is a bencoded error, so a plain-text reply cannot pass.
    let failure_reason = failure_reason_of(response).await;
    assert!(
        failure_reason.to_lowercase().contains("authentication key"),
        "expected an authentication key refusal, got: {failure_reason}"
    );
}

pub async fn assert_tracker_core_authentication_error_response(response: Response) {
    assert_authentication_error_response(response).await;
}
