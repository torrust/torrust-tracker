//! The exit codes of the tracker executables, as the global CLI output contract fixes them: `0`, `1`
//! and `2` only.
//!
//! `0` is a clean stop and is returned by the shutdown sequence
//! ([`EXIT_CODE_GRACEFUL_SHUTDOWN`](super::jobs::manager::EXIT_CODE_GRACEFUL_SHUTDOWN)).

/// The process could not do its job: a runtime failure (an address in use, an unavailable database, a
/// defect) or a panic. Trying again later may succeed.
pub const RUNTIME_FAILURE: u8 = 1;

/// The operator must correct something before trying again: an argument or the configuration.
pub const USAGE_ERROR: u8 = 2;
