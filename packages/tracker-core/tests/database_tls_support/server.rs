//! Database containers with and without TLS.
use std::time::Duration;

use camino::Utf8PathBuf;
use secrecy::SecretString;
use sqlx::{Connection, MySqlConnection, PgConnection, Row};
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, ContainerRequest, GenericImage, ImageExt};
use torrust_tracker_configuration::v3_0_0::database::tls::{DatabaseTls, TlsMode};
use torrust_tracker_configuration::v3_0_0::database::{ConnectionInfo, Database};

use super::certificates::Certificates;

const PASSWORD: &str = "test";
const DATABASE: &str = "torrust_tracker_test";
const READINESS_TIMEOUT: Duration = Duration::from_secs(120);

/// Writes the certificate and key from the environment, where `PostgreSQL` requires the key to be
/// private to its user, and accepts only TLS connections from the network.
const POSTGRES_WITH_TLS: &str = r#"
set -e
mkdir -p /tmp/tls
printf '%s' "$TLS_CERTIFICATE" > /tmp/tls/server.crt
printf '%s' "$TLS_KEY" > /tmp/tls/server.key
printf '%s\n' 'local all all trust' 'hostssl all all all scram-sha-256' > /tmp/tls/pg_hba.conf
chown -R postgres:postgres /tmp/tls
chmod 600 /tmp/tls/server.key
exec docker-entrypoint.sh postgres -c ssl=on -c ssl_cert_file=/tmp/tls/server.crt \
    -c ssl_key_file=/tmp/tls/server.key -c hba_file=/tmp/tls/pg_hba.conf
"#;

const MYSQL_WITH_TLS: &str = r#"
set -e
mkdir -p /tmp/tls
printf '%s' "$TLS_CA" > /tmp/tls/ca.pem
printf '%s' "$TLS_CERTIFICATE" > /tmp/tls/server.crt
printf '%s' "$TLS_KEY" > /tmp/tls/server.key
chown -R mysql:mysql /tmp/tls
chmod 600 /tmp/tls/server.key
exec docker-entrypoint.sh mysqld --require-secure-transport=ON --ssl-ca=/tmp/tls/ca.pem \
    --ssl-cert=/tmp/tls/server.crt --ssl-key=/tmp/tls/server.key
"#;

#[derive(Clone, Copy)]
enum Engine {
    MySql,
    Postgres,
}

/// A running database server. The container is removed when this is dropped.
pub struct Server {
    engine: Engine,
    port: u16,
    _container: ContainerAsync<GenericImage>,
}

impl Server {
    pub async fn postgres_with_tls(certificates: &Certificates) -> Self {
        let request = postgres_image().with_entrypoint("bash").with_cmd(["-c", POSTGRES_WITH_TLS]);
        let request = with_certificates(request, certificates);

        Self::start(Engine::Postgres, postgres_environment(request), TlsMode::Required).await
    }

    pub async fn postgres_without_tls() -> Self {
        let request = postgres_environment(postgres_image().into());

        Self::start(Engine::Postgres, request, TlsMode::Disabled).await
    }

    pub async fn mysql_with_tls(certificates: &Certificates) -> Self {
        let request = mysql_image().with_entrypoint("bash").with_cmd(["-c", MYSQL_WITH_TLS]);
        let request = with_certificates(request, certificates);

        Self::start(Engine::MySql, mysql_environment(request), TlsMode::Required).await
    }

    pub async fn mysql_without_tls() -> Self {
        // An empty list of TLS versions turns TLS off in every supported version.
        let request = mysql_image().with_cmd(["mysqld", "--tls-version="]);

        Self::start(Engine::MySql, mysql_environment(request), TlsMode::Disabled).await
    }

    /// Starts the container and waits until it accepts a connection with `readiness_mode`.
    async fn start(engine: Engine, request: ContainerRequest<GenericImage>, readiness_mode: TlsMode) -> Self {
        let container = request.start().await.expect("start the database container");
        let internal_port = match engine {
            Engine::MySql => 3306,
            Engine::Postgres => 5432,
        };
        let port = container
            .get_host_port_ipv4(internal_port)
            .await
            .expect("the database port is mapped");
        let server = Self {
            engine,
            port,
            _container: container,
        };

        server
            .wait_until_ready(&server.database("localhost", readiness_mode, None))
            .await;

        server
    }

