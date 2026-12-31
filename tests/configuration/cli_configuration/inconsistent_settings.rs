//! Executable-boundary contracts for a configuration that loads but whose settings contradict each other.

use crate::native_tracker::NativeTracker;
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

/// Guards the test above: `assert_no_service_started` would pass on any output if the services logged
/// their start with other words.
#[tokio::test]
async fn it_should_log_service_starts_that_the_fixture_recognizes_when_the_settings_are_consistent() {
    // Arrange
    let mut tracker = NativeTracker::start();
    tracker.wait_until_ready().await.expect("tracker should start");

    // Act
    let output = tracker.gracefully_shutdown().await.expect("tracker should stop");

    // Assert
    assert!(
        !service_start_records(&output).is_empty(),
        "no record matches a service start\ntracker output:\n{output}"
    );
}
