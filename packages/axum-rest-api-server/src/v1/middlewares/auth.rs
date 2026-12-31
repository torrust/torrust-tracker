//! Authentication middleware for the API.
//!
//! It uses a "token" to authenticate the user. The token must be one of the
//! `access_tokens` in the tracker [HTTP API configuration](torrust_tracker_configuration::v3_0_0::tracker_api::HttpApi).
//!
//! The only way to provide the token is a `Bearer` token in the `Authorization` header.
//!
//! skill-link: use-rest-api
//!
//! ```console
//! curl -H "Authorization: Bearer MyAccessToken" http://<host>:<port>/api/v1/<context>
//! ```
//!
//! The server does not accept the token in the URL (`?token=<token>`): a URL, with its query, is
//! written to proxy, browser and server logs. A request with a `token` query parameter and no
//! `Authorization` header is refused with a text that says to send the header. The server only
//! looks for the name of the parameter, so it can tell an old client what to change, and never
//! compares its value. A request with a valid header is served and the parameter is ignored.
//!
//! The token must be one of the `access_tokens` in the tracker
//! [HTTP API configuration](torrust_tracker_configuration::v3_0_0::tracker_api::HttpApi).
//!
//! The configuration file `tracker.toml` contains a list of tokens:
//!
//! ```toml
//! [http_api.access_tokens]
//! admin = "MyAccessToken"
//! ```
//!
//! All the tokens have the same permissions, so it is not possible to have
//! different permissions for different tokens. The label is only used to
//! identify the token.
//!
//! NOTICE: The token is not encrypted, so it is recommended to use HTTPS to
//! protect the token from being intercepted.
//!
//! NOTICE: An `Authorization` header that is not readable text (not visible ASCII) is rejected
//! like any other invalid header, not treated as absent.
use std::sync::Arc;

use axum::extract::{self};
use axum::http::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use secrecy::ExposeSecret;
use subtle::{Choice, ConstantTimeEq};
use torrust_tracker_configuration::v3_0_0::tracker_api::AccessTokens;
use url::form_urlencoded;

use crate::v1::responses::unhandled_rejection_response;

pub const AUTH_BEARER_TOKEN_HEADER_PREFIX: &str = "Bearer";

/// Name of the query parameter that the server does not accept the token in.
const TOKEN_QUERY_PARAMETER: &str = "token";

#[derive(Clone, Debug)]
pub struct State {
    pub access_tokens: Arc<AccessTokens>,
}

/// Middleware for authentication.
///
/// The token must be one of the tokens in the tracker [HTTP API configuration](torrust_tracker_configuration::v3_0_0::tracker_api::HttpApi).
pub async fn auth(extract::State(state): extract::State<State>, request: Request<axum::body::Body>, next: Next) -> Response {
    let token = match extract_bearer_token_from_header(&request) {
        Ok(Some(token)) => token,
        Ok(None) if has_token_query_parameter(&request) => return AuthError::TokenInQueryNotAccepted.into_response(),
        Ok(None) => return AuthError::Unauthorized.into_response(),
        Err(err) => return err.into_response(),
    };

    if !authenticate(&token, &state.access_tokens) {
        return AuthError::TokenNotValid.into_response();
    }

    next.run(request).await
}

fn extract_bearer_token_from_header(request: &Request<axum::body::Body>) -> Result<Option<String>, AuthError> {
    let headers = request.headers();

    let Some(header_value) = headers.get(axum::http::header::AUTHORIZATION) else {
        return Ok(None);
    };

    // A value that is not visible ASCII is a malformed header, not an absent one: the reply must say that the
    // header is wrong, not that it is missing.
    let header_value = header_value.to_str().map_err(|_| AuthError::UnknownTokenProvided)?;

    if header_value == AUTH_BEARER_TOKEN_HEADER_PREFIX {
        // Empty token
        return Ok(Some(String::new()));
    }

    if !header_value.starts_with(&format!("{AUTH_BEARER_TOKEN_HEADER_PREFIX} ")) {
        // Invalid token type. Missing "Bearer" prefix.
        return Err(AuthError::UnknownTokenProvided);
    }

    Ok(header_value
        .strip_prefix(&format!("{AUTH_BEARER_TOKEN_HEADER_PREFIX} "))
        .map(std::string::ToString::to_string))
}

