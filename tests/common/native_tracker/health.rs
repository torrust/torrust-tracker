//! Probes and parses tracker endpoint logs without owning process or I/O task resources.
//!
//! Readiness policy and deadlines remain with the running tracker lifecycle.

use std::net::SocketAddr;

use torrust_tracker_axum_health_check_api_server::resources::Report;

const STARTED_ON_PREFIX: &str = "Started on: http://";
const UDP_STARTED_ON_PREFIX: &str = "Started on: udp://";
const HEALTH_CHECK_LOG_TARGET: &str = "HEALTH CHECK API";

/// A deadline-bounded client for the tracker health-check endpoint.
pub(super) struct HealthCheckClient {
    pub(super) address: SocketAddr,
    client: reqwest::Client,
}

impl HealthCheckClient {
    pub(super) fn new(address: SocketAddr) -> Self {
        Self {
            address,
            client: reqwest::Client::new(),
        }
    }

    pub(super) async fn probe(&self, deadline: tokio::time::Instant) -> Result<HealthCheckProbe, HealthCheckProbeError> {
        let health_check_url = format!("http://{}/health_check", self.address); // DevSkim: ignore DS137138
        let response = match tokio::time::timeout_at(deadline, self.client.get(health_check_url).send()).await {
            Ok(Ok(response)) => response,
            Ok(Err(_)) => return Ok(HealthCheckProbe::Unavailable),
            Err(_) => return Err(HealthCheckProbeError::TimedOut),
        };

        if !response.status().is_success() {
            return Err(HealthCheckProbeError::UnexpectedHttpStatus(response.status()));
        }

        let report = match tokio::time::timeout_at(deadline, response.json::<Report>()).await {
            Ok(Ok(report)) => report,
            Ok(Err(error)) => return Err(HealthCheckProbeError::InvalidReport(error.to_string())),
            Err(_) => return Err(HealthCheckProbeError::TimedOut),
        };

        Ok(HealthCheckProbe::Report(report))
    }
}

pub(super) enum HealthCheckProbe {
    Unavailable,
    Report(Report),
}

pub(super) enum HealthCheckProbeError {
    TimedOut,
    UnexpectedHttpStatus(reqwest::StatusCode),
    InvalidReport(String),
}

pub(super) fn parse_health_check_address(line: &str) -> Option<SocketAddr> {
    parse_started_address(line, HEALTH_CHECK_LOG_TARGET)
}

/// Extracts the address a service logged as `Started on: http://<address>` under `log_target`.
pub(super) fn parse_started_address(line: &str, log_target: &str) -> Option<SocketAddr> {
    parse_address_after(line, log_target, STARTED_ON_PREFIX)
}

/// Extracts the address the UDP tracker logged as `Started on: udp://<address>`.
// Only the statistics-disabled binary starts a UDP tracker.
#[allow(dead_code)]
pub(super) fn parse_started_udp_address(line: &str) -> Option<SocketAddr> {
    parse_address_after(line, "UDP TRACKER", UDP_STARTED_ON_PREFIX)
}

fn parse_address_after(line: &str, log_target: &str, prefix: &str) -> Option<SocketAddr> {
    let record: serde_json::Value = serde_json::from_str(line).ok()?;
    if record["target"] != log_target {
        return None;
    }
    let address = record["message"].as_str()?.strip_prefix(prefix)?;
    address.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{parse_health_check_address, parse_started_address};

    fn record(target: &str, message: &str) -> String {
        serde_json::json!({
            "timestamp": "2026-09-02T10:20:22.000000Z",
            "level": "INFO",
            "kind": "log",
            "target": target,
            "message": message,
        })
        .to_string()
    }

    #[test]
    fn it_should_extract_the_assigned_address_of_the_service_named_by_the_log_target() {
        // Arrange
        let line = record("HTTP TRACKER", "Started on: http://127.0.0.1:43210");

        // Act
        let address = parse_started_address(&line, "HTTP TRACKER");

        // Assert
        assert_eq!(
            address.expect("HTTP tracker address should parse").to_string(),
            "127.0.0.1:43210"
        );
    }

    #[test]
    fn it_should_extract_the_assigned_health_check_address_from_its_startup_log() {
        // Arrange
        let line = record("HEALTH CHECK API", "Started on: http://127.0.0.1:43210");

        // Act
        let address = parse_health_check_address(&line);

        // Assert
        assert_eq!(
            address.expect("health-check address should parse").to_string(),
            "127.0.0.1:43210"
        );
    }

    #[test]
    fn it_should_reject_non_health_check_startup_logs() {
        // Arrange
        let lines = [
            record("HTTP TRACKER", "Started on: http://127.0.0.1:43210"),
            record("HEALTH CHECK API", "Listening on: http://127.0.0.1:43210"),
            record("HEALTH CHECK API", "Started on: http://not-an-address"), // DevSkim: ignore DS137138
            "2026-09-02T10:20:22Z  INFO HEALTH CHECK API: Started on: http://127.0.0.1:43210".to_owned(),
        ];

        // Act and Assert
        for line in lines {
            assert_eq!(
                parse_health_check_address(&line),
                None,
                "line should not provide a health-check address: {line}"
            );
        }
    }
}
