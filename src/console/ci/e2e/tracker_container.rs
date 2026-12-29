use std::time::Duration;

use rand::RngExt;
use rand::distr::Alphanumeric;

use super::docker::{RunOptions, RunningContainer};
use super::logs_parser::{RunningServices, non_json_lines};
use crate::console::ci::e2e::docker::Docker;

#[derive(Debug)]
pub struct TrackerContainer {
    pub image: String,
    pub name: String,
    pub running: Option<RunningContainer>,
}

impl Drop for TrackerContainer {
    /// Ensures that the temporary container is removed when the
    /// struct goes out of scope.
    fn drop(&mut self) {
        tracing::info!("Dropping tracker container: {}", self.name);
        if Docker::container_exist(&self.name) {
            let _unused = Docker::remove(&self.name);
        }
    }
}

impl TrackerContainer {
    #[must_use]
    pub fn new(tag: &str, container_name_prefix: &str) -> Self {
        Self {
            image: tag.to_owned(),
            name: Self::generate_random_container_name(container_name_prefix),
            running: None,
        }
    }

    /// # Panics
    ///
    /// Will panic if it can't build the docker image.
    pub fn build_image(&self) {
        tracing::info!("Building tracker container image with tag: {} ...", self.image);
        Docker::build("./Containerfile", &self.image).expect("A tracker local docker image should be built");
    }

    /// # Panics
    ///
    /// Will panic if it can't run the container.
    pub fn run(&mut self, options: &RunOptions) {
        tracing::info!("Running docker tracker image: {} ...", self.name);

        let container = Docker::run(&self.image, &self.name, options).expect("A tracker local docker image should be running");

        self.running = Some(container);

        self.wait_until_healthy_with_clean_logs();
    }

    /// Restarts the running container, so that the entry script runs a second time on the same
    /// file system, as it does under a restart policy.
    ///
    /// # Panics
    ///
    /// Will panic if the container is not running or can't be restarted.
    pub fn restart(&self) {
        let container = self.running.as_ref().expect("Container should be running to restart it");

        tracing::info!("Restarting docker tracker container: {} ...", self.name);

        Docker::restart(container).expect("Container should be restarted");

        self.wait_until_healthy_with_clean_logs();
    }

    fn wait_until_healthy_with_clean_logs(&self) {
        tracing::info!("Waiting for the container {} to be healthy ...", self.name);

        let is_healthy = Docker::wait_until_is_healthy(&self.name, Duration::from_secs(10));

        assert!(is_healthy, "Unhealthy tracker container: {}", self.name);

        tracing::info!("Container {} is healthy ...", &self.name);

        self.assert_logs_are_clean();
    }

    /// # Panics
    ///
    /// Will panic if it can't get the logs from the running container.
    #[must_use]
    pub fn running_services(&self) -> RunningServices {
        let logs = Docker::logs(&self.name).expect("Logs should be captured from running container");

        tracing::info!("Parsing running services from logs. Logs :\n{logs}");

        RunningServices::parse_from_logs(&logs)
    }

    /// # Panics
    ///
    /// Will panic if it can't stop the container.
    pub fn stop(&mut self) {
        match &self.running {
            Some(container) => {
                tracing::info!("Stopping docker tracker container: {} ...", self.name);

                Docker::stop(container).expect("Container should be stopped");

                self.assert_logs_are_clean();
            }
            None => {
                if Docker::is_container_running(&self.name) {
                    tracing::error!("Tracker container {} was started manually", self.name);
                } else {
                    tracing::info!("Docker tracker container is not running: {} ...", self.name);
                }
            }
        }

        self.running = None;
    }

    /// # Panics
    ///
    /// Will panic if it can't remove the container.
    pub fn remove(&self) {
        if let Some(_running_container) = &self.running {
            tracing::error!("Can't remove running container: {} ...", self.name);
        } else {
            tracing::info!("Removing docker tracker container: {} ...", self.name);
            Docker::remove(&self.name).expect("Container should be removed");
        }
    }

