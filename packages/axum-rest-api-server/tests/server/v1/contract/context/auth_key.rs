use std::time::Duration;

use rstest::rstest;
use serde::Serialize;
use torrust_tracker_axum_rest_api_server::testing::environment::Started;
use torrust_tracker_core::authentication::{Key, PeerKey};
use torrust_tracker_rest_api_client::v1::client::{AddKeyForm, ApiHttpClient, headers_with_request_id};
use torrust_tracker_test_helpers::logging::logs_contains_a_line_with;
use torrust_tracker_test_helpers::{configuration, logging};
use uuid::Uuid;

use crate::server::connection_info::{connection_with_invalid_token, connection_with_no_token};
use crate::server::force_database_error;
use crate::server::v1::asserts::{
    assert_auth_key_utf8, assert_bad_request, assert_disabled_by_configuration, assert_failed_to_add_key,
    assert_failed_to_delete_key, assert_failed_to_reload_keys, assert_invalid_auth_key_get_param,
    assert_invalid_auth_key_post_param, assert_ok, assert_token_not_valid, assert_unauthorized,
    assert_unprocessable_auth_key_duration_param,
};

#[tokio::test]
async fn should_reject_auth_key_requests_when_private_mode_is_disabled_without_database_access() {
    logging::setup();

    let (cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    let env = Started::new(&cfg.into()).await;
    force_database_error(
        &env.container
            .tracker_core_container
            .persistence
            .as_ref()
            .expect("auth key test requires persistence")
            .database_stores
            .schema_migrator,
    )
    .await;

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: None,
                opt_seconds_valid: Some(60),
            },
            None,
        )
        .await
        .unwrap();

    assert_disabled_by_configuration(response, "private").await;

    env.stop().await;
}

#[tokio::test]
async fn should_allow_generating_a_new_random_auth_key() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: None,
                opt_seconds_valid: Some(60),
            },
            Some(headers_with_request_id(request_id)),
        )
        .await
        .unwrap();

    let auth_key_resource = assert_auth_key_utf8(response).await;

    assert!(
        env.container
            .tracker_core_container
            .authentication_service
            .authenticate(&auth_key_resource.key.parse::<Key>().unwrap())
            .await
            .is_ok()
    );

    env.stop().await;
}

#[tokio::test]
async fn should_fail_adding_a_key_that_already_exists_without_echoing_it() {
    // A database server can answer a duplicate with text that holds the key (MySQL does), so the
    // reply must come from the tracker, not from the server.
    logging::setup();
    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;
    let key = "TestPeerKeyAddedTwiceByTheTest01";
    let client = ApiHttpClient::new(env.get_connection_info()).unwrap();
    let form = || AddKeyForm {
        opt_key: Some(key.to_string()),
        opt_seconds_valid: Some(60),
    };
    client.add_auth_key(form(), None).await.unwrap();

    let response = client.add_auth_key(form(), None).await.unwrap();

    assert_eq!(response.status(), 500);
    let body = response.text().await.unwrap();
    assert!(!body.contains(key), "the reply holds the test key");
    assert!(body.contains("already holds this authentication key"), "{body}");

    env.stop().await;
}

#[tokio::test]
async fn should_allow_uploading_a_preexisting_auth_key() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: Some("Xc1L4PbQJSFGlrgSRZl8wxSFAuMa21z5".to_string()),
                opt_seconds_valid: Some(60),
            },
            Some(headers_with_request_id(request_id)),
        )
        .await
        .unwrap();

    let auth_key_resource = assert_auth_key_utf8(response).await;

    assert!(
        env.container
            .tracker_core_container
            .authentication_service
            .authenticate(&auth_key_resource.key.parse::<Key>().unwrap())
            .await
            .is_ok()
    );

    env.stop().await;
}

#[tokio::test]
async fn should_not_allow_generating_a_new_auth_key_for_unauthenticated_users() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(connection_with_invalid_token(env.get_connection_info().origin))
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: None,
                opt_seconds_valid: Some(60),
            },
            Some(headers_with_request_id(request_id)),
        )
        .await
        .unwrap();

    assert_token_not_valid(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(connection_with_no_token(env.get_connection_info().origin))
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: None,
                opt_seconds_valid: Some(60),
            },
            Some(headers_with_request_id(request_id)),
        )
        .await
        .unwrap();

    assert_unauthorized(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_auth_key_cannot_be_generated() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    force_database_error(
        &env.container
            .tracker_core_container
            .persistence
            .as_ref()
            .expect("auth key test requires persistence")
            .database_stores
            .schema_migrator,
    )
    .await;

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: None,
                opt_seconds_valid: Some(60),
            },
            Some(headers_with_request_id(request_id)),
        )
        .await
        .unwrap();

    assert_failed_to_add_key(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    env.stop().await;
}