// cspell:ignore oken
/// Whether the query of the request has a parameter named `token`.
///
/// Names are decoded before they are compared, so `%74oken` is `token`, as when a handler reads the
/// query. No value is compared with anything: the server does not accept a token in the query.
fn has_token_query_parameter(request: &Request<axum::body::Body>) -> bool {
    request
        .uri()
        .query()
        .is_some_and(|query| form_urlencoded::parse(query.as_bytes()).any(|(name, _value)| name == TOKEN_QUERY_PARAMETER))
}

enum AuthError {
    /// Missing token for authentication.
    Unauthorized,

    /// No `Authorization` header, but the query has a `token` parameter.
    TokenInQueryNotAccepted,

    /// Token was provided but it is not valid.
    TokenNotValid,

    /// Token was provided but it is not in a format that the server can't understands.
    UnknownTokenProvided,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        match self {
            Self::Unauthorized => unauthorized_response(),
            Self::TokenInQueryNotAccepted => token_in_query_not_accepted_response(),
            Self::TokenNotValid => token_not_valid_response(),
            Self::UnknownTokenProvided => unknown_auth_data_provided_response(),
        }
    }
}

/// Checks a supplied token against every configured token without content-dependent early exits.
///
/// Do not simplify this to `==` or `Iterator::any`: both can stop early and make comparison
/// work depend on matching token content. `Choice` keeps all comparison results until every
/// configured token has been checked.
///
/// Security record: `docs/security/analysis/reports/2026-09-04_rest-api-token-timing.md`.
fn authenticate(token: &str, tokens: &AccessTokens) -> bool {
    let token = token.as_bytes();

    let authentication_result = tokens.values().fold(Choice::from(0), |result, configured_token| {
        result | configured_token.expose_secret().as_bytes().ct_eq(token)
    });

    bool::from(authentication_result)
}

/// `500` error response returned when the token is missing.
#[must_use]
pub fn unauthorized_response() -> Response {
    unhandled_rejection_response("unauthorized: send the header Authorization: Bearer <token>".to_string())
}

/// `500` error response when the request has no `Authorization` header and its query has a `token` parameter.
#[must_use]
pub fn token_in_query_not_accepted_response() -> Response {
    unhandled_rejection_response(
        "unauthorized: the token query parameter is not accepted, send the header Authorization: Bearer <token>".to_string(),
    )
}

/// `500` error response when the provided token is not valid.
#[must_use]
pub fn token_not_valid_response() -> Response {
    unhandled_rejection_response("unauthorized: the token is not valid".to_string())
}

