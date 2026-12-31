//! The log of a request to the REST API holds no peer key and no admin token.
//!
//! A key is a path segment (`/api/v1/key/<key>`). The server does not accept the token in the
//! query, but an old client can still send it there (`?token=<token>`), alone or next to the
//! header. So the URI the server logs for every request, in the `request` event and in the span
//! around it, must not show either, whether the request is served or refused. The test binary
//! installs a subscriber that captures every level, which only one binary can do.
use secrecy::ExposeSecret;
use torrust_tracker_axum_rest_api_server::testing::environment::Started;
use torrust_tracker_test_helpers::{configuration, logging};

#[tokio::test]
async fn it_should_not_log_a_key_or_an_admin_token_that_the_uri_of_a_request_holds() {
    // Arrange
    logging::setup_capturing_every_level();
    let env = Started::new(&configuration::ephemeral().into()).await;
    let connection_info = env.get_connection_info();
    let admin_token = connection_info
        .api_token
        .as_ref()
        .expect("the test environment has an admin token")
        .expose_secret()
        .to_string();
    let base = format!("{}api/v1", connection_info.origin);
    let a_key = "TestPeerKeyLoggedByDelete0000001";
    let a_key_of_the_wrong_length = "ShortLoggedKey01";
    let a_key_posted_where_the_seconds_go = "TestPeerKeyPostedByMistake000001";
    let client = reqwest::Client::new();

    // Act
    // Served: the header authenticates the request, and the server ignores the token in the query.
    let served = client
        .get(format!("{base}/stats?token={admin_token}"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    client
        .delete(format!("{base}/key/{a_key}?token={admin_token}"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    // Refused: the token is only in the query, so the request stops in the authentication middleware.
    let refused = client
        .get(format!("{base}/torrents?token={admin_token}"))
        .send()
        .await
        .unwrap();
    client
        .delete(format!("{base}/key/{a_key_of_the_wrong_length}"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    client
        .post(format!("{base}/key/{a_key_posted_where_the_seconds_go}"))
        .bearer_auth(&admin_token)
        .send()
        .await
        .unwrap();
    env.stop().await;

    // Assert
    assert!(
        served.status().is_success(),
        "the request with the header should be served, got {}",
        served.status()
    );
    assert!(
        !refused.status().is_success(),
        "the request with the token only in the query should be refused, got {}",
        refused.status()
    );
    let logs = logging::captured_logs();
    assert!(!logs.contains(&admin_token), "the log holds the test admin token");
    for key in [a_key, a_key_of_the_wrong_length, a_key_posted_where_the_seconds_go] {
        assert!(
            !logs.contains(key),
            "the log holds a test peer key of {} characters",
            key.len()
        );
    }
    for redacted_uri in ["uri=/api/v1/stats?token=***", "uri=/api/v1/torrents?token=***"] {
        assert!(
            logs.contains(redacted_uri),
            "a request should be logged with the redacted URI `{redacted_uri}`, got none in: {logs}"
        );
    }
}