#[tokio::test]
async fn should_allow_deleting_an_auth_key() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let seconds_valid = 60;
    let auth_key = env
        .container
        .tracker_core_container
        .persistence
        .as_ref()
        .expect("auth key test requires persistence")
        .keys_handler
        .generate_expiring_peer_key(Some(Duration::from_secs(seconds_valid)))
        .await
        .unwrap();

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .delete_auth_key(&auth_key.key.to_string(), Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_ok(response).await;

    env.stop().await;
}

#[tokio::test]
async fn should_fail_generating_a_new_auth_key_when_the_provided_key_is_invalid() {
    #[derive(Serialize, Debug)]
    pub struct InvalidAddKeyForm {
        #[serde(rename = "key")]
        pub opt_key: Option<String>,
        pub seconds_valid: u64,
    }

    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let invalid_keys = [
        // "", it returns 404
        // " ", it returns 404
        ("-1", "expected 32 characters, got 2"),            // Not a string
        ("NotAValidKey", "expected 32 characters, got 12"), // Invalid string
        ("GQEs2ZNcCm9cwEV9dBpcPB5OwNFWFiR", "expected 32 characters, got 31"), // Not a 32-char string
        (
            "%QEs2ZNcCm9cwEV9dBpcPB5OwNFWFiRd",
            "only the characters 0-9, a-z and A-Z are allowed",
        ), // Invalid char.
    ];

    for (invalid_key, expected_reason) in invalid_keys {
        let request_id = Uuid::new_v4();

        let response = ApiHttpClient::new(env.get_connection_info())
            .unwrap()
            .post_form(
                "keys",
                &InvalidAddKeyForm {
                    opt_key: Some(invalid_key.to_string()),
                    seconds_valid: 60,
                },
                Some(headers_with_request_id(request_id)),
            )
            .await
            .unwrap();

        assert_invalid_auth_key_post_param(response, invalid_key, expected_reason).await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_generating_a_new_auth_key_when_the_key_duration_is_invalid() {
    #[derive(Serialize, Debug)]
    pub struct InvalidAddKeyForm {
        #[serde(rename = "key")]
        pub opt_key: Option<String>,
        pub seconds_valid: String,
    }

    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let invalid_key_durations = [
        // "", it returns 404
        // " ", it returns 404
        "-1", "text",
    ];

    for invalid_key_duration in invalid_key_durations {
        let request_id = Uuid::new_v4();

        let response = ApiHttpClient::new(env.get_connection_info())
            .unwrap()
            .post_form(
                "keys",
                &InvalidAddKeyForm {
                    opt_key: None,
                    seconds_valid: invalid_key_duration.to_string(),
                },
                Some(headers_with_request_id(request_id)),
            )
            .await
            .unwrap();

        assert_unprocessable_auth_key_duration_param(response, invalid_key_duration).await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_adding_a_random_auth_key_when_the_key_duration_overflows() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: None,
                opt_seconds_valid: Some(u64::MAX),
            },
            None,
        )
        .await
        .unwrap();

    assert_bad_request(
        response,
        "Invalid URL: invalid auth key duration: 18446744073709551615 seconds is too long",
    )
    .await;

    env.stop().await;
}

/// A lifetime whose expiry has no calendar date: beyond the maximum key expiry.
const SECONDS_BEYOND_THE_MAXIMUM_KEY_EXPIRY: u64 = 10_000_000_000_000;

/// A lifetime that no database column holds (2^63 seconds).
const MORE_SECONDS_THAN_A_SIGNED_64_BIT_INTEGER_HOLDS: u64 = 9_223_372_036_854_775_808;

/// The keys in the tracker's database.
async fn stored_auth_keys(env: &Started) -> Vec<PeerKey> {
    env.container
        .tracker_core_container
        .persistence
        .as_ref()
        .expect("auth key test requires persistence")
        .database_stores
        .auth_key_store
        .load_keys()
        .await
        .unwrap()
}

#[rstest]
#[case::no_calendar_date(SECONDS_BEYOND_THE_MAXIMUM_KEY_EXPIRY)]
#[case::more_than_the_database_holds(MORE_SECONDS_THAN_A_SIGNED_64_BIT_INTEGER_HOLDS)]
#[tokio::test]
async fn should_fail_adding_a_random_auth_key_that_would_expire_after_the_maximum_key_expiry(#[case] seconds_valid: u64) {
    logging::setup();
    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: None,
                opt_seconds_valid: Some(seconds_valid),
            },
            None,
        )
        .await
        .expect("the tracker should answer the request");

    assert_bad_request(
        response,
        &format!("Invalid URL: invalid auth key duration: {seconds_valid} seconds is too long"),
    )
    .await;
    let stored_keys = stored_auth_keys(&env).await;
    assert!(stored_keys.is_empty(), "the database holds a key: {stored_keys:?}");

    env.stop().await;
}

