//! The database TLS modes against real `MySQL` and `PostgreSQL` servers.
//!
//! The tests need Docker. Like the driver tests, they run only with the `db-compatibility-tests`
//! feature and with `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST` or
//! `TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST` set, in
//! `.github/workflows/db-compatibility.yaml`.
//!
//! Each case states a configuration and asks the production factory to initialize persistence
//! with it, so the URL mapping, the startup checks and the driver are all exercised.
#![cfg(feature = "db-compatibility-tests")]

mod database_tls_support;

use database_tls_support::certificates::Certificates;
use database_tls_support::server::Server;
use database_tls_support::{expect_connected, expect_refused};
use torrust_tracker_configuration::v3_0_0::database::tls::TlsMode;

/// The name the test certificate is issued for, and an address of the same server that it does not
/// name.
const NAME_IN_THE_CERTIFICATE: &str = "localhost";
const ADDRESS_NOT_IN_THE_CERTIFICATE: &str = "127.0.0.1";

/// The cases of a server that has TLS, which accepts only TLS connections.
async fn check_a_server_with_tls(server: &Server, certificates: &Certificates, another_ca: &Certificates) {
    let ca = certificates.ca_file();
    let other_ca = another_ca.ca_file();

    // `verify_full`: the chain and the host name are both checked.
    expect_connected(&server.database(NAME_IN_THE_CERTIFICATE, TlsMode::VerifyFull, Some(&ca))).await;
    expect_refused(
        &server.database(ADDRESS_NOT_IN_THE_CERTIFICATE, TlsMode::VerifyFull, Some(&ca)),
        "certificate",
    )
    .await;
    expect_refused(
        &server.database(NAME_IN_THE_CERTIFICATE, TlsMode::VerifyFull, Some(&other_ca)),
        "certificate",
    )
    .await;

    // `verify_ca`: only the chain is checked.
    expect_connected(&server.database(ADDRESS_NOT_IN_THE_CERTIFICATE, TlsMode::VerifyCa, Some(&ca))).await;
    expect_refused(
        &server.database(NAME_IN_THE_CERTIFICATE, TlsMode::VerifyCa, Some(&other_ca)),
        "certificate",
    )
    .await;

    // The modes that verify nothing still encrypt.
    for mode in [TlsMode::Required, TlsMode::Preferred] {
        let database = server.database(NAME_IN_THE_CERTIFICATE, mode, None);

        expect_connected(&database).await;
        assert!(
            server.session_is_encrypted(&database).await,
            "a {mode:?} connection should be encrypted"
        );
    }

    let database = server.database(NAME_IN_THE_CERTIFICATE, TlsMode::Disabled, None);
    expect_refused(&database, server.refusal_of_plain_text()).await;
}

/// The cases of a server without TLS.
async fn check_a_server_without_tls(server: &Server) {
    expect_refused(&server.database(NAME_IN_THE_CERTIFICATE, TlsMode::Required, None), "TLS").await;
    expect_connected(&server.database(NAME_IN_THE_CERTIFICATE, TlsMode::Preferred, None)).await;
    expect_connected(&server.database(NAME_IN_THE_CERTIFICATE, TlsMode::Disabled, None)).await;
}

#[tokio::test]
async fn run_postgres_tls_tests() {
    if std::env::var("TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST").is_err() {
        tracing::info!("Skipping the PostgreSQL TLS tests.");
        return;
    }

    let certificates = Certificates::issue_for(NAME_IN_THE_CERTIFICATE);
    let another_ca = Certificates::issue_for(NAME_IN_THE_CERTIFICATE);

    let with_tls = Server::postgres_with_tls(&certificates).await;
    check_a_server_with_tls(&with_tls, &certificates, &another_ca).await;

    let without_tls = Server::postgres_without_tls().await;
    check_a_server_without_tls(&without_tls).await;
}

#[tokio::test]
async fn run_mysql_tls_tests() {
    if std::env::var("TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST").is_err() {
        tracing::info!("Skipping the MySQL TLS tests.");
        return;
    }

    let certificates = Certificates::issue_for(NAME_IN_THE_CERTIFICATE);
    let another_ca = Certificates::issue_for(NAME_IN_THE_CERTIFICATE);

    let with_tls = Server::mysql_with_tls(&certificates).await;
    check_a_server_with_tls(&with_tls, &certificates, &another_ca).await;

    let without_tls = Server::mysql_without_tls().await;
    check_a_server_without_tls(&without_tls).await;
}