    /// The configuration that reaches this server as `host`.
    pub fn database(&self, host: &str, mode: TlsMode, ca_cert_path: Option<&Utf8PathBuf>) -> Database {
        let connection = ConnectionInfo {
            host: host.to_string(),
            port: self.port,
            user: match self.engine {
                Engine::MySql => "root".to_string(),
                Engine::Postgres => "postgres".to_string(),
            },
            password: SecretString::from(PASSWORD),
            database: DATABASE.to_string(),
            tls: DatabaseTls::new(mode, ca_cert_path.cloned()).expect("valid TLS settings"),
        };

        match self.engine {
            Engine::MySql => Database::MySQL(connection),
            Engine::Postgres => Database::PostgreSQL(connection),
        }
    }

    /// What a server with TLS answers to a connection without it.
    pub const fn refusal_of_plain_text(&self) -> &'static str {
        match self.engine {
            Engine::MySql => "insecure transport",
            Engine::Postgres => "no encryption",
        }
    }

    /// Asks the server whether a session opened with the URL of `database` is encrypted.
    pub async fn session_is_encrypted(&self, database: &Database) -> bool {
        let url = database.connection_url();

        match self.engine {
            Engine::MySql => {
                let mut connection = MySqlConnection::connect(&url).await.expect("connect to MySQL");
                let row = sqlx::query("SHOW STATUS LIKE 'Ssl_cipher'")
                    .fetch_one(&mut connection)
                    .await
                    .expect("read the session cipher");
                let cipher: String = row.try_get_unchecked(1).expect("the cipher is text");

                !cipher.is_empty()
            }
            Engine::Postgres => {
                let mut connection = PgConnection::connect(&url).await.expect("connect to PostgreSQL");

                sqlx::query_scalar("SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()")
                    .fetch_one(&mut connection)
                    .await
                    .expect("read whether the session uses TLS")
            }
        }
    }

    async fn wait_until_ready(&self, database: &Database) {
        let url = database.connection_url();

        tokio::time::timeout(READINESS_TIMEOUT, async {
            loop {
                let connected = match self.engine {
                    Engine::MySql => MySqlConnection::connect(&url).await.is_ok(),
                    Engine::Postgres => PgConnection::connect(&url).await.is_ok(),
                };

                if connected {
                    break;
                }

                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        })
        .await
        .expect("the database should accept connections");
    }
}

fn postgres_image() -> GenericImage {
    let tag = std::env::var("TORRUST_TRACKER_CORE_POSTGRES_DRIVER_IMAGE_TAG").unwrap_or_else(|_| "16".to_string());

    GenericImage::new("postgres", &tag).with_exposed_port(5432.tcp())
}

fn mysql_image() -> GenericImage {
    let tag = std::env::var("TORRUST_TRACKER_CORE_MYSQL_DRIVER_IMAGE_TAG").unwrap_or_else(|_| "8.0".to_string());

    GenericImage::new("mysql", &tag)
        .with_exposed_port(3306.tcp())
        // The first "ready for connections" is the initialization server, on port 0.
        .with_wait_for(WaitFor::message_on_stderr("port: 3306"))
}

fn postgres_environment(request: ContainerRequest<GenericImage>) -> ContainerRequest<GenericImage> {
    request
        .with_env_var("POSTGRES_PASSWORD", PASSWORD)
        .with_env_var("POSTGRES_DB", DATABASE)
}

fn mysql_environment(request: ContainerRequest<GenericImage>) -> ContainerRequest<GenericImage> {
    request
        .with_env_var("MYSQL_ROOT_PASSWORD", PASSWORD)
        .with_env_var("MYSQL_DATABASE", DATABASE)
        .with_env_var("MYSQL_ROOT_HOST", "%")
}

fn with_certificates(request: ContainerRequest<GenericImage>, certificates: &Certificates) -> ContainerRequest<GenericImage> {
    request
        .with_env_var("TLS_CA", certificates.ca.clone())
        .with_env_var("TLS_CERTIFICATE", certificates.server_certificate.clone())
        .with_env_var("TLS_KEY", certificates.server_key.clone())
}