    fn generate_random_container_name(prefix: &str) -> String {
        let rand_string: String = rand::rng().sample_iter(&Alphanumeric).take(20).map(char::from).collect();

        format!("{prefix}{rand_string}")
    }

    /// No panic record, and nothing but JSON lines on the container's stderr.
    fn assert_logs_are_clean(&self) {
        let logs = Docker::logs(&self.name).expect("Logs should be captured from running container");

        assert!(!logs_hold_a_panic(&logs), "Panics found is logs:\n{logs}");

        let lines = non_json_lines(&logs);

        assert!(
            lines.is_empty(),
            "The container wrote {} lines on stderr that are not JSON objects:\n{}",
            lines.len(),
            lines.join("\n")
        );
    }
}

/// Whether the tracker logs hold a panic.
///
/// A panic is a record with `"kind":"panic"` (see `docs/logging.md`), whatever the position of the
/// field. A line that is not a JSON object is ignored, and a line that a log collector prefixed is
/// read from its first `{`.
fn logs_hold_a_panic(logs: &str) -> bool {
    logs.lines().any(|line| {
        line.find('{')
            .and_then(|start| serde_json::from_str::<serde_json::Value>(&line[start..]).ok())
            .is_some_and(|record| record.get("kind").and_then(serde_json::Value::as_str) == Some("panic"))
    })
}

#[cfg(test)]
mod tests {
    use super::logs_hold_a_panic;

    const LOG_RECORD: &str = r#"{"timestamp":"2026-12-02T10:00:00.000000Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"Started on: http://0.0.0.0:7070"}"#;

    #[test]
    fn it_should_detect_a_panic_record_with_the_kind_first() {
        // Arrange
        let logs = format!(
            "{LOG_RECORD}\n{}\n",
            r#"{"kind":"panic","level":"ERROR","message":"boom","location":"src/main.rs:1","thread":"main"}"#
        );

        // Act
        let holds_a_panic = logs_hold_a_panic(&logs);

        // Assert
        assert!(holds_a_panic);
    }

    #[test]
    fn it_should_detect_a_panic_record_with_the_kind_last() {
        // Arrange
        let logs = format!(
            "{LOG_RECORD}\n{}\n",
            r#"{"timestamp":"2026-12-02T10:00:01.000000Z","level":"ERROR","message":"boom","location":"src/main.rs:1","thread":"main","kind":"panic"}"#
        );

        // Act
        let holds_a_panic = logs_hold_a_panic(&logs);

        // Assert
        assert!(holds_a_panic);
    }

    #[test]
    fn it_should_detect_a_panic_record_that_a_log_collector_prefixed() {
        // Arrange
        let logs = r#"tracker  | {"level":"ERROR","kind":"panic","message":"boom"}"#;

        // Act
        let holds_a_panic = logs_hold_a_panic(logs);

        // Assert
        assert!(holds_a_panic);
    }

    #[test]
    fn it_should_not_report_a_panic_for_a_run_with_only_log_records() {
        // Arrange
        let logs = format!("{LOG_RECORD}\n{LOG_RECORD}\n");

        // Act
        let holds_a_panic = logs_hold_a_panic(&logs);

        // Assert
        assert!(!holds_a_panic);
    }

    #[test]
    fn it_should_not_report_a_panic_when_a_log_record_only_mentions_one() {
        // Arrange
        let logs = r#"{"level":"INFO","kind":"log","target":"x","message":"the kind is \"panic\" in a panic record"}"#;

        // Act
        let holds_a_panic = logs_hold_a_panic(logs);

        // Assert
        assert!(!holds_a_panic);
    }

    #[test]
    fn it_should_ignore_lines_that_are_not_json_objects() {
        // Arrange
        let logs = "not json\n[1,2]\n\"panic\"\n";

        // Act
        let holds_a_panic = logs_hold_a_panic(logs);

        // Assert
        assert!(!holds_a_panic);
    }
}
