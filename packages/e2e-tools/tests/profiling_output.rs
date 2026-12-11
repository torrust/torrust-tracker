//! Executable-boundary tests for what the `profiling` binary writes on each output stream.
//!
//! The binary writes logs as JSON records on standard error and nothing on standard output
//! (issue #3239), whatever the `trace_filter` of the configuration is.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PROFILING_BINARY: &str = env!("CARGO_BIN_EXE_profiling");
const SHUTDOWN_MESSAGE: &str = "Torrust successfully shutdown.";
const RUN_DURATION_SECONDS: &str = "1";
const RUN_DEADLINE: Duration = Duration::from_secs(60);

/// What a finished profiling run wrote.
struct ProfilingRun {
    stdout: String,
    stderr: String,
}

impl ProfilingRun {
    /// The JSON objects on standard error, in order.
    fn records(&self) -> Vec<serde_json::Value> {
        self.stderr
            .lines()
            .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("stderr line is not JSON ({error}): {line}")))
            .collect()
    }
}

/// Runs the profiling binary for a short time with the given `trace_filter`, on free ports and a
/// database inside a temporary directory, and returns what it wrote.
fn run_profiling(trace_filter: &str) -> ProfilingRun {
    let workspace = tempfile::tempdir().expect("a temporary directory for the profiling run");
    let configuration_path = workspace.path().join("tracker.toml");
    fs::write(&configuration_path, configuration(trace_filter, workspace.path())).expect("write the tracker configuration");

    let stdout_path = workspace.path().join("stdout.txt");
    let stderr_path = workspace.path().join("stderr.txt");

    let mut command = Command::new(PROFILING_BINARY);
    // An inherited inline configuration or per-value override would take priority over the file.
    command.env_remove("TORRUST_TRACKER_CONFIG_TOML");
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("TORRUST_TRACKER_CONFIG_OVERRIDE_") {
            command.env_remove(name);
        }
    }

    let mut child = command
        .arg(RUN_DURATION_SECONDS)
        .env("TORRUST_TRACKER_CONFIG_TOML_PATH", &configuration_path)
        .current_dir(workspace.path())
        .stdin(Stdio::null())
        .stdout(fs::File::create(&stdout_path).expect("create the stdout capture file"))
        .stderr(fs::File::create(&stderr_path).expect("create the stderr capture file"))
        .spawn()
        .expect("start the profiling binary");

    let deadline = Instant::now() + RUN_DEADLINE;
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll the profiling binary") {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().expect("kill the profiling binary that missed its deadline");
            child.wait().expect("reap the killed profiling binary");
            panic!("the profiling binary did not stop within {RUN_DEADLINE:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    };

    let run = ProfilingRun {
        stdout: fs::read_to_string(&stdout_path).expect("read the captured stdout"),
        stderr: fs::read_to_string(&stderr_path).expect("read the captured stderr"),
    };
    assert!(
        status.success(),
        "the profiling run failed ({status}); stderr:\n{}",
        run.stderr
    );

    run
}

/// A UDP-only tracker on free ports with its database in `directory`.
fn configuration(trace_filter: &str, directory: &Path) -> String {
    let database_path = directory.join("sqlite3.db");

    format!(
        r#"[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "{trace_filter}"

[core]
listed = false
private = false
tracker_usage_statistics = false

[core.database]
driver = "sqlite3"
path = "{database_path}"

[health_check_api]
bind_address = "127.0.0.1:0"

[[udp_trackers]]
bind_address = "127.0.0.1:0"
"#,
        database_path = database_path.display()
    )
}

#[test]
fn it_should_write_the_shutdown_message_as_a_log_record_on_stderr_and_nothing_on_stdout() {
    // Arrange: log at `info`, so the shutdown record is not filtered out.
    // Act
    let run = run_profiling("info");

    // Assert
    assert_eq!(run.stdout, "", "the profiling binary must write nothing on stdout");

    let records = run.records();
    let last = records.last().expect("the run wrote at least one record on stderr");
    assert_eq!(last["kind"], "log");
    assert_eq!(last["level"], "INFO");
    assert_eq!(last["message"], SHUTDOWN_MESSAGE);
}

#[test]
fn it_should_write_nothing_on_stdout_and_hide_the_shutdown_message_when_the_filter_is_error() {
    // Arrange: log at `error`, as the profiling configuration does.
    // Act
    let run = run_profiling("error");

    // Assert
    assert_eq!(run.stdout, "", "the profiling binary must write nothing on stdout");
    assert!(
        !run.stderr.contains(SHUTDOWN_MESSAGE),
        "the shutdown record is an info record and the filter is error; stderr:\n{}",
        run.stderr
    );
    run.records();
}
