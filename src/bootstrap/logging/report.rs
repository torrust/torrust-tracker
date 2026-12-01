//! The records that say why the process stopped: `help`, `usage_error`, `startup_failure` and `panic`.
//!
//! They are not `tracing` events. They are built by the formatter code of [`super::record`] and written
//! to standard error directly, so `trace_filter` never hides them and they are JSON in every style.
//! The decision is recorded in
//! `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`.
use std::any::Any;
use std::io::{self, Write};
use std::panic::{self, PanicHookInfo};

use serde_json::{Value, json};

use super::record::{Kind, standalone_record};

/// The message of the `startup_failure` record; the reason is in its `error` field.
const STARTUP_FAILURE_MESSAGE: &str = "Tracker startup failed";

/// Writes the `help` record: the help text of the command line, which is a success.
pub fn report_help(text: &str) {
    write_to_stderr(&standalone_record(Kind::Help, text.trim_end(), Vec::new()));
}

/// Writes the `usage_error` record for an invalid argument.
pub fn report_usage_error(message: &str, exit_code: u8) {
    write_to_stderr(&standalone_record(
        Kind::UsageError,
        message.trim_end(),
        vec![("exit_code".to_owned(), json!(exit_code))],
    ));
}

/// Writes the `startup_failure` record: the application could not start.
pub fn report_startup_failure(error: &dyn std::error::Error, exit_code: u8) {
    write_to_stderr(&startup_failure_record(error, exit_code));
}

fn startup_failure_record(error: &dyn std::error::Error, exit_code: u8) -> String {
    standalone_record(
        Kind::StartupFailure,
        STARTUP_FAILURE_MESSAGE,
        vec![
            ("error".to_owned(), Value::String(error.to_string())),
            ("exit_code".to_owned(), json!(exit_code)),
        ],
    )
}

/// Reports every panic as one `panic` record instead of the plain text of the Rust runtime.
///
/// The hook only changes how a panic is reported: a panic inside a task still does not stop the
/// process.
pub fn install_panic_hook() {
    panic::set_hook(Box::new(|info| write_to_stderr(&panic_record(info))));
}

fn panic_record(info: &PanicHookInfo<'_>) -> String {
    let location = info
        .location()
        .map(|location| format!("{}:{}", location.file(), location.line()));
    let thread = std::thread::current().name().map(str::to_owned);
    let backtrace = std::backtrace::Backtrace::capture();
    let backtrace = (backtrace.status() == std::backtrace::BacktraceStatus::Captured).then(|| backtrace.to_string());

    standalone_record(
        Kind::Panic,
        &panic_message(info.payload()),
        panic_fields(location, thread, backtrace),
    )
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "Box<dyn Any>".to_owned())
}

fn panic_fields(location: Option<String>, thread: Option<String>, backtrace: Option<String>) -> Vec<(String, Value)> {
    [("location", location), ("thread", thread), ("backtrace", backtrace)]
        .into_iter()
        .filter_map(|(name, value)| value.map(|value| (name.to_owned(), Value::String(value))))
        .collect()
}

#[allow(
    clippy::print_stderr,
    reason = "the records that say why the process stopped are written to standard error directly, outside the subscriber"
)]
fn write_to_stderr(line: &str) {
    // A failure to write cannot be reported anywhere else.
    drop(writeln!(io::stderr().lock(), "{line}"));
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::{panic_fields, panic_message, startup_failure_record};

    #[test]
    fn it_should_write_the_error_and_the_exit_code_in_the_startup_failure_record() {
        // Arrange
        let error = std::io::Error::other("address in use");

        // Act
        let line = startup_failure_record(&error, 1);

        // Assert
        let record: Value = serde_json::from_str(&line).expect("the record is a JSON object");
        assert_eq!(record["kind"], "startup_failure");
        assert_eq!(record["message"], "Tracker startup failed");
        assert_eq!(record["error"], "address in use");
        assert_eq!(record["exit_code"], 1);
    }

    #[test]
    fn it_should_read_the_message_of_a_panic_with_a_string_literal() {
        // Arrange
        let payload: Box<dyn std::any::Any + Send> = Box::new("boom");

        // Act
        let message = panic_message(payload.as_ref());

        // Assert
        assert_eq!(message, "boom");
    }

    #[test]
    fn it_should_read_the_message_of_a_panic_with_a_formatted_string() {
        // Arrange
        let payload: Box<dyn std::any::Any + Send> = Box::new(format!("boom {}", 7));

        // Act
        let message = panic_message(payload.as_ref());

        // Assert
        assert_eq!(message, "boom 7");
    }

    #[test]
    fn it_should_name_a_panic_payload_that_is_not_text() {
        // Arrange
        let payload: Box<dyn std::any::Any + Send> = Box::new(42_u32);

        // Act
        let message = panic_message(payload.as_ref());

        // Assert
        assert_eq!(message, "Box<dyn Any>");
    }

    #[test]
    fn it_should_leave_out_the_panic_fields_that_are_unknown() {
        // Act
        let fields = panic_fields(Some("src/main.rs:42".to_owned()), None, None);

        // Assert
        assert_eq!(
            fields,
            vec![("location".to_owned(), Value::String("src/main.rs:42".to_owned()))]
        );
    }
}
