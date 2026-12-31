//! Version `3` for [Torrust Tracker](https://docs.rs/torrust-tracker)
//! configuration data structures.
//!
//! This module contains the configuration data structures for the
//! Torrust Tracker, which is a `BitTorrent` tracker server.
//!
//! The configuration crate loads an explicit TOML file supplied by its caller,
//! complete TOML from `TORRUST_TRACKER_CONFIG_TOML`, a file selected by
//! `TORRUST_TRACKER_CONFIG_TOML_PATH`, or a caller-selected default file. It
//! does not parse executable arguments; the main `torrust-tracker` binary
//! supplies the explicit path for `-c` / `--config-toml-path`.
//!
//! Base-source precedence is explicit path, complete TOML environment value,
//! environment-selected path, then caller default. Per-value
//! `TORRUST_TRACKER_CONFIG_OVERRIDE_*` variables are merged over the selected
//! base source. Explicit paths are exact and must name readable files;
//! environment-selected paths retain legacy resolution behavior.
//!
//! # Table of contents
//!
//! - [Sections](#sections)
//! - [Port binding](#port-binding)
//! - [TLS support](#tls-support)
//!     - [Generating self-signed certificates](#generating-self-signed-certificates)
//! - [Default configuration](#default-configuration)
//!
//! ## Sections
//!
//! Each section in the toml structure is mapped to a data structure. For
//! example, the `[http_api]` section (configuration for the tracker HTTP API)
//! is mapped to the [`HttpApi`] structure.
//!
//! > **NOTICE**: some sections are arrays of structures. For example, the
//! > `[[udp_trackers]]` section is an array of [`UdpTracker`] since
//! > you can have multiple running UDP trackers bound to different ports.
//!
//! Please refer to the documentation of each structure for more information
//! about each section.
//!
//! - [`Application configuration`](crate::v3_0_0::application::Application) (the process-wide
//!   `[application]` table, with the `[application.shutdown]` budgets in
//!   [`Shutdown`](crate::v3_0_0::shutdown::Shutdown))
//! - [`Core configuration`](crate::v3_0_0::Configuration)
//! - [`HTTP API configuration`](crate::v3_0_0::tracker_api::HttpApi)
//! - [`HTTP Tracker configuration`](crate::v3_0_0::http_tracker::HttpTracker)
//! - [`UDP Tracker configuration`](crate::v3_0_0::udp_tracker::UdpTracker)
//! - [`UDP Tracker server configuration`](crate::v3_0_0::udp_tracker_server::UdpTrackerServer)
//! - [`Health Check API configuration`](crate::v3_0_0::health_check_api::HealthCheckApi)
//!
//! ## Port binding
//!
//! For the API, HTTP and UDP trackers you can bind to a random port by using
//! port `0`. For example, if you want to bind to a random port on all
//! interfaces, use `0.0.0.0:0`. The OS will choose a random free port.
//!
//! ## TLS support
//!
//! For the API and HTTP tracker you can enable TLS by providing a
//! `[http_api.tls_config]` or `[[http_trackers]].tls_config` section with
//! the paths to the certificate and key files.
//!
//! Typically, you will have a `storage` directory like the following:
//!
//! ```text
//! storage/
//! ├── config.toml
//! └── tracker
//!     ├── etc
//!     │   └── tracker.toml
//!     ├── lib
//!     │   ├── database
//!     │   │   ├── sqlite3.db
//!     │   │   └── sqlite.db
//!     │   └── tls
//!     │       ├── localhost.crt
//!     │       └── localhost.key
//!     └── log
//! ```
//!
//! where the application stores all the persistent data.
//!
//! Alternatively, you could set up a reverse proxy like Nginx or Apache to
//! handle the SSL/TLS part and forward the requests to the tracker. If you do
//! that, you should set
//! [`http_trackers.network.on_reverse_proxy`](crate::v3_0_0::network::Network::on_reverse_proxy)
//! to `true` for that tracker in the configuration file. It's out of scope for this
//! documentation to explain in detail how to set up a reverse proxy, but the
//! configuration file should be something like this:
//!
//! For [NGINX](https://docs.nginx.com/nginx/admin-guide/web-server/reverse-proxy/):
//!
//! ```text
//! # HTTPS only (with SSL - force redirect to HTTPS)
//!
//! server {
//!     listen 80;
//!     server_name tracker.torrust.com;
//!
//!     return 301 https://$host$request_uri;
//! }
//!
//! server {
//!     listen 443;
//!     server_name tracker.torrust.com;
//!
//!     ssl_certificate CERT_PATH
//!     ssl_certificate_key CERT_KEY_PATH;
//!
//!     location / {
//!         proxy_set_header X-Forwarded-For $remote_addr;
//!         proxy_pass http://127.0.0.1:6969;
//!     }
//! }
//! ```
//!
//! For [Apache](https://httpd.apache.org/docs/2.4/howto/reverse_proxy.html):
//!
//! ```text
//! # HTTPS only (with SSL - force redirect to HTTPS)
//!
//! <VirtualHost *:80>
//!     ServerAdmin webmaster@tracker.torrust.com
//!     ServerName tracker.torrust.com
//!
//!     <IfModule mod_rewrite.c>
//!         RewriteEngine on
//!         RewriteCond %{HTTPS} off
//!         RewriteRule ^ https://%{SERVER_NAME}%{REQUEST_URI} [END,NE,R=permanent]
//!     </IfModule>
//! </VirtualHost>
//!
//! <IfModule mod_ssl.c>
//!     <VirtualHost *:443>
//!         ServerAdmin webmaster@tracker.torrust.com
//!         ServerName tracker.torrust.com
//!
//!         <Proxy *>
//!             Order allow,deny
//!             Allow from all
//!         </Proxy>
//!
//!         ProxyPreserveHost On
//!         ProxyRequests Off
//!         AllowEncodedSlashes NoDecode
//!
//!         ProxyPass / http://localhost:3000/
//!         ProxyPassReverse / http://localhost:3000/
//!         ProxyPassReverse / http://tracker.torrust.com/
//!
//!         RequestHeader set X-Forwarded-Proto "https"
//!         RequestHeader set X-Forwarded-Port "443"
//!
//!         ErrorLog ${APACHE_LOG_DIR}/tracker.torrust.com-error.log
//!         CustomLog ${APACHE_LOG_DIR}/tracker.torrust.com-access.log combined
//!
//!         SSLCertificateFile CERT_PATH
//!         SSLCertificateKeyFile CERT_KEY_PATH
//!     </VirtualHost>
//! </IfModule>
//! ```
//!
//! ## Database connections
//!
//! A `mysql` or `postgresql` database needs a
//! [`[core.database.tls]`](crate::v3_0_0::database::tls) table with a mandatory `mode`: `disabled`,
//! `preferred`, `required`, `verify_ca` or `verify_full` (recommended), and an optional
//! `ca_cert_path` for the last two. SQLite does not accept the table.
//!
//! ```toml
//! [core.database]
//! driver = "mysql"
//! host = "mysql"
//! user = "db_user"
//! password = "db_password"
//! database = "torrust_tracker"
//!
//! [core.database.tls]
//! mode = "verify_full"
//! ```
//!
//! ## Generating self-signed certificates
//!
//! For testing purposes, you can use self-signed certificates.
//!
//! Refer to [Let's Encrypt - Certificates for localhost](https://letsencrypt.org/docs/certificates-for-localhost/)
//! for more information.
//!
//! Running the following command will generate a certificate (`localhost.crt`)
//! and key (`localhost.key`) file in your current directory:
//!
//! ```s
//! openssl req -x509 -out localhost.crt -keyout localhost.key \
//!   -newkey rsa:2048 -nodes -sha256 \
//!   -subj '/CN=localhost' -extensions EXT -config <( \
//!    printf "[dn]\nCN=localhost\n[req]\ndistinguished_name = dn\n[EXT]\nsubjectAltName=DNS:localhost\nkeyUsage=digitalSignature\nextendedKeyUsage=serverAuth")
//! ```
//!
//! You can then use the generated files in the configuration file:
//!
//! ```s
//! [[http_trackers]]
//! ...
//!
//! [http_trackers.tls_config]
//! ssl_cert_path = "./storage/tracker/lib/tls/localhost.crt"
//! ssl_key_path = "./storage/tracker/lib/tls/localhost.key"
//!
//! [http_api]
//! ...
//!
//! [http_api.tls_config]
//! ssl_cert_path = "./storage/tracker/lib/tls/localhost.crt"
//! ssl_key_path = "./storage/tracker/lib/tls/localhost.key"
//! ```
//!
//! ### Minimum TLS version
//!
//! A listener with a `tls_config` accepts **TLS 1.3 only** by default. A client that offers only
//! TLS 1.2 is refused during the handshake with the `protocol_version` alert, before any HTTP
//! request is read.
//!
//! To accept TLS 1.2 clients as well, set `min_tls_version` in the `tls_config` of that listener.
//! The option is per listener, so the HTTP tracker can allow TLS 1.2 while the API keeps the
//! default:
//!
//! ```toml
//! [[http_trackers]]
//! bind_address = "0.0.0.0:7070"
//!
//! [http_trackers.tls_config]
//! ssl_cert_path = "./storage/tracker/lib/tls/localhost.crt"
//! ssl_key_path = "./storage/tracker/lib/tls/localhost.key"
//! min_tls_version = "1.2" # optional; the default is "1.3"
//! ```
//!
//! The valid values are the strings `"1.3"` and `"1.2"`. Any other value, the number `1.2`
//! included, is a configuration error. `"1.2"` means TLS 1.2 **and** TLS 1.3: a client that offers
//! both still gets TLS 1.3. A TLS 1.2 connection cannot use post-quantum key exchange, so the
//! tracker logs a warning at startup for each listener that allows it.
//!
//! Clients known to need `"1.2"` (the sources are in the client evidence of issue #3357):
//!
//! - the official Windows builds of aria2;
//! - clients that use the Windows system TLS on Windows 10 or Windows Server 2016 and 2019;
//! - clients linked against OpenSSL older than 1.1.1, which is the system OpenSSL of Ubuntu 16.04,
//!   Debian 8 and 9, and `CentOS` 7;
//! - libtorrent 1.2 built with Boost older than 1.64.
//!
//! Several clients are unknown, and nobody measured how much tracker traffic still uses TLS 1.2.
//!
//! **Behind a reverse proxy** the option concerns only the connection from the proxy to the
//! tracker, and only when that connection uses TLS (the listener has a `tls_config`). The proxy
//! decides what it accepts from clients. If the proxy talks TLS to the tracker, make the proxy
//! offer TLS 1.3 before you allow TLS 1.2: nginx older than 1.23.4 does not offer it to an upstream
//! by default and needs `proxy_ssl_protocols TLSv1.2 TLSv1.3;`.
//!
//! **Environment override.** For the API the option can be set with
//! `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__TLS_CONFIG__MIN_TLS_VERSION`. The value must keep its
//! double quotes (`'"1.2"'` in a shell), because a bare `1.2` is read as a number and refused. An
//! HTTP tracker cannot be reached by an override, because an override cannot address an item of
//! the `http_trackers` list: set the option in the configuration file or in
//! `TORRUST_TRACKER_CONFIG_TOML`.
//!
//! ## Type conventions for configuration fields
//!
//! Configuration struct fields whose value space is **smaller than the raw primitive** must be
//! represented as typed newtypes, not as `String`, `u32`, or other unvalidated primitives.
//! The constraint is encoded in the type and validated once at deserialization; consuming code
//! never re-validates it.
//!
//! | Field constraint | Do this | Not this |
//! |---|---|---|
//! | URL must be `http`/`https` | `Option<HttpUrl>` | `Option<String>` |
//! | URL must be `udp` | `Option<UdpUrl>` | `Option<String>` |
//!
//! See [`public_url`] for the canonical examples and
//! [ADR 20260721100000](https://github.com/torrust/torrust-tracker/blob/develop/docs/adrs/20260721100000_use_newtypes_for_constrained_configuration_field_types.md)
//! for the full rationale, the granularity decision, and the compile-time vs runtime split.
//!
//! ## Default configuration
//!
//! The default configuration is:
//!
//! ```toml
//! [logging]
//! trace_filter = "info"
//! trace_style = "json"
//!
//! [application.shutdown]
//! deadline_in_secs = 25
//! http_drain_in_secs = 15
//! udp_request_drain_in_secs = 5
//! event_listener_drain_in_secs = 5
//!
//! [core]
//! inactive_peer_cleanup_interval = 600
//! listed = false
//! private = false
//! tracker_usage_statistics = true
//!
//! [core.announce_policy]
//! interval = 120
//! interval_min = 120
//! max_peers_per_announce = 74
//!
//! [core.tracker_policy]
//! max_peer_timeout = 900
//! persistent_torrent_completed_stat = false
//! remove_peerless_torrents = true
//!
//! [udp_tracker_server]
//! ip_bans_reset_interval_in_secs = 86400
//! max_connection_id_errors_per_ip = 10
//! connection_id_validation = "strict"
//! connection_id_minimum_tag_bits = 48
//! connection_id_quantum_in_ms = 1000
//!
//! [http_api]
//! bind_address = "127.0.0.1:1212"
//!
//! [http_api.access_tokens]
//! admin = "MyAccessToken"
//! [health_check_api]
//! bind_address = "127.0.0.1:1313"
//!```
// ── Top-level configuration section structs ───────────────────────────────────
// One module per TOML section; each maps directly to a key in `Configuration`.
pub mod application;
pub mod core;
pub mod health_check_api;
pub mod http_tracker;
pub mod logging;
pub mod tracker_api;
pub mod types;
pub mod udp_tracker;
pub mod udp_tracker_server;

