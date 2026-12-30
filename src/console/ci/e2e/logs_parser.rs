//! Utilities to parse Torrust Tracker logs.
//!
//! The tracker writes one JSON record per line on stderr (see the ADR
//! `20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`), so the parser reads
//! records, not text: a line that is not a JSON object is ignored.
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use torrust_server_lib::logging::STARTED_ON;
use torrust_tracker_axum_health_check_api_server::HEALTH_CHECK_API_LOG_TARGET;
use torrust_tracker_axum_http_server::HTTP_TRACKER_LOG_TARGET;
use torrust_tracker_udp_core::UDP_TRACKER_LOG_TARGET;

const INFO_THRESHOLD: &str = "INFO";

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct RunningServices {
    pub udp_trackers: Vec<String>,
    pub http_trackers: Vec<String>,
    pub health_checks: Vec<String>,
}

impl RunningServices {
    /// It parses the tracker logs to extract the running services.
    ///
    /// For example, from these records (shortened here to the keys that matter):
    ///
    /// ```text
    /// {"timestamp":"…","level":"INFO","kind":"log","target":"UDP TRACKER","message":"Started on: udp://0.0.0.0:6969"}
    /// {"timestamp":"…","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"Started on: http://0.0.0.0:7070"}
    /// {"timestamp":"…","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"Started on: http://127.0.0.1:1313"}
    /// ```
    ///
    /// It would extract these services:
    ///
    /// ```json
    /// {
    ///   "udp_trackers": [
    ///     "127.0.0.1:6969"
    ///    ],
    ///    "http_trackers": [
    ///      "http://127.0.0.1:7070"
    ///    ],
    ///    "health_checks": [
    ///      "http://127.0.0.1:1313/health_check"
    ///    ]
    /// }
    /// ```
    ///
    /// A line that does not hold a JSON object is ignored. A line that a log collector prefixed
    /// (for example `docker compose logs` writes `service  | {...}`) is read from its first `{`.
    ///
    /// # Panics
    ///
    /// Will panic if the regular expression to parse the services can't be compiled, or if the logs
    /// are not empty but none of their lines is a JSON record: the format or the stream of the logs
    /// changed, and an empty list of services would hide it.
    #[must_use]
    pub fn parse_from_logs(logs: &str) -> Self {
        let mut udp_trackers: Vec<String> = Vec::new();
        let mut http_trackers: Vec<String> = Vec::new();
        let mut health_checks: Vec<String> = Vec::new();

        let udp_re = Regex::new(&format!("^{STARTED_ON}: {}", r"udp://([0-9.]+:[0-9]+)")).unwrap();
        let http_re = Regex::new(&format!("^{STARTED_ON}: {}", r"(https?://[0-9.]+:[0-9]+)")).unwrap(); // DevSkim: ignore DS137138
        let health_re = Regex::new(&format!("^{STARTED_ON}: {}", r"(https?://[0-9.]+:[0-9]+)")).unwrap(); // DevSkim: ignore DS137138

        let mut records_read = 0_usize;

        for line in logs.lines() {
            let Some(record) = Self::parse_record(line) else {
                continue;
            };
            records_read += 1;

            let (Some(level), Some(target), Some(message)) = (
                record.get("level").and_then(Value::as_str),
                record.get("target").and_then(Value::as_str),
                record.get("message").and_then(Value::as_str),
            ) else {
                continue;
            };

            if level != INFO_THRESHOLD {
                continue;
            }

            if target == UDP_TRACKER_LOG_TARGET {
                if let Some(captures) = udp_re.captures(message) {
                    let address = Self::replace_wildcard_ip_with_localhost(&captures[1]);
                    udp_trackers.push(address);
                }
            } else if target == HTTP_TRACKER_LOG_TARGET {
                if let Some(captures) = http_re.captures(message) {
                    let address = Self::replace_wildcard_ip_with_localhost(&captures[1]);
                    http_trackers.push(address);
                }
            } else if target == HEALTH_CHECK_API_LOG_TARGET
                && let Some(captures) = health_re.captures(message)
            {
                let address = format!("{}/health_check", Self::replace_wildcard_ip_with_localhost(&captures[1]));
                health_checks.push(address);
            }
        }

        assert!(
            records_read > 0 || logs.trim().is_empty(),
            "the logs are not empty but none of their lines is a JSON record, so the format or the stream of the tracker logs changed; logs:\n{logs}"
        );

        Self {
            udp_trackers,
            http_trackers,
            health_checks,
        }
    }

