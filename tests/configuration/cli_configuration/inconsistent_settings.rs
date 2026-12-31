//! Executable-boundary contracts for a configuration that loads but whose settings contradict each other.

use crate::native_tracker::NativeTracker;
use crate::native_tracker::configuration::NativeTrackerConfigurationSources;
use crate::native_tracker::failed_start::{NativeTrackerStartAttempt, service_start_records};

const CONFLICTING_SETTINGS: &str = "`core.private` is `true` and `[[udp_trackers]]` are configured";

#[tokio::test]
async fn it_should_fail_startup_before_any_service_starts_when_a_private_tracker_has_a_udp_tracker() {
    // Arrange
    let start_attempt = NativeTrackerStartAttempt::with_private_mode_and_a_udp_tracker();

    // Act
    let failure = start_attempt
        .start()
        .wait_for_exit()
        .await
        .expect("tracker should exit rather than run without its UDP tracker");

    // Assert
    failure.assert_configuration_failure(CONFLICTING_SETTINGS);
    failure.assert_no_service_started();
}

/// Guards the test above: `assert_no_service_started` would miss a service that logged its start with
/// other words.
#[tokio::test]
async fn it_should_log_service_starts_that_the_fixture_recognizes_when_the_settings_are_consistent() {
    // Arrange
    let sources = NativeTrackerConfigurationSources::with_cli_health_check_port(0).with_statistics_disabled_udp_tracker();
    let mut tracker = NativeTracker::start_with_configuration_sources(sources);
    tracker.wait_until_ready().await.expect("tracker should start");

    // Act
    let output = tracker.gracefully_shutdown().await.expect("tracker should stop");

    // Assert
    let service_starts = service_start_records(&output);
    for service in ["UDP TRACKER", "HTTP TRACKER", "HEALTH CHECK API"] {
        assert!(
            service_starts.iter().any(|record| {
                record["target"] == service
                    && record["message"]
                        .as_str()
                        .is_some_and(|message| message.starts_with("Started on: "))
            }),
            "no record matches the started listener of {service}\ntracker output:\n{output}"
        );
    }
}