// ── Sub-configuration block structs ───────────────────────────────────────────
// Embedded inside the section structs above; each maps to a TOML sub-block
// (e.g. `[http_trackers.tls_config]`, `[http_trackers.network]`).
pub mod database;
pub mod network;
pub mod shutdown;
pub mod tls;

// ── Value newtypes ────────────────────────────────────────────────────────────
// Single-value types that encode a domain invariant (scheme, format, range).
// When this group grows, consider extracting these into a `types/` submodule.
pub mod public_url;

use std::fs;

use figment::Figment;
use figment::providers::{Env, Format, Serialized, Toml};
use logging::Logging;
use serde::{Deserialize, Serialize};

use self::application::Application;
use self::core::Core;
use self::health_check_api::HealthCheckApi;
use self::http_tracker::HttpTracker;
use self::tracker_api::HttpApi;
use self::udp_tracker::UdpTracker;
use self::udp_tracker_server::UdpTrackerServer;
use crate::validator::{SemanticValidationError, Validator};
use crate::{ConfigTomlSource, Error, Info, Metadata, Version};

/// This configuration version
const VERSION_3_0_0: &str = "3.0.0";

/// Prefix for env vars that overwrite configuration options.
const CONFIG_OVERRIDE_PREFIX: &str = "TORRUST_TRACKER_CONFIG_OVERRIDE_";

/// Path separator in env var names for nested values in configuration.
const CONFIG_OVERRIDE_SEPARATOR: &str = "__";