#[rstest]
#[case::no_calendar_date(SECONDS_BEYOND_THE_MAXIMUM_KEY_EXPIRY)]
#[case::more_than_the_database_holds(MORE_SECONDS_THAN_A_SIGNED_64_BIT_INTEGER_HOLDS)]
#[tokio::test]
async fn should_fail_uploading_an_auth_key_that_would_expire_after_the_maximum_key_expiry(#[case] seconds_valid: u64) {
    logging::setup();
    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .add_auth_key(
            AddKeyForm {
                opt_key: Some("TestPeerKeyThatExpiresTooLate001".to_string()),
                opt_seconds_valid: Some(seconds_valid),
            },
            None,
        )
        .await
        .expect("the tracker should answer the request");

    assert_bad_request(
        response,
        &format!("Invalid URL: invalid auth key duration: {seconds_valid} seconds is too long"),
    )
    .await;
    let stored_keys = stored_auth_keys(&env).await;
    assert!(stored_keys.is_empty(), "the database holds a key: {stored_keys:?}");

    env.stop().await;
}

#[tokio::test]
async fn should_fail_deleting_an_auth_key_when_the_key_id_is_invalid() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let invalid_auth_keys = [
        // "", it returns a 404
        // " ", it returns a 404
        ("0", "expected 32 characters, got 1"),
        ("-1", "expected 32 characters, got 2"),
        ("INVALID AUTH KEY ID", "expected 32 characters, got 19"),
        ("IrweYtVuQPGbG9Jzx1DihcPmJGGpVy8", "expected 32 characters, got 31"), // cspell:disable-line
        ("IrweYtVuQPGbG9Jzx1DihcPmJGGpVy8zs", "expected 32 characters, got 33"), // cspell:disable-line
    ];

    for (invalid_auth_key, expected_reason) in &invalid_auth_keys {
        let request_id = Uuid::new_v4();

        let response = ApiHttpClient::new(env.get_connection_info())
            .unwrap()
            .delete_auth_key(invalid_auth_key, Some(headers_with_request_id(request_id)))
            .await
            .unwrap();

        assert_invalid_auth_key_get_param(response, invalid_auth_key, expected_reason).await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_auth_key_cannot_be_deleted() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let seconds_valid = 60;
    let auth_key = env
        .container
        .tracker_core_container
        .persistence
        .as_ref()
        .expect("auth key test requires persistence")
        .keys_handler
        .generate_expiring_peer_key(Some(Duration::from_secs(seconds_valid)))
        .await
        .unwrap();

    force_database_error(
        &env.container
            .tracker_core_container
            .persistence
            .as_ref()
            .expect("auth key test requires persistence")
            .database_stores
            .schema_migrator,
    )
    .await;

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .delete_auth_key(&auth_key.key.to_string(), Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_failed_to_delete_key(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    env.stop().await;
}

#[tokio::test]
async fn should_fail_without_a_source_path_when_the_same_auth_key_is_uploaded_twice() {
    logging::setup();
    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;
    let client = ApiHttpClient::new(env.get_connection_info()).unwrap();
    let upload = || AddKeyForm {
        opt_key: Some("Xc1L4PbQJSFGlrgSRZl8wxSFAuMa21z5".to_string()),
        opt_seconds_valid: Some(60),
    };
    assert_auth_key_utf8(client.add_auth_key(upload(), None).await.unwrap()).await;

    let response = client.add_auth_key(upload(), None).await.unwrap();

    assert_failed_to_add_key(response).await;

    env.stop().await;
}

#[tokio::test]
async fn should_fail_without_a_source_path_when_the_auth_key_to_delete_does_not_exist() {
    logging::setup();
    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .delete_auth_key("Xc1L4PbQJSFGlrgSRZl8wxSFAuMa21z5", None)
        .await
        .unwrap();

    assert_failed_to_delete_key(response).await;

    env.stop().await;
}

#[tokio::test]
async fn should_not_allow_deleting_an_auth_key_for_unauthenticated_users() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let seconds_valid = 60;

    // Generate new auth key
    let auth_key = env
        .container
        .tracker_core_container
        .persistence
        .as_ref()
        .expect("auth key test requires persistence")
        .keys_handler
        .generate_expiring_peer_key(Some(Duration::from_secs(seconds_valid)))
        .await
        .unwrap();

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(connection_with_invalid_token(env.get_connection_info().origin))
        .unwrap()
        .delete_auth_key(&auth_key.key.to_string(), Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_token_not_valid(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    // Generate new auth key
    let auth_key = env
        .container
        .tracker_core_container
        .persistence
        .as_ref()
        .expect("auth key test requires persistence")
        .keys_handler
        .generate_expiring_peer_key(Some(Duration::from_secs(seconds_valid)))
        .await
        .unwrap();

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(connection_with_no_token(env.get_connection_info().origin))
        .unwrap()
        .delete_auth_key(&auth_key.key.to_string(), Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_unauthorized(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    env.stop().await;
}

#[tokio::test]
async fn should_allow_reloading_keys() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let seconds_valid = 60;
    env.container
        .tracker_core_container
        .persistence
        .as_ref()
        .expect("auth key test requires persistence")
        .keys_handler
        .generate_expiring_peer_key(Some(Duration::from_secs(seconds_valid)))
        .await
        .unwrap();

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .reload_keys(Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_ok(response).await;

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_keys_cannot_be_reloaded() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let request_id = Uuid::new_v4();
    let seconds_valid = 60;

    env.container
        .tracker_core_container
        .persistence
        .as_ref()
        .expect("auth key test requires persistence")
        .keys_handler
        .generate_expiring_peer_key(Some(Duration::from_secs(seconds_valid)))
        .await
        .unwrap();

    force_database_error(
        &env.container
            .tracker_core_container
            .persistence
            .as_ref()
            .expect("auth key test requires persistence")
            .database_stores
            .schema_migrator,
    )
    .await;

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .reload_keys(Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_failed_to_reload_keys(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    env.stop().await;
}

#[tokio::test]
async fn should_not_allow_reloading_keys_for_unauthenticated_users() {
    logging::setup();

    let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
    cfg.core.private = true;
    let env = Started::new(&cfg.into()).await;

    let seconds_valid = 60;
    env.container
        .tracker_core_container
        .persistence
        .as_ref()
        .expect("auth key test requires persistence")
        .keys_handler
        .generate_expiring_peer_key(Some(Duration::from_secs(seconds_valid)))
        .await
        .unwrap();

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(connection_with_invalid_token(env.get_connection_info().origin))
        .unwrap()
        .reload_keys(Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_token_not_valid(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(connection_with_no_token(env.get_connection_info().origin))
        .unwrap()
        .reload_keys(Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_unauthorized(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    env.stop().await;
}

mod deprecated_generate_key_endpoint {

    use rstest::rstest;
    use torrust_tracker_axum_rest_api_server::testing::environment::Started;
    use torrust_tracker_core::authentication::Key;
    use torrust_tracker_rest_api_client::v1::client::{ApiHttpClient, headers_with_request_id};
    use torrust_tracker_test_helpers::logging::logs_contains_a_line_with;
    use torrust_tracker_test_helpers::{configuration, logging};
    use uuid::Uuid;

    use super::{MORE_SECONDS_THAN_A_SIGNED_64_BIT_INTEGER_HOLDS, SECONDS_BEYOND_THE_MAXIMUM_KEY_EXPIRY, stored_auth_keys};
    use crate::server::connection_info::{connection_with_invalid_token, connection_with_no_token};
    use crate::server::force_database_error;
    use crate::server::v1::asserts::{
        assert_auth_key_utf8, assert_bad_request, assert_failed_to_generate_key, assert_invalid_key_duration_param,
        assert_token_not_valid, assert_unauthorized,
    };

    #[tokio::test]
    async fn should_allow_generating_a_new_auth_key() {
        logging::setup();

        let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
        cfg.core.private = true;
        let env = Started::new(&cfg.into()).await;

        let seconds_valid = 60;

        let response = ApiHttpClient::new(env.get_connection_info())
            .unwrap()
            .generate_auth_key(seconds_valid, None)
            .await
            .unwrap();

        let auth_key_resource = assert_auth_key_utf8(response).await;

        assert!(
            env.container
                .tracker_core_container
                .authentication_service
                .authenticate(&auth_key_resource.key.parse::<Key>().unwrap())
                .await
                .is_ok()
        );

        env.stop().await;
    }

    #[tokio::test]
    async fn should_not_allow_generating_a_new_auth_key_for_unauthenticated_users() {
        logging::setup();

        let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
        cfg.core.private = true;
        let env = Started::new(&cfg.into()).await;

        let request_id = Uuid::new_v4();
        let seconds_valid = 60;

        let response = ApiHttpClient::new(connection_with_invalid_token(env.get_connection_info().origin))
            .unwrap()
            .generate_auth_key(seconds_valid, Some(headers_with_request_id(request_id)))
            .await
            .unwrap();

        assert_token_not_valid(response).await;

        let response = ApiHttpClient::new(connection_with_no_token(env.get_connection_info().origin))
            .unwrap()
            .generate_auth_key(seconds_valid, None)
            .await
            .unwrap();

        assert_unauthorized(response).await;

        env.stop().await;

        assert!(
            logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
            "Expected logs to contain: ERROR ... API ... request_id={request_id}"
        );
    }

    #[tokio::test]
    async fn should_fail_generating_a_new_auth_key_when_the_key_duration_is_invalid() {
        logging::setup();

        let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
        cfg.core.private = true;
        let env = Started::new(&cfg.into()).await;

        let invalid_key_durations = [
            // "", it returns 404
            // " ", it returns 404
            "-1",
            "text",
            // A peer key posted by mistake to the route that expects a number of seconds.
            "TestPeerKeyPostedByMistake000001",
        ];

        for invalid_key_duration in invalid_key_durations {
            let response = ApiHttpClient::new(env.get_connection_info())
                .unwrap()
                .post_empty(&format!("key/{invalid_key_duration}"), None)
                .await
                .unwrap();

            assert_invalid_key_duration_param(response, invalid_key_duration).await;
        }

        env.stop().await;
    }

    #[tokio::test]
    async fn should_fail_generating_an_auth_key_when_the_key_duration_overflows() {
        logging::setup();

        let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
        cfg.core.private = true;
        let env = Started::new(&cfg.into()).await;

        let response = ApiHttpClient::new(env.get_connection_info())
            .unwrap()
            .post_empty(&format!("key/{}", u64::MAX), None)
            .await
            .unwrap();

        assert_bad_request(
            response,
            "Invalid URL: invalid auth key duration: 18446744073709551615 seconds is too long",
        )
        .await;

        env.stop().await;
    }

    #[rstest]
    #[case::no_calendar_date(SECONDS_BEYOND_THE_MAXIMUM_KEY_EXPIRY)]
    #[case::more_than_the_database_holds(MORE_SECONDS_THAN_A_SIGNED_64_BIT_INTEGER_HOLDS)]
    #[tokio::test]
    async fn should_fail_generating_an_auth_key_that_would_expire_after_the_maximum_key_expiry(#[case] seconds_valid: u64) {
        logging::setup();
        let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
        cfg.core.private = true;
        let env = Started::new(&cfg.into()).await;

        let response = ApiHttpClient::new(env.get_connection_info())
            .unwrap()
            .post_empty(&format!("key/{seconds_valid}"), None)
            .await
            .expect("the tracker should answer the request");

        assert_bad_request(
            response,
            &format!("Invalid URL: invalid auth key duration: {seconds_valid} seconds is too long"),
        )
        .await;
        let stored_keys = stored_auth_keys(&env).await;
        assert!(stored_keys.is_empty(), "the database holds a key: {stored_keys:?}");

        env.stop().await;
    }

    #[tokio::test]
    async fn should_fail_when_the_auth_key_cannot_be_generated() {
        logging::setup();

        let (mut cfg, _database_guard) = configuration::ephemeral_with_sqlite_database();
        cfg.core.private = true;
        let env = Started::new(&cfg.into()).await;

        force_database_error(
            &env.container
                .tracker_core_container
                .persistence
                .as_ref()
                .expect("auth key test requires persistence")
                .database_stores
                .schema_migrator,
        )
        .await;

        let request_id = Uuid::new_v4();
        let seconds_valid = 60;
        let response = ApiHttpClient::new(env.get_connection_info())
            .unwrap()
            .generate_auth_key(seconds_valid, Some(headers_with_request_id(request_id)))
            .await
            .unwrap();

        assert_failed_to_generate_key(response).await;

        env.stop().await;

        assert!(
            logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
            "Expected logs to contain: ERROR ... API ... request_id={request_id}"
        );
    }
}