/// `500` error response when the provided token type is not valid.
///
/// The client has provided authentication information that the server does not
/// understand.
#[must_use]
pub fn unknown_auth_data_provided_response() -> Response {
    unhandled_rejection_response("unauthorized: the Authorization header must be Bearer <token>".to_string())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use axum::body::Body;
    use axum::http::header::AUTHORIZATION;
    use axum::http::{HeaderValue, Request, StatusCode};
    use axum::routing::get;
    use axum::{Router, middleware};
    use rstest::rstest;
    use secrecy::SecretString;
    use torrust_tracker_configuration::v3_0_0::tracker_api::AccessTokens;
    use tower::ServiceExt;

    use super::{State, auth, authenticate};
    use crate::test_support::{Observed, observed};

    const FIRST_TOKEN: &str = "api-token-12345";
    const SECOND_TOKEN: &str = "other-token-678";

    /// What a client sees after the request crossed the authentication middleware, and whether the
    /// handler behind it ran.
    #[derive(Debug, PartialEq, Eq)]
    struct Sent {
        response: Observed,
        handler_ran: bool,
    }

    fn access_tokens() -> AccessTokens {
        AccessTokens::from([
            ("first".to_string(), SecretString::from(FIRST_TOKEN)),
            ("second".to_string(), SecretString::from(SECOND_TOKEN)),
        ])
    }

    fn request(authorization: Option<&str>, uri: &str) -> Request<Body> {
        let authorization = authorization.map(|value| HeaderValue::from_str(value).expect("the test header value is valid"));

        request_with_header(authorization, uri)
    }

    fn request_with_header(authorization: Option<HeaderValue>, uri: &str) -> Request<Body> {
        let mut request = Request::builder().uri(uri);
        if let Some(authorization) = authorization {
            request = request.header(AUTHORIZATION, authorization);
        }
        request.body(Body::empty()).expect("the request is well formed")
    }

    async fn send(request: Request<Body>) -> Sent {
        let handler_ran = Arc::new(AtomicBool::new(false));
        let handler_ran_by_handler = handler_ran.clone();
        let state = State {
            access_tokens: Arc::new(access_tokens()),
        };
        let app = Router::new()
            .route(
                "/",
                get(move || async move {
                    handler_ran_by_handler.store(true, Ordering::SeqCst);
                    "handler ran"
                }),
            )
            .layer(middleware::from_fn_with_state(state, auth));

        let response = app.oneshot(request).await.expect("the router never fails");

        Sent {
            response: observed(response).await,
            handler_ran: handler_ran.load(Ordering::SeqCst),
        }
    }

    #[rstest]
    #[case::the_token_in_the_header(Some("Bearer api-token-12345"), "/")]
    #[case::the_other_configured_token_in_the_header(Some("Bearer other-token-678"), "/")]
    #[case::a_valid_header_and_the_same_token_in_the_query(Some("Bearer api-token-12345"), "/?token=api-token-12345")]
    #[case::a_valid_header_and_an_invalid_query_token(Some("Bearer api-token-12345"), "/?token=wrong-token")]
    #[case::a_valid_header_and_a_duplicated_query_token(Some("Bearer api-token-12345"), "/?token=a&token=b")]
    #[tokio::test]
    async fn it_should_let_the_request_reach_the_handler_when_a_configured_token_is_provided(
        #[case] authorization: Option<&str>,
        #[case] uri: &str,
    ) {
        let request = request(authorization, uri);

        let sent = send(request).await;

        assert_eq!(
            sent,
            Sent {
                response: Observed::new(StatusCode::OK, "text/plain; charset=utf-8", "handler ran"),
                handler_ran: true,
            }
        );
    }

    #[rstest]
    #[case::an_invalid_token_in_the_header(Some("Bearer wrong-token"), "/")]
    #[case::an_invalid_header_even_with_a_valid_query_token(Some("Bearer wrong-token"), "/?token=api-token-12345")]
    #[case::the_bearer_scheme_without_a_token(Some("Bearer"), "/")]
    #[case::the_bearer_scheme_followed_by_a_space_and_no_token(Some("Bearer "), "/")]
    #[tokio::test]
    async fn it_should_reject_the_request_as_token_not_valid_when_the_provided_token_is_not_a_configured_one(
        #[case] authorization: Option<&str>,
        #[case] uri: &str,
    ) {
        let request = request(authorization, uri);

        let sent = send(request).await;

        assert_eq!(
            sent,
            Sent {
                response: Observed::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "text/plain; charset=utf-8",
                    r#"Unhandled rejection: Err { reason: "unauthorized: the token is not valid" }"#
                ),
                handler_ran: false,
            }
        );
    }

    #[rstest]
    #[case::another_scheme(Some("Basic api-token-12345"), "/")]
    #[case::a_lower_case_bearer_scheme(Some("bearer api-token-12345"), "/")]
    #[case::the_scheme_glued_to_the_token(Some("Bearer-api-token-12345"), "/")]
    #[case::an_empty_header(Some(""), "/")]
    #[case::another_scheme_even_with_a_valid_query_token(Some("Basic api-token-12345"), "/?token=api-token-12345")]
    #[tokio::test]
    async fn it_should_reject_the_request_as_unknown_token_provided_when_the_header_is_not_a_bearer_credential(
        #[case] authorization: Option<&str>,
        #[case] uri: &str,
    ) {
        let request = request(authorization, uri);

        let sent = send(request).await;

        assert_eq!(
            sent,
            Sent {
                response: Observed::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "text/plain; charset=utf-8",
                    r#"Unhandled rejection: Err { reason: "unauthorized: the Authorization header must be Bearer <token>" }"#
                ),
                handler_ran: false,
            }
        );
    }

    #[tokio::test]
    async fn it_should_reject_an_unreadable_authorization_header_even_with_a_valid_token_query() {
        let unreadable_header = HeaderValue::from_bytes(b"Bearer \xff").expect("the bytes are a valid header value");
        let request = request_with_header(Some(unreadable_header), "/?token=api-token-12345");

        let sent = send(request).await;

        assert_eq!(
            sent,
            Sent {
                response: Observed::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "text/plain; charset=utf-8",
                    r#"Unhandled rejection: Err { reason: "unauthorized: the Authorization header must be Bearer <token>" }"#
                ),
                handler_ran: false,
            }
        );
    }

    #[rstest]
    #[case::a_configured_token("/?token=api-token-12345")]
    #[case::a_token_that_is_not_configured("/?token=wrong-token")]
    #[case::an_empty_value("/?token=")]
    #[case::the_name_without_a_value("/?token")]
    #[case::between_other_parameters("/?format=json&token=api-token-12345&limit=1")]
    #[case::a_percent_encoded_name("/?%74oken=api-token-12345")]
    #[case::a_duplicated_parameter("/?token=api-token-12345&token=api-token-12345")]
    #[tokio::test]
    async fn it_should_refuse_the_token_query_parameter_when_the_request_has_no_authorization_header(#[case] uri: &str) {
        let request = request(None, uri);

        let sent = send(request).await;

        assert_eq!(
            sent,
            Sent {
                response: Observed::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "text/plain; charset=utf-8",
                    r#"Unhandled rejection: Err { reason: "unauthorized: the token query parameter is not accepted, send the header Authorization: Bearer <token>" }"#
                ),
                handler_ran: false,
            }
        );
    }

    #[rstest]
    #[case::no_query("/")]
    #[case::a_query_without_a_token("/?format=json")]
    #[case::a_parameter_whose_name_only_contains_token("/?access_token=api-token-12345")]
    #[case::token_as_the_value_of_another_parameter("/?format=token")]
    #[tokio::test]
    async fn it_should_reject_the_request_as_unauthorized_when_no_token_is_provided(#[case] uri: &str) {
        let request = request(None, uri);

        let sent = send(request).await;

        assert_eq!(
            sent,
            Sent {
                response: Observed::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "text/plain; charset=utf-8",
                    r#"Unhandled rejection: Err { reason: "unauthorized: send the header Authorization: Bearer <token>" }"#
                ),
                handler_ran: false,
            }
        );
    }

    #[rstest]
    #[case::the_first_configured_token(FIRST_TOKEN)]
    #[case::the_second_configured_token(SECOND_TOKEN)]
    fn it_should_authenticate_a_configured_token(#[case] token: &str) {
        let access_tokens = access_tokens();

        assert!(authenticate(token, &access_tokens));
    }

    #[rstest]
    #[case::the_value_shared_by_the_first_and_copy_labels(FIRST_TOKEN, true)]
    #[case::the_value_of_the_other_label(SECOND_TOKEN, true)]
    #[case::a_value_that_no_label_holds("unlisted-token-9", false)]
    fn it_should_match_a_token_against_every_label_when_two_labels_share_a_value(#[case] token: &str, #[case] expected: bool) {
        let access_tokens = AccessTokens::from([
            ("first".to_string(), SecretString::from(FIRST_TOKEN)),
            ("copy".to_string(), SecretString::from(FIRST_TOKEN)),
            ("other".to_string(), SecretString::from(SECOND_TOKEN)),
        ]);

        assert_eq!(authenticate(token, &access_tokens), expected);
    }

    #[rstest]
    #[case::a_different_first_character("xpi-token-12345")]
    #[case::a_different_last_character("api-token-1234x")]
    #[case::a_shorter_token("api-token-1234")]
    #[case::a_longer_token("api-token-123456")]
    #[case::an_empty_token("")]
    fn it_should_not_authenticate_a_token_that_is_not_a_configured_one(#[case] token: &str) {
        let access_tokens = access_tokens();

        assert!(!authenticate(token, &access_tokens));
    }
}
