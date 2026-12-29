//! Executable-boundary contracts for a configuration that loads but whose settings contradict each other.

use crate::native_tracker::failed_start::NativeTrackerStartAttempt;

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
