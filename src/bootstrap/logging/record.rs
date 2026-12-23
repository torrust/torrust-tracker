//! The record that the daemon writes for a `tracing` event in the `json` style.
//!
//! A record is one flat JSON object on one line. The keys, in this order, are `timestamp`, `level`,
//! `kind`, `target`, `message`, and then the fields of the event as top-level keys. The formatter owns
//! the keys `timestamp`, `level`, `kind` and `target`; `message` is the `message` field of the event.
//! A field whose name is already in the record is written with the prefix `field_`, repeated until the
//! name is free, so a record never has a duplicate key and no field is dropped. A record has no list
//! of spans.
//!
//! The decision is recorded in
//! `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`.
use std::fmt;

use chrono::{SecondsFormat, Utc};
use serde_json::{Map, Number, Value};
use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::field::RecordFields;
use tracing_subscriber::fmt::FmtContext;
use tracing_subscriber::fmt::format::{DefaultFields, FormatEvent, FormatFields, Writer};
use tracing_subscriber::registry::LookupSpan;

/// The `kind` of a record that comes from a `tracing` event.
const KIND_LOG: &str = "log";

/// The `target` of the records that are not `tracing` events.
const STANDALONE_TARGET: &str = "torrust_tracker";

/// The prefix of a field whose name is already taken in the record.
const FIELD_PREFIX: &str = "field_";

/// Formats the fields of a span for the `json` style.
///
/// It formats like [`DefaultFields`], but it is another type, so the fields of a span are stored once
/// for each style instead of being shared with the `full` style and appended twice when a span records
/// a value. The `json` style does not write the fields of spans, only those of events.
#[derive(Default)]
pub struct JsonFields(DefaultFields);

impl<'writer> FormatFields<'writer> for JsonFields {
    fn format_fields<R: RecordFields>(&self, writer: Writer<'writer>, fields: R) -> fmt::Result {
        self.0.format_fields(writer, fields)
    }
}

/// Writes every event as one flat JSON record.
pub struct FlatJson;

impl<S, N> FormatEvent<S, N> for FlatJson
where
    S: Subscriber + for<'span> LookupSpan<'span>,
    N: for<'writer> FormatFields<'writer> + 'static,
{
    fn format_event(&self, _context: &FmtContext<'_, S, N>, mut writer: Writer<'_>, event: &Event<'_>) -> fmt::Result {
        let mut fields = EventFields::default();
        event.record(&mut fields);

        let metadata = event.metadata();
        let record = flat_record(&now(), metadata.level().as_str(), KIND_LOG, metadata.target(), fields);

        writeln!(writer, "{}", Value::Object(record))
    }
}

/// The fields of one event, in the order the event records them.
#[derive(Default)]
struct EventFields {
    message: Option<Value>,
    others: Vec<(String, Value)>,
}

impl EventFields {
    fn push(&mut self, field: &Field, value: Value) {
        if field.name() == "message" {
            self.message = Some(value);
        } else {
            self.others.push((field.name().to_owned(), value));
        }
    }
}

impl Visit for EventFields {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.push(field, Value::String(format!("{value:?}")));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.push(field, Value::String(value.to_owned()));
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.push(field, Value::Bool(value));
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.push(field, Value::Number(value.into()));
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.push(field, Value::Number(value.into()));
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        // JSON has no number for NaN or infinity: write them as text.
        self.push(
            field,
            Number::from_f64(value).map_or_else(|| Value::String(value.to_string()), Value::Number),
        );
    }

    fn record_error(&mut self, field: &Field, value: &(dyn std::error::Error + 'static)) {
        self.push(field, Value::String(value.to_string()));
    }
}

/// The kinds of the records that say why the process stopped. They are not `tracing` events: they are
/// written to standard error directly, so no filter hides them and they are JSON in every style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The help text of the command line (`--help`).
    Help,
    /// An invalid argument.
    UsageError,
    /// The application could not start.
    StartupFailure,
    /// A thread panicked.
    Panic,
}

impl Kind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Help => "help",
            Self::UsageError => "usage_error",
            Self::StartupFailure => "startup_failure",
            Self::Panic => "panic",
        }
    }

    /// The help is information; every other kind reports a problem.
    const fn level(self) -> &'static str {
        match self {
            Self::Help => "INFO",
            Self::UsageError | Self::StartupFailure | Self::Panic => "ERROR",
        }
    }
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true)
}

/// The line (without its line break) of a record of `kind`, in the same shape as a log record.
#[must_use]
pub fn standalone_record(kind: Kind, message: &str, fields: Vec<(String, Value)>) -> String {
    standalone_record_at(&now(), kind, message, fields)
}