/// Core configuration for the tracker.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    /// Configuration metadata.
    pub metadata: Metadata,

    /// Logging configuration
    pub logging: Logging,

    /// Process-wide application settings, such as the shutdown budgets.
    #[serde(default)]
    pub application: Application,

    /// Core configuration.
    pub core: Core,

    /// The list of UDP trackers the tracker is running. Each UDP tracker
    /// represents a UDP server that the tracker is running and it has its own
    /// configuration.
    pub udp_trackers: Option<Vec<UdpTracker>>,

    /// The list of HTTP trackers the tracker is running. Each HTTP tracker
    /// represents a HTTP server that the tracker is running and it has its own
    /// configuration.
    pub http_trackers: Option<Vec<HttpTracker>>,

    /// Configuration shared by every UDP tracker listener.
    #[serde(default = "UdpTrackerServer::default")]
    pub udp_tracker_server: UdpTrackerServer,

    /// The HTTP API configuration.
    pub http_api: Option<HttpApi>,

    /// The Health Check API configuration.
    pub health_check_api: HealthCheckApi,
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            metadata: Metadata::with_schema_version(Version::new(VERSION_3_0_0)),
            logging: Logging::default(),
            application: Application::default(),
            core: Core::default(),
            udp_trackers: None,
            http_trackers: None,
            udp_tracker_server: UdpTrackerServer::default(),
            http_api: None,
            health_check_api: HealthCheckApi::default(),
        }
    }
}

impl Configuration {
    /// Saves the default configuration at the given path.
    ///
    /// # Errors
    ///
    /// Will return `Err` if `path` is not a valid path or the configuration
    /// file cannot be created.
    pub fn create_default_configuration_file(path: &str) -> Result<Self, Error> {
        let config = Self::default();
        config.save_to_file(path)?;
        Ok(config)
    }

    /// Loads the configuration from the `Info` struct. The whole
    /// configuration in toml format is included in the `info.tracker_toml`
    /// string.
    ///
    /// Base-source precedence is explicit path, complete TOML environment value,
    /// environment-selected path, then caller default. Per-value environment
    /// overrides are merged over the selected base source.
    ///
    /// # Errors
    ///
    /// Will return `Err` if the environment variable does not exist or has a bad configuration.
    pub fn load(info: &Info) -> Result<Self, Error> {
        Self::load_from_source(info).map_err(|source| info.attach_explicit_config_path(source))
    }

    fn load_from_source(info: &Info) -> Result<Self, Error> {
        // Load configuration provided by the user, prioritizing env vars
        let figment = match info.config_toml_source() {
            ConfigTomlSource::Inline(config_toml) => Figment::from(Toml::string(config_toml)),
            ConfigTomlSource::Explicit { contents, .. } => Figment::from(Toml::string(contents)),
            ConfigTomlSource::File(path) => Figment::from(Toml::file(path)),
        }
        .merge(Env::prefixed(CONFIG_OVERRIDE_PREFIX).split(CONFIG_OVERRIDE_SEPARATOR));

        // Make sure user has provided the mandatory options.
        Self::check_mandatory_options(&figment)?;

        // Fill missing options with default values. Omit the optional database
        // table from Figment defaults. Otherwise a default SQLite path could
        // merge into a user-supplied network-database table, which the
        // driver-specific validation correctly rejects.
        let figment = figment.join(Serialized::defaults(Self::defaults_for_loading()));

        // Build final configuration.
        let config: Self = figment.extract()?;

        // Make sure the provided schema version matches this version.
        if config.metadata.schema_version != Version::new(VERSION_3_0_0) {
            return Err(Error::UnsupportedVersion {
                version: config.metadata.schema_version,
            });
        }

        Ok(config)
    }

    fn defaults_for_loading() -> toml::Value {
        let mut defaults = toml::Value::try_from(Self::default()).expect("default configuration should serialize");

        defaults
            .get_mut("core")
            .and_then(toml::Value::as_table_mut)
            .expect("default core configuration should serialize to a TOML table")
            .remove("database");

        defaults
    }

    /// Some configuration options are mandatory. The tracker will panic if
    /// the user doesn't provide an explicit value for them from one of the
    /// configuration sources: TOML or ENV VARS.
    ///
    /// # Errors
    ///
    /// Will return an error if a mandatory configuration option is only
    /// obtained by default value (code), meaning the user hasn't overridden it.
    fn check_mandatory_options(figment: &Figment) -> Result<(), Error> {
        let mandatory_options = [
            "metadata.schema_version",
            "logging.trace_filter",
            "core.private",
            "core.listed",
        ];

        for mandatory_option in mandatory_options {
            figment
                .find_value(mandatory_option)
                .map_err(|_err| Error::MissingMandatoryOption {
                    path: mandatory_option.to_owned(),
                })?;
        }

        Ok(())
    }

    /// Saves the configuration to the configuration file.
    ///
    /// # Errors
    ///
    /// Will return `Err` if `filename` does not exist or the user does not have
    /// permission to read it. Will also return `Err` if the configuration is
    /// not valid or cannot be encoded to TOML.
    ///
    /// # Panics
    ///
    /// Will panic if the configuration cannot be written into the file.
    pub fn save_to_file(&self, path: &str) -> Result<(), Error> {
        fs::write(path, self.serialize_toml_for_persistence()).expect("Could not write to file!");
        Ok(())
    }

    /// Encodes the configuration to TOML for an authorized persistence boundary.
    ///
    /// # Panics
    ///
    /// Will panic if it can't be converted to TOML.
    #[must_use]
    fn serialize_toml_for_persistence(&self) -> String {
        if self.http_api.is_none() && matches!(self.core.database, Some(database::Database::Sqlite3 { .. })) {
            return toml::to_string(self).expect("Could not encode TOML value");
        }

        let mut configuration = toml::Value::try_from(self).expect("Could not encode TOML value");

        if let Some(database) = &self.core.database {
            configuration
                .get_mut("core")
                .and_then(toml::Value::as_table_mut)
                .expect("core configuration should serialize to a TOML table")
                .insert(
                    "database".to_string(),
                    toml::Value::Table(database.serialize_for_persistence()),
                );
        }

        if let Some(http_api) = &self.http_api {
            configuration
                .get_mut("http_api")
                .and_then(toml::Value::as_table_mut)
                .expect("HTTP API configuration should serialize to a TOML table")
                .insert(
                    "access_tokens".to_string(),
                    toml::Value::Table(http_api.serialize_access_tokens_for_persistence()),
                );
        }

        toml::to_string(&configuration).expect("Could not encode TOML value")
    }

    /// Encodes the configuration to redacted JSON for diagnostics.
    ///
    /// # Panics
    ///
    /// Will panic if it can't be converted to JSON.
    #[must_use]
    pub fn to_redacted_json(&self) -> String {
        serde_json::to_string_pretty(&self.clone().mask_secrets()).expect("Could not encode JSON value")
    }

    /// Masks secrets in the configuration.
    #[must_use]
    pub fn mask_secrets(mut self) -> Self {
        if let Some(ref mut api) = self.http_api {
            api.redact_access_tokens_for_diagnostic_output();
        }

        self
    }
}

impl Validator for Configuration {
    fn validate(&self) -> Result<(), SemanticValidationError> {
        self.core.validate()?;
        self.udp_tracker_server
            .validate_lifetimes(self.udp_trackers.iter().flatten().map(|tracker| tracker.cookie_lifetime))?;
        self.application.validate()
    }
}

#[cfg(test)]
mod tests {

    use std::convert::TryFrom;
    use std::fs;
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    use secrecy::SecretString;

