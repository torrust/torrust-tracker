//! Fixtures and assertions of the database TLS tests.
pub mod certificates;
pub mod server;

use std::time::Duration;

use torrust_tracker_configuration::v3_0_0::database::Database;
use torrust_tracker_core::databases::setup::initialize_database_from_configuration;

/// Bounds a connection attempt, so that a wrong expectation fails the test instead of hanging it.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(60);

async fn initialize(database: &Database) -> Result<(), String> {
    tokio::time::timeout(CONNECT_TIMEOUT, initialize_database_from_configuration(database))
        .await
        .expect("initializing persistence should end within the timeout")
        .map(|_stores| ())
        .map_err(|error| error.to_string())
}

pub async fn expect_connected(database: &Database) {
    if let Err(error) = initialize(database).await {
        panic!("persistence should initialize with {database:?}: {error}");
    }
}

/// Expects a failure whose message contains `reason`, ignoring case.
pub async fn expect_refused(database: &Database, reason: &str) {
    let error = initialize(database)
        .await
        .expect_err(&format!("persistence should not initialize with {database:?}"));

    tracing::info!("refused as expected: {error}");
    assert!(
        error.to_lowercase().contains(&reason.to_lowercase()),
        "the error should mention {reason:?}: {error}"
    );
}