fn standalone_record_at(timestamp: &str, kind: Kind, message: &str, fields: Vec<(String, Value)>) -> String {
    let fields = EventFields {
        message: Some(Value::String(message.to_owned())),
        others: fields,
    };

    Value::Object(flat_record(timestamp, kind.level(), kind.as_str(), STANDALONE_TARGET, fields)).to_string()
}

/// Builds the record: the keys of the formatter first, then the fields of the event.
fn flat_record(timestamp: &str, level: &str, kind: &str, target: &str, fields: EventFields) -> Map<String, Value> {
    let mut record = Map::new();

    record.insert("timestamp".to_owned(), Value::String(timestamp.to_owned()));
    record.insert("level".to_owned(), Value::String(level.to_owned()));
    record.insert("kind".to_owned(), Value::String(kind.to_owned()));
    record.insert("target".to_owned(), Value::String(target.to_owned()));
    record.insert(
        "message".to_owned(),
        fields.message.unwrap_or_else(|| Value::String(String::new())),
    );

    for (name, value) in fields.others {
        let mut key = name;
        while record.contains_key(&key) {
            key = format!("{FIELD_PREFIX}{key}");
        }
        record.insert(key, value);
    }

    record
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::{Arc, Mutex};

    use serde_json::{Value, json};
    use tracing_subscriber::fmt::writer::BoxMakeWriter;
    use tracing_subscriber::layer::SubscriberExt as _;

    use super::super::test_support::with_exclusive_subscriber;
    use super::{FlatJson, JsonFields, Kind, standalone_record_at};

    #[derive(Clone, Default)]
    struct Captured(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Captured {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().expect("the capture is not poisoned").extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// The records that the formatter writes for `scenario`, one text line each.
    fn written_by(scenario: impl FnOnce()) -> Vec<String> {
        let captured = Captured::default();
        let sink = captured.clone();
        let layer = tracing_subscriber::fmt::layer()
            .fmt_fields(JsonFields::default())
            .event_format(FlatJson)
            .with_writer(BoxMakeWriter::new(move || sink.clone()));
        let subscriber = tracing_subscriber::registry().with(layer);

        with_exclusive_subscriber(subscriber, scenario);

        let bytes = captured.0.lock().expect("the capture is not poisoned").clone();
        String::from_utf8(bytes)
            .expect("the capture is UTF-8")
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn the_only_record(scenario: impl FnOnce()) -> (String, Value) {
        let lines = written_by(scenario);
        assert_eq!(lines.len(), 1, "written: {lines:?}");
        let record = serde_json::from_str(&lines[0]).expect("the record is a JSON object");
        (lines[0].clone(), record)
    }

    #[test]
    fn it_should_write_the_keys_of_a_record_in_order() {
        // Act
        let (line, _record) = the_only_record(|| tracing::info!(target: "HTTP TRACKER", port = 7070, "Started"));

        // Assert
        let positions: Vec<usize> = [
            "\"timestamp\"",
            "\"level\"",
            "\"kind\"",
            "\"target\"",
            "\"message\"",
            "\"port\"",
        ]
        .iter()
        .map(|key| line.find(key).unwrap_or_else(|| panic!("{key} is missing in {line}")))
        .collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "written: {line}");
    }

    #[test]
    fn it_should_write_a_log_record_with_the_level_the_target_and_the_message() {
        // Act
        let (_line, record) = the_only_record(|| tracing::warn!(target: "UDP TRACKER", "Something happened"));

        // Assert
        assert_eq!(record["kind"], "log");
        assert_eq!(record["level"], "WARN");
        assert_eq!(record["target"], "UDP TRACKER");
        assert_eq!(record["message"], "Something happened");
        assert!(record["timestamp"].as_str().is_some_and(|timestamp| timestamp.ends_with('Z')));
    }

    #[test]
    fn it_should_write_the_fields_of_an_event_as_top_level_keys_with_their_types() {
        // Act
        let (_line, record) =
            the_only_record(|| tracing::info!(count = 3_u64, ratio = 0.5, ok = true, name = "tracker", "Fields"));

        // Assert
        assert_eq!(record["count"], 3);
        assert_eq!(record["ratio"], 0.5);
        assert_eq!(record["ok"], true);
        assert_eq!(record["name"], "tracker");
        assert!(record.get("fields").is_none());
    }

    #[test]
    fn it_should_not_write_a_list_of_spans() {
        // Act
        let (_line, record) = the_only_record(|| {
            let span = tracing::info_span!("outer", answer = 42);
            let _entered = span.enter();
            tracing::info!("inside a span");
        });

        // Assert
        assert!(
            record.get("spans").is_none() && record.get("span").is_none(),
            "record: {record}"
        );
    }

    #[test]
    fn it_should_prefix_a_field_that_takes_a_key_of_the_formatter_instead_of_repeating_it() {
        // Act
        let (line, record) = the_only_record(|| tracing::info!(kind = "mine", level = 1, timestamp = "t", "A record"));

        // Assert
        assert_eq!(record["kind"], "log");
        assert_eq!(record["field_kind"], "mine");
        assert_eq!(record["field_level"], 1);
        assert_eq!(record["field_timestamp"], "t");
        assert_eq!(line.matches("\"kind\"").count(), 1, "written: {line}");
    }

    #[test]
    fn it_should_prefix_the_field_that_is_recorded_second_when_two_fields_collide() {
        // Act
        let (_line, record) = the_only_record(|| tracing::info!(target = "a", field_target = "b", "A record"));

        // Assert
        assert_eq!(record["field_target"], "a");
        assert_eq!(record["field_field_target"], "b");
    }

    #[test]
    fn it_should_write_the_value_of_a_failing_error_field_as_its_text() {
        // Arrange
        let error = io::Error::other("it failed");

        // Act
        let (_line, record) = the_only_record(|| tracing::error!(error = &error as &dyn std::error::Error, "Failed"));

        // Assert
        assert_eq!(record["error"], "it failed");
    }

    #[test]
    fn it_should_write_one_line_for_a_message_with_a_line_break() {
        // Act
        let (line, record) = the_only_record(|| tracing::info!("first\nsecond"));

        // Assert
        assert_eq!(record["message"], "first\nsecond");
        assert!(!line.contains('\n'));
    }

    #[test]
    fn it_should_write_the_number_that_json_cannot_hold_as_text() {
        // Act
        let (_line, record) = the_only_record(|| tracing::info!(ratio = f64::NAN, "A record"));

        // Assert
        assert_eq!(record["ratio"], "NaN");
    }

    #[test]
    fn it_should_write_a_startup_failure_record_with_the_keys_in_order_and_its_fields() {
        // Act
        let line = standalone_record_at(
            "2026-12-01T10:00:00.000000Z",
            Kind::StartupFailure,
            "Tracker startup failed",
            vec![
                ("error".to_owned(), json!("address in use")),
                ("exit_code".to_owned(), json!(1)),
            ],
        );

        // Assert
        assert_eq!(
            line,
            r#"{"timestamp":"2026-12-01T10:00:00.000000Z","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"address in use","exit_code":1}"#
        );
    }

    #[test]
    fn it_should_write_a_usage_error_record_at_error_level() {
        // Act
        let line = standalone_record_at(
            "2026-12-01T10:00:00.000000Z",
            Kind::UsageError,
            "unexpected argument '--unknown' found",
            vec![("exit_code".to_owned(), json!(2))],
        );

        // Assert
        let record: Value = serde_json::from_str(&line).expect("the record is a JSON object");
        assert_eq!(record["level"], "ERROR");
        assert_eq!(record["kind"], "usage_error");
        assert_eq!(record["exit_code"], 2);
    }

    #[test]
    fn it_should_write_a_help_record_at_info_level_on_one_line_when_the_help_has_several_lines() {
        // Act
        let line = standalone_record_at(
            "2026-12-01T10:00:00.000000Z",
            Kind::Help,
            "Usage: torrust-tracker\n\nOptions:",
            Vec::new(),
        );

        // Assert
        assert!(!line.contains('\n'), "written: {line}");
        let record: Value = serde_json::from_str(&line).expect("the record is a JSON object");
        assert_eq!(record["level"], "INFO");
        assert_eq!(record["kind"], "help");
        assert_eq!(record["message"], "Usage: torrust-tracker\n\nOptions:");
    }

    #[test]
    fn it_should_write_a_panic_record_at_error_level() {
        // Act
        let line = standalone_record_at(
            "2026-12-01T10:00:00.000000Z",
            Kind::Panic,
            "called `Option::unwrap()` on a `None` value",
            vec![
                ("location".to_owned(), json!("src/main.rs:42")),
                ("thread".to_owned(), json!("main")),
            ],
        );

        // Assert
        let record: Value = serde_json::from_str(&line).expect("the record is a JSON object");
        assert_eq!(record["level"], "ERROR");
        assert_eq!(record["kind"], "panic");
        assert_eq!(record["location"], "src/main.rs:42");
    }

    #[test]
    fn it_should_prefix_a_field_of_a_standalone_record_that_takes_a_reserved_key() {
        // Act
        let line = standalone_record_at(
            "2026-12-01T10:00:00.000000Z",
            Kind::StartupFailure,
            "Tracker startup failed",
            vec![("kind".to_owned(), json!("other"))],
        );

        // Assert
        let record: Value = serde_json::from_str(&line).expect("the record is a JSON object");
        assert_eq!(record["kind"], "startup_failure");
        assert_eq!(record["field_kind"], "other");
    }
}