    use crate::Info;
    use crate::v3_0_0::Configuration;
    use crate::v3_0_0::application::Application;
    use crate::v3_0_0::database::tls::{DatabaseTls, TlsMode};
    use crate::v3_0_0::database::{ConnectionInfo, Database};
    use crate::v3_0_0::http_tracker::HttpTracker;
    use crate::v3_0_0::logging::TraceStyle;
    use crate::v3_0_0::network::ExternalIp;
    use crate::v3_0_0::shutdown::{Shutdown, ShutdownBudgetInSecs};
    use crate::v3_0_0::tls::MinTlsVersion;
    use crate::v3_0_0::tracker_api::HttpApi;
    use crate::v3_0_0::udp_tracker::UdpTracker;
    use crate::validator::{SemanticValidationError, Validator};

    #[cfg(test)]
    fn default_config_toml() -> String {
        r#"[metadata]
                                app = "torrust-tracker"
                                purpose = "configuration"
                                schema_version = "3.0.0"

                                [logging]
                                trace_filter = "info"
                                trace_style = "json"

                                [application.shutdown]
                                deadline_in_secs = 25
                                http_drain_in_secs = 15
                                udp_request_drain_in_secs = 5
                                event_listener_drain_in_secs = 5

                                [core]
                                inactive_peer_cleanup_interval = 600
                                listed = false
                                private = false
                                tracker_usage_statistics = true

                                [core.announce_policy]
                                interval = 120
                                interval_min = 120
                                max_peers_per_announce = 74

                                [core.tracker_policy]
                                max_peer_timeout = 900
                                persistent_torrent_completed_stat = false
                                remove_peerless_torrents = true

                                [udp_tracker_server]
                                ip_bans_reset_interval_in_secs = 86400
                                max_connection_id_errors_per_ip = 10
                                connection_id_validation = "strict"
                                connection_id_minimum_tag_bits = 48
                                connection_id_quantum_in_ms = 1000

                                [health_check_api]
                                bind_address = "127.0.0.1:1313"
        "#
        .lines()
        .map(str::trim_start)
        .collect::<Vec<&str>>()
        .join("\n")
    }

    #[cfg(test)]
    fn default_persisted_config_toml() -> String {
        r#"[application.shutdown]
                                deadline_in_secs = 25
                                event_listener_drain_in_secs = 5
                                http_drain_in_secs = 15
                                udp_request_drain_in_secs = 5

                                [core]
                                inactive_peer_cleanup_interval = 600
                                listed = false
                                private = false
                                tracker_usage_statistics = true

                                [core.announce_policy]
                                interval = 120
                                interval_min = 120
                                max_peers_per_announce = 74

                                [core.tracker_policy]
                                max_peer_timeout = 900
                                persistent_torrent_completed_stat = false
                                remove_peerless_torrents = true

                                [health_check_api]
                                bind_address = "127.0.0.1:1313"

                                [logging]
                                trace_filter = "info"
                                trace_style = "json"

                                [metadata]
                                app = "torrust-tracker"
                                purpose = "configuration"
                                schema_version = "3.0.0"

                                [udp_tracker_server]
                                connection_id_minimum_tag_bits = 48
                                connection_id_quantum_in_ms = 1000
                                connection_id_validation = "strict"
                                ip_bans_reset_interval_in_secs = 86400
                                max_connection_id_errors_per_ip = 10
        "#
        .lines()
        .map(str::trim_start)
        .collect::<Vec<&str>>()
        .join("\n")
    }