    /// The JSON object that a line holds, read from its first `{`.
    fn parse_record(line: &str) -> Option<Value> {
        let start = line.find('{')?;
        serde_json::from_str::<Value>(&line[start..]).ok().filter(Value::is_object)
    }

    fn replace_wildcard_ip_with_localhost(address: &str) -> String {
        address.replace("0.0.0.0", "127.0.0.1")
    }
}

/// The lines of a log text that are not a JSON object.
///
/// The global CLI output contract allows nothing but NDJSON on the daemon's stderr, so this is
/// strict, unlike [`RunningServices::parse_from_logs`]: a line that a log collector prefixed is
/// returned too. Blank lines are ignored.
#[must_use]
pub fn non_json_lines(logs: &str) -> Vec<&str> {
    logs.lines()
        .filter(|line| !line.trim().is_empty())
        .filter(|line| !serde_json::from_str::<Value>(line).is_ok_and(|value| value.is_object()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(level: &str, target: &str, message: &str) -> String {
        serde_json::json!({
            "timestamp": "2024-06-10T16:07:39.990205Z",
            "level": level,
            "kind": "log",
            "target": target,
            "message": message,
        })
        .to_string()
    }

    #[test]
    fn it_should_parse_from_logs_with_valid_logs() {
        let logs = [
            record("INFO", "torrust_tracker::bootstrap::logging", "Logging initialized"),
            record("INFO", "UDP TRACKER", "Starting on: udp://0.0.0.0:6969"),
            record("INFO", "UDP TRACKER", "Started on: udp://0.0.0.0:6969"),
            record("INFO", "torrust_tracker::bootstrap::jobs", "TLS not enabled"),
            record("INFO", "HTTP TRACKER", "Started on: http://0.0.0.0:7070"),
            record("INFO", "API", "Started on: http://127.0.0.1:1212"),
            record("INFO", "HEALTH CHECK API", "Started on: http://127.0.0.1:1313"),
        ]
        .join("\n");

        let running_services = RunningServices::parse_from_logs(&logs);

        assert_eq!(running_services.udp_trackers, vec!["127.0.0.1:6969"]);
        assert_eq!(running_services.http_trackers, vec!["http://127.0.0.1:7070"]);
        assert_eq!(running_services.health_checks, vec!["http://127.0.0.1:1313/health_check"]);
    }

    #[test]
    fn it_should_read_a_record_that_a_log_collector_prefixed() {
        let logs = format!(
            "tracker  | {}",
            record("INFO", "UDP TRACKER", "Started on: udp://0.0.0.0:6969")
        );

        let running_services = RunningServices::parse_from_logs(&logs);

        assert_eq!(running_services.udp_trackers, vec!["127.0.0.1:6969"]);
    }

    #[test]
    fn it_should_ignore_a_line_that_is_not_a_json_record() {
        let logs = format!(
            "2024-06-10T16:07:39.990255Z  INFO UDP TRACKER: Started on: udp://0.0.0.0:6868\nnot a record\n{{\"truncated\":\n{}",
            record("INFO", "UDP TRACKER", "Started on: udp://0.0.0.0:6969")
        );

        let running_services = RunningServices::parse_from_logs(&logs);

        assert_eq!(running_services.udp_trackers, vec!["127.0.0.1:6969"]);
    }

    #[test]
    #[should_panic(expected = "none of their lines is a JSON record")]
    fn it_should_fail_when_the_logs_are_not_empty_but_hold_no_json_record() {
        let logs = "2024-06-10T16:07:39.990255Z  INFO UDP TRACKER: Started on: udp://0.0.0.0:6969";

        let _running_services = RunningServices::parse_from_logs(logs);
    }

    #[test]
    fn it_should_find_no_service_in_empty_logs() {
        let running_services = RunningServices::parse_from_logs("  \n");

        assert_eq!(running_services.udp_trackers, Vec::<String>::new());
    }

    #[test]
    fn it_should_ignore_a_record_that_is_not_at_the_info_level() {
        let logs = record("DEBUG", "UDP TRACKER", "Started on: udp://0.0.0.0:6969");

        let running_services = RunningServices::parse_from_logs(&logs);

        assert_eq!(running_services.udp_trackers, Vec::<String>::new());
    }

    #[test]
    fn it_should_ignore_a_record_whose_message_only_mentions_the_address() {
        let logs = record("INFO", "UDP TRACKER", "Not Started on: udp://0.0.0.0:6969");

        let running_services = RunningServices::parse_from_logs(&logs);

        assert_eq!(running_services.udp_trackers, Vec::<String>::new());
    }

    #[test]
    fn it_should_ignore_logs_with_no_matching_lines() {
        let logs = record("INFO", "Other Service", "Started on: 0.0.0.0:7070");

        let running_services = RunningServices::parse_from_logs(&logs);

        assert_eq!(running_services.udp_trackers, Vec::<String>::new());
        assert_eq!(running_services.http_trackers, Vec::<String>::new());
        assert_eq!(running_services.health_checks, Vec::<String>::new());
    }

    #[test]
    fn it_should_parse_multiple_services() {
        let logs = [
            record("INFO", "UDP TRACKER", "Starting on: udp://0.0.0.0:6868"),
            record("INFO", "UDP TRACKER", "Started on: udp://0.0.0.0:6868"),
            String::new(),
            record("INFO", "UDP TRACKER", "Starting on: udp://0.0.0.0:6969"),
            record("INFO", "UDP TRACKER", "Started on: udp://0.0.0.0:6969"),
        ]
        .join("\n");

        let running_services = RunningServices::parse_from_logs(&logs);

        assert_eq!(running_services.udp_trackers, vec!["127.0.0.1:6868", "127.0.0.1:6969"]);
    }

    #[test]
    fn it_should_find_no_non_json_line_when_every_line_is_a_record() {
        // Arrange
        let logs = format!(
            "{}\n\n{}\n",
            record("INFO", "UDP TRACKER", "Started on: udp://0.0.0.0:6969"),
            record("INFO", "HTTP TRACKER", "Started on: http://0.0.0.0:7070")
        );

        // Act
        let lines = non_json_lines(&logs);

        // Assert
        assert_eq!(lines, Vec::<&str>::new());
    }

    #[test]
    fn it_should_find_the_lines_of_a_shell_trace() {
        // Arrange
        let logs = format!(
            "+ exec /bin/su-exec torrust /usr/bin/torrust-tracker\n{}\n",
            record("INFO", "UDP TRACKER", "Started on: udp://0.0.0.0:6969")
        );

        // Act
        let lines = non_json_lines(&logs);

        // Assert
        assert_eq!(lines, vec!["+ exec /bin/su-exec torrust /usr/bin/torrust-tracker"]);
    }

    #[test]
    fn it_should_not_accept_a_record_that_a_log_collector_prefixed_as_a_json_line() {
        // Arrange
        let logs = r#"tracker  | {"level":"INFO"}"#;

        // Act
        let lines = non_json_lines(logs);

        // Assert
        assert_eq!(lines, vec![logs]);
    }

    #[test]
    fn it_should_not_accept_json_that_is_not_an_object_as_a_json_line() {
        // Arrange
        let logs = "[1,2]\n\"text\"";

        // Act
        let lines = non_json_lines(logs);

        // Assert
        assert_eq!(lines, vec!["[1,2]", "\"text\""]);
    }

    #[test]
    fn it_should_find_no_non_json_line_in_empty_logs() {
        // Arrange
        let logs = "  \n";

        // Act
        let lines = non_json_lines(logs);

        // Assert
        assert_eq!(lines, Vec::<&str>::new());
    }

    #[test]
    fn it_should_replace_wildcard_ip_with_localhost() {
        let address = "0.0.0.0:8080";
        assert_eq!(RunningServices::replace_wildcard_ip_with_localhost(address), "127.0.0.1:8080");
    }
}