    #[test]
    fn configuration_should_have_default_values() {
        let configuration = Configuration::default();

        let toml = toml::to_string(&configuration).expect("Could not encode TOML value");

        assert_eq!(toml, default_config_toml());
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn it_should_deserialize_an_omitted_database_as_none() {
        figment::Jail::expect_with(|_jail| {
            // Arrange
            let info = Info {
                config_toml: Some(
                    r#"
                        [metadata]
                        schema_version = "3.0.0"

                        [logging]
                        trace_filter = "info"

                        [core]
                        listed = false
                        private = false
                    "#
                    .to_string(),
                ),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };

            // Act
            let configuration = Configuration::load(&info).expect("configuration should load");

            // Assert
            assert_eq!(configuration.core.database, None);

            Ok(())
        });
    }

    #[test]
    fn tracker_defaults_should_not_contain_an_external_ip() {
        assert_eq!(HttpTracker::default().network.external_ip, None);
        assert_eq!(UdpTracker::default().network.external_ip, None);
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_deserialize_a_custom_ip_bans_reset_interval() {
        figment::Jail::expect_with(|_jail| {
            let info = Info {
                config_toml: r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"
                    trace_style = "json"

                    [core]
                    listed = false
                    private = false

                    [udp_tracker_server]
                    ip_bans_reset_interval_in_secs = 7200
                "#
                .to_string()
                .into(),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };

            let configuration = Configuration::load(&info).expect("configuration should load");

            assert_eq!(configuration.udp_tracker_server.ip_bans_reset_interval_in_secs.get(), 7200);
            assert_eq!(configuration.logging.trace_style, TraceStyle::Json);

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_apply_one_global_connection_id_error_limit_to_multiple_udp_trackers() {
        figment::Jail::expect_with(|_jail| {
            let info = Info {
                config_toml: r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [udp_tracker_server]
                    max_connection_id_errors_per_ip = 2

                    [[udp_trackers]]
                    bind_address = "127.0.0.1:6969"

                    [[udp_trackers]]
                    bind_address = "127.0.0.1:6970"
                "#
                .to_string()
                .into(),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };

            let configuration = Configuration::load(&info).expect("configuration should load");

            assert_eq!(configuration.udp_tracker_server.max_connection_id_errors_per_ip, 2);
            assert_eq!(configuration.udp_trackers.expect("UDP trackers should deserialize").len(), 2);

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_reject_a_listener_scoped_connection_id_error_limit() {
        figment::Jail::expect_with(|_jail| {
            let info = Info {
                config_toml: r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [[udp_trackers]]
                    bind_address = "127.0.0.1:6969"
                    max_connection_id_errors_per_ip = 2
                "#
                .to_string()
                .into(),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };

            assert!(
                Configuration::load(&info).is_err(),
                "v3 must reject the removed listener-scoped global error limit"
            );

            Ok(())
        });
    }

    fn mandatory_options_toml_with(extra: &str) -> Info {
        Info {
            config_toml: Some(format!(
                "[metadata]\nschema_version = \"3.0.0\"\n\n[logging]\ntrace_filter = \"info\"\n\n[core]\nlisted = false\nprivate = false\n\n{extra}"
            )),
            config_toml_path: String::new(),
            explicit_config_toml_path: None,
        }
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_use_the_default_shutdown_budgets_when_the_application_table_is_omitted() {
        figment::Jail::expect_with(|_jail| {
            // Arrange
            let info = mandatory_options_toml_with("");

            // Act
            let configuration = Configuration::load(&info).expect("configuration should load");

            // Assert
            assert_eq!(configuration.application.shutdown, Shutdown::default());

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_keep_the_default_budgets_that_the_shutdown_table_omits() {
        figment::Jail::expect_with(|_jail| {
            // Arrange
            let info = mandatory_options_toml_with("[application.shutdown]\ndeadline_in_secs = 40\nhttp_drain_in_secs = 30");

            // Act
            let shutdown = Configuration::load(&info)
                .expect("configuration should load")
                .application
                .shutdown;

            // Assert
            assert_eq!(
                (
                    shutdown.deadline_in_secs.get(),
                    shutdown.http_drain_in_secs.get(),
                    shutdown.udp_request_drain_in_secs.get(),
                    shutdown.event_listener_drain_in_secs.get()
                ),
                (40, 30, 5, 5),
                "the configured deadline and HTTP drain, and the default UDP and listener drains"
            );

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_allow_to_override_the_shutdown_deadline_with_an_env_var() {
        figment::Jail::expect_with(|jail| {
            // Arrange
            jail.set_env(
                "TORRUST_TRACKER_CONFIG_OVERRIDE_APPLICATION__SHUTDOWN__DEADLINE_IN_SECS",
                "30",
            );
            let info = mandatory_options_toml_with("");

            // Act
            let shutdown = Configuration::load(&info)
                .expect("configuration should load")
                .application
                .shutdown;

            // Assert
            assert_eq!(shutdown.deadline_in_secs.get(), 30);

            Ok(())
        });
    }

    const REST_API_WITH_TLS: &str =
        "[http_api]\n\n[http_api.tls_config]\nssl_cert_path = \"certificate.pem\"\nssl_key_path = \"private-key.pem\"";

    const HTTP_TRACKER_WITH_TLS: &str = "[[http_trackers]]\n\n[http_trackers.tls_config]\nssl_cert_path = \"certificate.pem\"\nssl_key_path = \"private-key.pem\"";

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_allow_to_override_the_minimum_tls_version_of_the_rest_api_with_a_quoted_env_var() {
        figment::Jail::expect_with(|jail| {
            // Arrange
            jail.set_env(
                "TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__TLS_CONFIG__MIN_TLS_VERSION",
                "\"1.2\"",
            );
            let info = mandatory_options_toml_with(REST_API_WITH_TLS);

            // Act
            let configuration = Configuration::load(&info).expect("configuration should load");

            // Assert
            let tls_config = configuration
                .http_api
                .expect("the REST API should be configured")
                .tls_config
                .expect("the REST API should have a TLS configuration");
            assert_eq!(tls_config.min_tls_version, MinTlsVersion::V1_2);

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_reject_an_unquoted_minimum_tls_version_from_an_env_var_and_name_the_valid_values() {
        figment::Jail::expect_with(|jail| {
            // Arrange: without quotes the environment provider reads `1.2` as a number.
            jail.set_env("TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__TLS_CONFIG__MIN_TLS_VERSION", "1.2");
            let info = mandatory_options_toml_with(REST_API_WITH_TLS);

            // Act
            let error = Configuration::load(&info)
                .expect_err("a number should not be a minimum TLS version")
                .to_string();

            // Assert
            assert!(
                error.contains("\"1.2\"") && error.contains("\"1.3\"") && error.contains("MIN_TLS_VERSION"),
                "the error should name the key and both valid values: {error}"
            );

            Ok(())
        });
    }

    /// An environment override cannot address an item of the `http_trackers` list by its index:
    /// the provider merges the path as a table, and a table is not a list. This holds for every
    /// field of a listener, so an HTTP tracker gets `min_tls_version` from the complete
    /// configuration only (the file or `TORRUST_TRACKER_CONFIG_TOML`).
    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_fail_to_load_when_an_env_var_overrides_the_minimum_tls_version_of_an_http_tracker_by_index() {
        figment::Jail::expect_with(|jail| {
            // Arrange
            jail.set_env(
                "TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_TRACKERS__0__TLS_CONFIG__MIN_TLS_VERSION",
                "\"1.2\"",
            );
            let info = mandatory_options_toml_with(HTTP_TRACKER_WITH_TLS);

            // Act
            let error = Configuration::load(&info)
                .expect_err("an indexed override of a list item should not load")
                .to_string();

            // Assert
            assert!(
                error.contains("expected a sequence")
                    && error.contains("http_trackers")
                    && error.contains("environment variable"),
                "the error should say that the list was given as a table and by which source: {error}"
            );

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_name_the_key_when_a_shutdown_budget_is_zero() {
        figment::Jail::expect_with(|_jail| {
            // Arrange
            let info = mandatory_options_toml_with("[application.shutdown]\ndeadline_in_secs = 0");

            // Act
            let error = Configuration::load(&info)
                .expect_err("a zero deadline must be rejected")
                .to_string();

            // Assert
            assert!(
                error.contains("deadline_in_secs") && error.contains("between 1 and 3600 seconds"),
                "the load error should name the key and the supported range: {error}"
            );

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_reject_an_unknown_key_in_the_shutdown_table() {
        figment::Jail::expect_with(|_jail| {
            // Arrange
            let info = mandatory_options_toml_with("[application.shutdown]\ndrain_in_secs = 5");

            // Act
            let result = Configuration::load(&info);

            // Assert
            assert!(result.is_err(), "a key that is not a shutdown budget must be rejected");

            Ok(())
        });
    }

    #[test]
    fn configuration_should_use_the_default_application_settings_when_deserialized_without_the_application_table() {
        // Arrange
        let mut table = toml::Table::try_from(Configuration::default()).expect("the default configuration should serialize");
        table
            .remove("application")
            .expect("the default configuration serializes an application table");

        // Act
        let configuration: Configuration = table
            .try_into()
            .expect("a configuration without an application table should deserialize");

        // Assert
        assert_eq!(configuration.application, Application::default());
    }

    #[test]
    fn it_should_check_the_shared_quantum_against_every_listener() {
        use std::time::Duration;

        let set_listeners = |lifetime: Duration| {
            let tracker = UdpTracker {
                cookie_lifetime: lifetime.try_into().expect("positive lifetime"),
                ..UdpTracker::default()
            };
            Some(vec![UdpTracker::default(), tracker])
        };
        let mut configuration = Configuration {
            udp_trackers: set_listeners(Duration::from_millis(500)),
            ..Configuration::default()
        };

        let result = configuration.validate();

        assert!(matches!(result, Err(SemanticValidationError::LifetimeBelowQuantum { .. })));

        configuration.udp_tracker_server.connection_id_quantum_in_ms = 500_u64.try_into().expect("half second");
        assert!(configuration.validate().is_ok());

        configuration.udp_trackers = set_listeners(Duration::from_millis(32_767_500));
        assert!(configuration.validate().is_ok());
        configuration.udp_trackers = set_listeners(Duration::new(32_767, 500_000_001));
        let error = configuration.validate().expect_err("seventeen tick bits").to_string();
        for part in [
            "17 tick bits",
            "47 tag bits",
            "connection_id_minimum_tag_bits (48)",
            "Shorten",
            "increase connection_id_quantum_in_ms",
            "lower connection_id_minimum_tag_bits",
        ] {
            assert!(error.contains(part), "{error}");
        }

        configuration.udp_tracker_server.connection_id_minimum_tag_bits = 47_u32.try_into().expect("lower minimum");
        assert!(configuration.validate().is_ok());

        configuration.udp_tracker_server.connection_id_quantum_in_ms = 1_u64.try_into().expect("minimum");
        configuration.udp_trackers = set_listeners(Duration::from_secs(1));
        assert!(configuration.validate().is_ok());
        configuration.udp_tracker_server.connection_id_minimum_tag_bits = 48_u32.try_into().expect("default");
        assert!(configuration.validate().is_err());
    }

    #[test]
    fn it_should_refuse_a_raised_minimum_above_the_default_layout() {
        let mut configuration = Configuration {
            udp_trackers: Some(vec![UdpTracker::default()]),
            ..Configuration::default()
        };
        configuration.udp_tracker_server.connection_id_minimum_tag_bits = 57_u32.try_into().expect("exact tag");

        assert!(configuration.validate().is_ok());

        configuration.udp_tracker_server.connection_id_minimum_tag_bits = 58_u32.try_into().expect("higher minimum");
        let error = configuration.validate().expect_err("only 57 bits").to_string();
        assert!(error.contains("7 tick bits"));
        assert!(error.contains("57 tag bits"));
        assert!(error.contains("connection_id_minimum_tag_bits (58)"));
    }

    #[test]
    fn configuration_validation_should_reject_shutdown_budgets_that_exceed_the_deadline() {
        // Arrange
        let mut configuration = Configuration::default();
        configuration.application.shutdown.http_drain_in_secs =
            ShutdownBudgetInSecs::new(20).expect("20 s is within the supported range");

        // Act
        let result = configuration.validate();

        // Assert
        assert!(
            matches!(
                result,
                Err(SemanticValidationError::ShutdownBudgetsExceedDeadline {
                    slowest_drain_key: "http_drain_in_secs",
                    ..
                })
            ),
            "20 + 5 is not below the default deadline of 25: {result:?}"
        );
    }

    #[test]
    fn configuration_validation_should_accept_the_default_configuration() {
        // Arrange
        let configuration = Configuration::default();

        // Act
        let result = configuration.validate();

        // Assert
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn configuration_should_be_saved_in_a_toml_config_file() {
        // Arrange
        // The directory is removed with the file when the test ends, also when it fails.
        let directory = tempfile::tempdir().expect("a temporary directory can be created");
        let path = directory.path().join("tracker.toml").to_string_lossy().into_owned();

        // Act
        Configuration::default()
            .save_to_file(&path)
            .expect("Could not save configuration to file");

        // Assert
        let contents = fs::read_to_string(&path).expect("Something went wrong reading the file");
        assert_eq!(contents, default_persisted_config_toml());
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_use_the_default_values_when_only_the_mandatory_options_are_provided_by_the_user_via_toml_file() {
        figment::Jail::expect_with(|jail| {
            jail.create_file(
                "tracker.toml",
                r#"
                [metadata]
                schema_version = "3.0.0"

                [logging]
                trace_filter = "info"

                [core]
                listed = false
                private = false
            "#,
            )?;

            let info = Info {
                config_toml: None,
                config_toml_path: "tracker.toml".to_string(),
                explicit_config_toml_path: None,
            };

            let configuration = Configuration::load(&info).expect("Could not load configuration from file");

            assert_eq!(
                toml::to_string(&configuration).expect("default configuration should serialize"),
                default_config_toml()
            );

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn configuration_should_use_the_default_values_when_only_the_mandatory_options_are_provided_by_the_user_via_toml_content() {
        figment::Jail::expect_with(|_jail| {
            let config_toml = r#"
                [metadata]
                schema_version = "3.0.0"

                [logging]
                trace_filter = "info"

                [core]
                listed = false
                private = false
            "#
            .to_string();

            let info = Info {
                config_toml: Some(config_toml),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };

            let configuration = Configuration::load(&info).expect("Could not load configuration from file");

            assert_eq!(
                toml::to_string(&configuration).expect("default configuration should serialize"),
                default_config_toml()
            );

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn default_configuration_could_be_overwritten_from_a_single_env_var_with_toml_contents() {
        figment::Jail::expect_with(|_jail| {
            let config_toml = r#"
                [metadata]
                schema_version = "3.0.0"

                [logging]
                trace_filter = "info"

                [core]
                listed = false
                private = false

                [core.database]
                path = "OVERWRITTEN DEFAULT DB PATH"
            "#
            .to_string();

            let info = Info {
                config_toml: Some(config_toml),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };

            let configuration = Configuration::load(&info).expect("Could not load configuration from file");

            assert_eq!(
                configuration.core.database,
                Some(crate::v3_0_0::database::Database::Sqlite3 {
                    path: "OVERWRITTEN DEFAULT DB PATH".to_string(),
                })
            );

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn default_configuration_could_be_overwritten_from_a_toml_config_file() {
        figment::Jail::expect_with(|jail| {
            jail.create_file(
                "tracker.toml",
                r#"
                [metadata]
                schema_version = "3.0.0"

                [logging]
                trace_filter = "info"

                [core]
                listed = false
                private = false

                [core.database]
                path = "OVERWRITTEN DEFAULT DB PATH"
            "#,
            )?;

            let info = Info {
                config_toml: None,
                config_toml_path: "tracker.toml".to_string(),
                explicit_config_toml_path: None,
            };

            let configuration = Configuration::load(&info).expect("Could not load configuration from file");

            assert_eq!(
                configuration.core.database,
                Some(crate::v3_0_0::database::Database::Sqlite3 {
                    path: "OVERWRITTEN DEFAULT DB PATH".to_string(),
                })
            );

            Ok(())
        });
    }

    #[test]
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn network_database_configuration_should_not_merge_the_sqlite_default_path() {
        figment::Jail::expect_with(|_jail| {
            for (driver, host, default_port) in [("mysql", "mysql", 3306), ("postgresql", "postgres", 5432)] {
                let info = Info {
                    config_toml: Some(format!(
                        r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [core.database]
                    driver = "{driver}"
                    host = "{host}"
                    user = "db_user"
                    password = "db_password"
                    database = "torrust_tracker"

                    [core.database.tls]
                    mode = "disabled"
                    "#
                    )),
                    config_toml_path: String::new(),
                    explicit_config_toml_path: None,
                };

                let configuration = Configuration::load(&info).expect("network database configuration should load");

                let expected_connection = ConnectionInfo {
                    host: host.to_string(),
                    port: default_port,
                    user: "db_user".to_string(),
                    password: SecretString::from("db_password"),
                    database: "torrust_tracker".to_string(),
                    tls: TlsMode::Disabled.into(),
                };
                let expected_database = if driver == "mysql" {
                    Database::MySQL(expected_connection)
                } else {
                    Database::PostgreSQL(expected_connection)
                };

                assert_eq!(configuration.core.database, Some(expected_database));
            }

            Ok(())
        });
    }

    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    #[test]
    fn environment_variables_should_supply_the_tls_table_of_a_network_database() {
        figment::Jail::expect_with(|jail| {
            // Arrange
            jail.clear_env();
            jail.set_env("TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__MODE", "verify_ca");
            jail.set_env(
                "TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__TLS__CA_CERT_PATH",
                "/etc/db-ca.pem",
            );
            let info = Info {
                config_toml: Some(
                    r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [core.database]
                    driver = "mysql"
                    host = "mysql"
                    user = "db_user"
                    password = "db_password"
                    database = "torrust_tracker"
                    "#
                    .to_string(),
                ),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };

            // Act
            let configuration = Configuration::load(&info).expect("the override should supply the mode");

            // Assert
            let Some(Database::MySQL(connection)) = configuration.core.database else {
                panic!("MySQL was configured");
            };
            assert_eq!(
                connection.tls,
                DatabaseTls::new(TlsMode::VerifyCa, Some("/etc/db-ca.pem".into())).expect("valid TLS settings")
            );

            Ok(())
        });
    }

    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    #[test]
    fn configuration_should_allow_to_overwrite_the_default_tracker_api_token_for_admin_with_an_env_var() {
        figment::Jail::expect_with(|jail| {
            jail.set_env("TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN", "NewToken");

            let info = Info {
                config_toml: Some(default_config_toml()),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };

            let configuration = Configuration::load(&info).expect("Could not load configuration from file");

            let formatted = format!("{:?}", configuration.http_api.unwrap().access_tokens);

            assert!(formatted.contains("SecretBox<str>([REDACTED])"));
            assert!(!formatted.contains("NewToken"));

            Ok(())
        });
    }

    #[test]
    fn configuration_json_output_should_redact_access_tokens() {
        let token = "v3-token-only-for-json-redaction-test";
        let mut configuration = Configuration::default();
        let mut http_api = HttpApi::default();
        http_api.add_token("admin", token);
        configuration.http_api = Some(http_api);

        let json = configuration.to_redacted_json();

        assert!(json.contains("\"***\""));
        assert!(!json.contains(token));
    }

    #[test]
    fn persisted_configuration_toml_should_include_access_tokens() {
        let token = "v3-token-only-for-toml-persistence-test";
        let mut configuration = Configuration::default();
        let mut http_api = HttpApi::default();
        http_api.add_token("admin", token);
        configuration.http_api = Some(http_api);

        let toml = configuration.serialize_toml_for_persistence();

        assert!(toml.contains("[http_api.access_tokens]"));
        assert!(toml.contains(token));
    }

    #[test]
    fn persisted_configuration_toml_should_include_database_password() {
        // Arrange
        let password = "v3-database-password-only-for-toml-persistence-test";
        let mut configuration = Configuration::default();
        configuration.core.database = Some(Database::MySQL(ConnectionInfo {
            host: "mysql".to_string(),
            port: 3306,
            user: "db_user".to_string(),
            password: SecretString::from(password),
            database: "torrust_tracker".to_string(),
            tls: TlsMode::Disabled.into(),
        }));

        // Act
        let toml = configuration.serialize_toml_for_persistence();

        // Assert
        assert!(toml.contains("[core.database]"));
        assert!(toml.contains(password));
    }

    #[test]
    fn persisted_configuration_toml_should_round_trip_network_database_passwords() {
        // Arrange
        let password = "v3-database-password-only-for-round-trip-test";

        // Act and assert
        for database in [
            Database::MySQL(ConnectionInfo {
                host: "mysql".to_string(),
                port: 3307,
                user: "mysql_user".to_string(),
                password: SecretString::from(password),
                database: "mysql_database".to_string(),
                tls: TlsMode::Required.into(),
            }),
            Database::PostgreSQL(ConnectionInfo {
                host: "postgres".to_string(),
                port: 5433,
                user: "postgres_user".to_string(),
                password: SecretString::from(password),
                database: "postgres_database".to_string(),
                tls: DatabaseTls::new(TlsMode::VerifyFull, Some("/etc/db-ca.pem".into())).expect("valid TLS settings"),
            }),
        ] {
            let mut configuration = Configuration::default();
            configuration.core.database = Some(database);

            let persisted = configuration.serialize_toml_for_persistence();
            let loaded: Configuration = toml::from_str(&persisted).expect("persisted configuration should deserialize");

            assert_eq!(loaded.core.database, configuration.core.database);
        }
    }

    #[test]
    fn it_should_persist_an_absent_database_without_a_database_table() {
        // Arrange
        let configuration = Configuration::default();

        // Act
        let toml = configuration.serialize_toml_for_persistence();
        let loaded: Configuration = toml::from_str(&toml).expect("persisted configuration should deserialize");

        // Assert
        assert!(!toml.contains("[core.database]"));
        assert_eq!(loaded.core.database, None);
    }

    #[test]
    fn external_ip_should_reject_unspecified_ipv4_address() {
        let result = ExternalIp::try_from(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        assert!(result.is_err());
    }

    #[test]
    fn external_ip_should_reject_unspecified_ipv6_address() {
        let result = ExternalIp::try_from(IpAddr::V6(Ipv6Addr::UNSPECIFIED));
        assert!(result.is_err());
    }

    #[test]
    fn external_ip_should_accept_valid_ipv4_address() {
        let result = ExternalIp::try_from(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 5)));
        assert!(result.is_ok());
    }

    #[test]
    fn external_ip_should_parse_from_str() {
        let ip: Result<ExternalIp, _> = "203.0.113.5".parse();
        assert!(ip.is_ok());
        let ip: Result<ExternalIp, _> = "0.0.0.0".parse();
        assert!(ip.is_err());
        let ip: Result<ExternalIp, _> = "::".parse();
        assert!(ip.is_err());
    }

    #[cfg(test)]
    mod deserialization {
        use std::net::{IpAddr, Ipv4Addr};

        use figment::Jail;

        use crate::Info;
        use crate::v3_0_0::Configuration;

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn it_should_deserialize_network_settings_from_a_http_tracker_network_block() {
            Jail::expect_with(|jail| {
                jail.create_file(
                    "tracker.toml",
                    r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [[http_trackers]]
                    bind_address = "127.0.0.1:7070"

                    [http_trackers.network]
                    external_ip = "203.0.113.5"
                    on_reverse_proxy = true
                    ipv6_v6only = true
                "#,
                )?;

                let info = Info {
                    config_toml: None,
                    config_toml_path: "tracker.toml".to_string(),
                    explicit_config_toml_path: None,
                };

                let config = Configuration::load(&info).expect("Should load config");
                let network = &config.http_trackers.expect("HTTP tracker should be configured")[0].network;
                assert_eq!(
                    network.external_ip,
                    Some(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 5)).try_into().expect("valid IP"))
                );
                assert!(network.on_reverse_proxy, "on_reverse_proxy should be true");
                assert!(network.ipv6_v6only, "ipv6_v6only should be true");

                Ok(())
            });
        }

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn it_should_deserialize_network_settings_from_a_udp_tracker_network_block() {
            Jail::expect_with(|jail| {
                jail.create_file(
                    "tracker.toml",
                    r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [[udp_trackers]]
                    bind_address = "127.0.0.1:6969"

                    [udp_trackers.network]
                    external_ip = "203.0.113.5"
                    on_reverse_proxy = true
                    ipv6_v6only = true
                "#,
                )?;

                let info = Info {
                    config_toml: None,
                    config_toml_path: "tracker.toml".to_string(),
                    explicit_config_toml_path: None,
                };

                let config = Configuration::load(&info).expect("Should load config");
                let network = &config.udp_trackers.expect("UDP tracker should be configured")[0].network;
                assert_eq!(
                    network.external_ip,
                    Some(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 5)).try_into().expect("valid IP"))
                );
                assert!(network.on_reverse_proxy, "on_reverse_proxy should be true");
                assert!(network.ipv6_v6only, "ipv6_v6only should be true");

                Ok(())
            });
        }

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn it_should_use_safe_network_defaults_when_the_network_block_is_omitted() {
            Jail::expect_with(|jail| {
                jail.create_file(
                    "tracker.toml",
                    r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [[http_trackers]]
                    bind_address = "127.0.0.1:7070"

                    [[udp_trackers]]
                    bind_address = "127.0.0.1:6969"
                "#,
                )?;

                let info = Info {
                    config_toml: None,
                    config_toml_path: "tracker.toml".to_string(),
                    explicit_config_toml_path: None,
                };

                let configuration = Configuration::load(&info).expect("configuration should load");
                let http_network = &configuration.http_trackers.expect("HTTP tracker should be configured")[0].network;
                let udp_network = &configuration.udp_trackers.expect("UDP tracker should be configured")[0].network;

                assert_eq!(http_network.external_ip, None);
                assert!(!http_network.on_reverse_proxy);
                assert!(!http_network.ipv6_v6only);
                assert_eq!(udp_network, http_network);

                Ok(())
            });
        }

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn it_should_reject_the_removed_core_network_layout() {
            Jail::expect_with(|jail| {
                jail.create_file(
                    "tracker.toml",
                    r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [core.net]
                    external_ip = "203.0.113.5"
                "#,
                )?;

                let info = Info {
                    config_toml: None,
                    config_toml_path: "tracker.toml".to_string(),
                    explicit_config_toml_path: None,
                };

                let result = Configuration::load(&info);
                assert!(result.is_err(), "v3 must reject the removed core.net layout");

                Ok(())
            });
        }

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn it_should_reject_the_removed_flat_tracker_ipv6_v6only_field() {
            Jail::expect_with(|jail| {
                jail.create_file(
                    "tracker.toml",
                    r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [[http_trackers]]
                    bind_address = "127.0.0.1:7070"
                    ipv6_v6only = true
                "#,
                )?;

                let info = Info {
                    config_toml: None,
                    config_toml_path: "tracker.toml".to_string(),
                    explicit_config_toml_path: None,
                };

                let result = Configuration::load(&info);
                assert!(result.is_err(), "v3 must reject the removed flat ipv6_v6only field");

                Ok(())
            });
        }

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn it_should_reject_the_removed_flat_udp_tracker_ipv6_v6only_field() {
            Jail::expect_with(|jail| {
                jail.create_file(
                    "tracker.toml",
                    r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [[udp_trackers]]
                    bind_address = "127.0.0.1:6969"
                    ipv6_v6only = true
                "#,
                )?;

                let info = Info {
                    config_toml: None,
                    config_toml_path: "tracker.toml".to_string(),
                    explicit_config_toml_path: None,
                };

                let result = Configuration::load(&info);
                assert!(result.is_err(), "v3 must reject the removed flat ipv6_v6only field");

                Ok(())
            });
        }
    }

    /// How the loader reads a value, which is the behavior of `figment` and of its TOML parser.
    ///
    /// These tests pin it, so an upgrade that changes what a configuration means is noticed.
    mod reading_values {
        use crate::Info;
        use crate::v3_0_0::Configuration;
        use crate::v3_0_0::database::Database;

        /// Loads the mandatory options followed by `options_toml`, with only these environment
        /// overrides.
        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        fn load(options_toml: &str, overrides: &[(&str, &str)]) -> Configuration {
            let config_toml = format!(
                r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    {options_toml}
                "#
            );
            let mut configuration = None;

            figment::Jail::expect_with(|jail| {
                jail.clear_env();
                for (option, value) in overrides {
                    jail.set_env(format!("TORRUST_TRACKER_CONFIG_OVERRIDE_{option}"), value);
                }
                let info = Info {
                    config_toml: Some(config_toml),
                    config_toml_path: String::new(),
                    explicit_config_toml_path: None,
                };
                configuration = Some(Configuration::load(&info).expect("the configuration should load"));
                Ok(())
            });

            configuration.expect("the jail should have run the load")
        }

        #[test]
        fn it_should_read_brackets_with_only_a_space_as_an_empty_list_when_they_come_from_an_override() {
            let configuration = load("", &[("HTTP_TRACKERS", "[ ]")]);

            assert_eq!(configuration.http_trackers, Some(vec![]));
        }

        #[test]
        fn it_should_remove_the_surrounding_whitespace_of_a_string_when_it_comes_from_an_override() {
            let configuration = load("", &[("CORE__DATABASE__PATH", "  ./tracker one.db  ")]);

            assert_eq!(
                configuration.core.database,
                Some(Database::Sqlite3 {
                    path: "./tracker one.db".to_string()
                })
            );
        }

        #[test]
        fn it_should_keep_the_surrounding_whitespace_of_a_string_when_the_override_quotes_it() {
            let configuration = load("", &[("CORE__DATABASE__PATH", "\"  ./tracker one.db  \"")]);

            assert_eq!(
                configuration.core.database,
                Some(Database::Sqlite3 {
                    path: "  ./tracker one.db  ".to_string()
                })
            );
        }

        #[test]
        fn it_should_keep_an_access_token_label_whole_when_it_holds_a_dot() {
            let configuration = load("[http_api.access_tokens]\n\"ci.bot\" = \"TestToken\"", &[]);

            let access_tokens = configuration
                .http_api
                .expect("the REST API should be configured")
                .access_tokens;
            assert!(
                access_tokens.contains_key("ci.bot"),
                "the labels should hold `ci.bot`: {:?}",
                access_tokens.keys()
            );
        }

        #[test]
        fn it_should_accept_an_inline_table_that_spans_lines_which_toml_1_1_allows() {
            let configuration = load("announce_policy = {\n    interval = 1399,\n}", &[]);

            assert_eq!(configuration.core.announce_policy.interval.get(), 1399);
        }
    }

    mod smoke {
        use crate::Info;
        use crate::v3_0_0::Configuration;

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn v3_configuration_should_load_when_schema_version_is_3_0_0() {
            figment::Jail::expect_with(|_jail| {
                let config_toml = r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false
                "#
                .to_string();

                let info = Info {
                    config_toml: Some(config_toml),
                    config_toml_path: String::new(),
                    explicit_config_toml_path: None,
                };

                let result = Configuration::load(&info);
                assert!(result.is_ok(), "v3 configuration should load with schema_version 3.0.0");

                Ok(())
            });
        }

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn v3_configuration_should_reject_schema_version_2_0_0() {
            figment::Jail::expect_with(|_jail| {
                let config_toml = r#"
                    [metadata]
                    schema_version = "2.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false
                "#
                .to_string();

                let info = Info {
                    config_toml: Some(config_toml),
                    config_toml_path: String::new(),
                    explicit_config_toml_path: None,
                };

                let result = Configuration::load(&info);
                assert!(result.is_err(), "v3 configuration should reject schema_version 2.0.0");

                Ok(())
            });
        }

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        fn load_error_for_announce_policy(announce_policy_toml: &str) -> String {
            let config_toml = format!(
                r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [core.announce_policy]
                    {announce_policy_toml}
                "#
            );

            let mut message = String::new();

            figment::Jail::expect_with(|_jail| {
                let info = Info {
                    config_toml: Some(config_toml),
                    config_toml_path: String::new(),
                    explicit_config_toml_path: None,
                };

                message = Configuration::load(&info)
                    .expect_err("an announce interval above i32::MAX should be rejected")
                    .to_string();

                Ok(())
            });

            message
        }

        #[test]
        fn it_should_reject_an_announce_interval_above_the_i32_maximum_naming_the_field_value_and_limit() {
            let message = load_error_for_announce_policy("interval = 2147483648");

            assert!(
                message.contains(r#"core.announce_policy.interval""#),
                "the error should name the field: {message}"
            );
            assert!(message.contains("2147483648"), "the error should name the value: {message}");
            assert!(message.contains("2147483647"), "the error should name the limit: {message}");
        }

        #[allow(
            clippy::result_large_err,
            reason = "figment::Jail::expect_with requires the framework Result callback type"
        )]
        #[test]
        fn it_should_accept_the_i32_maximum_for_both_announce_intervals() {
            figment::Jail::expect_with(|_jail| {
                let config_toml = r#"
                    [metadata]
                    schema_version = "3.0.0"

                    [logging]
                    trace_filter = "info"

                    [core]
                    listed = false
                    private = false

                    [core.announce_policy]
                    interval = 2147483647
                    interval_min = 2147483647
                "#
                .to_string();

                let info = Info {
                    config_toml: Some(config_toml),
                    config_toml_path: String::new(),
                    explicit_config_toml_path: None,
                };

                let configuration = Configuration::load(&info).expect("i32::MAX seconds should be accepted");

                assert_eq!(configuration.core.announce_policy.interval.get(), 2_147_483_647);
                assert_eq!(configuration.core.announce_policy.interval_min.get(), 2_147_483_647);

                Ok(())
            });
        }

        #[test]
        fn it_should_reject_a_minimum_announce_interval_above_the_i32_maximum_naming_the_field_value_and_limit() {
            let message = load_error_for_announce_policy("interval_min = 2147483648");

            assert!(
                message.contains(r#"core.announce_policy.interval_min""#),
                "the error should name the field: {message}"
            );
            assert!(message.contains("2147483648"), "the error should name the value: {message}");
            assert!(message.contains("2147483647"), "the error should name the limit: {message}");
        }
    }
}
