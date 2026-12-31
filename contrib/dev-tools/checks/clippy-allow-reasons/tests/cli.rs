use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Output};
use std::{fmt, fs};

use serde_json::Value;
use tempfile::{Builder, TempDir};

#[test]
fn it_should_report_a_changed_allow_without_a_native_reason() {
    let workspace = FixtureRepository::new();
    workspace.establish_baseline();
    workspace.add_undocumented_allow();

    let run = run_validator(workspace.path(), &["--base-ref", "develop"]);

    assert_eq!(run.output.status.code(), Some(1), "{run}");
    assert_eq!(run.output.stdout, b"", "{run}");
    let diagnostic = parse_single_diagnostic(&run);
    assert_eq!(diagnostic["kind"], "validation_error", "{run}");
    assert_eq!(diagnostic["file"], "src/lib.rs", "{run}");
    assert_eq!(diagnostic["line"], 3, "{run}");
    let message = diagnostic["message"].as_str();
    assert!(message.is_some_and(|text| text.contains("require `reason")), "{run}");
    assert_eq!(diagnostic["exit_code"], 1, "{run}");
}

#[test]
fn it_should_detect_an_undocumented_allow_despite_local_git_diff_configuration() {
    let workspace = FixtureRepository::new();
    workspace.establish_baseline();
    workspace.add_undocumented_allow();

    for configuration in [
        ["diff.noprefix", "true"],
        ["diff.mnemonicPrefix", "true"],
        ["color.diff", "always"],
        ["diff.external", "false"],
    ] {
        git(workspace.path(), ["config", configuration[0], configuration[1]]);
        let run = run_validator(workspace.path(), &["--base-ref", "develop"]);

        assert_eq!(run.output.status.code(), Some(1), "{run}");
        assert_eq!(parse_single_diagnostic(&run)["kind"], "validation_error", "{run}");
    }
}

#[test]
fn it_should_not_write_output_when_validation_succeeds() {
    let workspace = FixtureRepository::new();
    workspace.establish_documented_baseline();
    workspace.add_documented_allow();

    let run = run_validator(workspace.path(), &["--base-ref", "develop"]);

    assert!(run.output.status.success(), "{run}");
    assert_eq!(run.output.stdout, b"", "{run}");
    assert_eq!(run.output.stderr, b"", "{run}");
}

#[test]
fn it_should_use_a_local_develop_branch_when_no_expected_remote_exists() {
    let workspace = FixtureRepository::new();
    workspace.establish_documented_baseline();
    workspace.add_documented_allow();

    let run = run_validator(workspace.path(), &[]);

    assert!(run.output.status.success(), "{run}");
    assert_eq!(run.output.stdout, b"", "{run}");
    assert_eq!(run.output.stderr, b"", "{run}");
}

#[test]
fn it_should_validate_staged_content_without_failing_for_unstaged_edits() {
    let workspace = FixtureRepository::new();
    workspace.establish_documented_baseline();
    workspace.add_documented_allow();
    git(workspace.path(), ["add", "src/lib.rs"]);
    workspace.add_undocumented_allow();

    let run = run_validator(workspace.path(), &["--staged"]);

    assert!(run.output.status.success(), "{run}");
    assert_eq!(run.output.stdout, b"", "{run}");
    assert_eq!(run.output.stderr, b"", "{run}");
}

#[test]
fn it_should_accept_supported_documented_attribute_shapes() {
    let workspace = FixtureRepository::new();
    workspace.establish_empty_baseline();
    write_file(
        workspace.path().join("src/lib.rs").as_path(),
        "#![allow(\n    clippy::module_name_repetitions,\n    reason = \"The generated compatibility module is intentionally named.\"\n)]\n\nstruct Example;\n\nimpl Example {\n    #[allow(clippy::too_many_lines, reason = \"The generated method mirrors the protocol.\")]\n    fn method(&self) {}\n}\n\nfn statement() {\n    #[allow(clippy::let_and_return, reason = \"The binding keeps the example readable.\")]\n    let value = 1;\n    let _ = value;\n}\n",
    );

    let run = run_validator(workspace.path(), &["--base-ref", "develop"]);

    assert!(run.output.status.success(), "{run}");
    assert_eq!(run.output.stdout, b"", "{run}");
    assert_eq!(run.output.stderr, b"", "{run}");
}

#[test]
fn it_should_report_usage_errors_as_ndjson() {
    let directory = fixture_root();

    let run = run_validator(directory.path(), &["--unexpected"]);

    assert_eq!(run.output.status.code(), Some(2), "{run}");
    assert_eq!(run.output.stdout, b"", "{run}");
    let diagnostic = parse_single_diagnostic(&run);
    assert_eq!(diagnostic["kind"], "usage_error", "{run}");
    assert_eq!(diagnostic["exit_code"], 2, "{run}");
}

#[test]
fn it_should_report_runtime_errors_as_ndjson() {
    let workspace = FixtureRepository::new();

    let run = run_validator(workspace.path(), &["--base-ref", "missing-base-reference"]);

    assert_eq!(run.output.status.code(), Some(1), "{run}");
    assert_eq!(run.output.stdout, b"", "{run}");
    let diagnostic = parse_single_diagnostic(&run);
    assert_eq!(diagnostic["kind"], "runtime_error", "{run}");
    assert_eq!(diagnostic["exit_code"], 1, "{run}");
}

fn parse_single_diagnostic(run: &ValidatorRun) -> Value {
    let stderr =
        std::str::from_utf8(&run.output.stderr).unwrap_or_else(|error| panic!("the stderr is not UTF-8: {error}\n{run}"));
    let lines = stderr.lines().collect::<Vec<_>>();

    assert_eq!(lines.len(), 1, "{run}");
    serde_json::from_str(lines[0]).unwrap_or_else(|error| panic!("the diagnostic is not JSON: {error}\n{run}"))
}

/// A finished run of the validator. It is displayed as the command and everything it printed, for the message of a
/// failed assertion.
struct ValidatorRun {
    command: String,
    output: Output,
}

impl fmt::Display for ValidatorRun {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "command: {}\n{}\nstdout:\n{}\nstderr:\n{}",
            self.command,
            self.output.status,
            String::from_utf8_lossy(&self.output.stdout),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }
}

fn run_validator(directory: &Path, arguments: &[&str]) -> ValidatorRun {
    let output = fixture_command(env!("CARGO_BIN_EXE_clippy-allow-reasons"))
        .args(arguments)
        .current_dir(directory)
        .output()
        .expect("failed to run clippy-allow-reasons");

    ValidatorRun {
        command: format!("clippy-allow-reasons {} (in {})", arguments.join(" "), directory.display()),
        output,
    }
}

#[test]
fn it_should_report_the_command_the_exit_status_and_the_output_of_a_validator_run() {
    let directory = fixture_root();

    let mut run = run_validator(directory.path(), &["--unexpected"]);
    // The validator prints nothing on its stdout, so the test puts a text there to look for.
    run.output.stdout = b"text of the stdout".to_vec();
    let report = run.to_string();

    assert!(report.contains("command: clippy-allow-reasons --unexpected"), "{report}");
    assert!(report.contains(&run.output.status.to_string()), "{report}");
    assert!(report.contains("stdout:\ntext of the stdout"), "{report}");
    assert!(report.contains("\"kind\":\"usage_error\""), "{report}");
}

struct FixtureRepository {
    root: TempDir,
}

impl FixtureRepository {
    fn new() -> Self {
        let root = fixture_root();

        fs::create_dir(root.path().join("src")).expect("failed to create the source folder of the fixture");
        git(root.path(), ["init", "--quiet", "--initial-branch=develop"]);
        git(root.path(), ["config", "user.email", "tests@example.com"]);
        git(root.path(), ["config", "user.name", "Validator tests"]);

        Self { root }
    }

    fn path(&self) -> &Path {
        self.root.path()
    }

    fn establish_baseline(&self) {
        write_file(
            self.path().join("src/lib.rs").as_path(),
            "#[allow(clippy::legacy)]\nfn legacy() {}\n",
        );
        git(self.path(), ["add", "src/lib.rs"]);
        git(
            self.path(),
            [
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
                "commit",
                "--quiet",
                "-m",
                "test: establish baseline",
            ],
        );
        git(self.path(), ["switch", "--quiet", "-c", "feature"]);
    }

    fn establish_documented_baseline(&self) {
        write_file(
            self.path().join("src/lib.rs").as_path(),
            "#[allow(clippy::legacy, reason = \"Legacy baseline.\")]\nfn legacy() {}\n",
        );
        git(self.path(), ["add", "src/lib.rs"]);
        git(
            self.path(),
            [
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
                "commit",
                "--quiet",
                "-m",
                "test: establish documented baseline",
            ],
        );
        git(self.path(), ["switch", "--quiet", "-c", "feature"]);
    }

    fn establish_empty_baseline(&self) {
        write_file(self.path().join("src/lib.rs").as_path(), "");
        git(self.path(), ["add", "src/lib.rs"]);
        git(
            self.path(),
            [
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
                "commit",
                "--quiet",
                "-m",
                "test: establish empty baseline",
            ],
        );
        git(self.path(), ["switch", "--quiet", "-c", "feature"]);
    }

    fn add_undocumented_allow(&self) {
        write_file(
            self.path().join("src/lib.rs").as_path(),
            "#[allow(clippy::legacy)]\nfn legacy() {}\n#[allow(clippy::too_many_lines)]\nfn added() {}\n",
        );
    }

    fn add_documented_allow(&self) {
        write_file(
            self.path().join("src/lib.rs").as_path(),
            "#[allow(clippy::legacy, reason = \"Legacy baseline.\")]\nfn legacy() {}\n#[allow(clippy::too_many_lines, reason = \"The generated fixture is intentionally verbose.\")]\nfn added() {}\n",
        );
    }
}

/// Repository-selecting variables from `git rev-parse --local-env-vars`.
///
/// Git exports them to hooks, so a test run from a hook (for example the pre-push hook) would
/// otherwise point its fixture Git commands at the real repository instead of the fixture.
const REPOSITORY_ENVIRONMENT: [&str; 15] = [
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CONFIG",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_OBJECT_DIRECTORY",
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_GRAFT_FILE",
    "GIT_INDEX_FILE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_REPLACE_REF_BASE",
    "GIT_PREFIX",
    "GIT_SHALLOW_FILE",
    "GIT_COMMON_DIR",
];

/// Builds a command that cannot reach the repository the test run itself belongs to.
fn fixture_command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);

    for name in REPOSITORY_ENVIRONMENT {
        command.env_remove(name);
    }

    command
}

#[test]
fn it_should_not_let_fixture_commands_inherit_the_repository_environment() {
    let command = fixture_command("git");

    let inherited: Vec<&str> = REPOSITORY_ENVIRONMENT
        .into_iter()
        .filter(|name| !command.get_envs().any(|(key, value)| key == *name && value.is_none()))
        .collect();

    assert!(inherited.is_empty(), "fixture commands inherit: {inherited:?}");
}

#[test]
fn it_should_list_every_variable_git_reports_as_repository_local() {
    let output = fixture_command("git")
        .args(["rev-parse", "--local-env-vars"])
        .output()
        .expect("failed to run Git");
    assert!(output.status.success(), "git rev-parse --local-env-vars failed");

    // Subset, not equality: an older Git may report fewer names, and the fixtures stay isolated.
    let missing: Vec<&str> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .filter(|name| !REPOSITORY_ENVIRONMENT.contains(name))
        .collect();

    assert!(
        missing.is_empty(),
        "REPOSITORY_ENVIRONMENT lacks variables from `git rev-parse --local-env-vars`: {missing:?}"
    );
}

/// A new root folder for one fixture, removed when it is dropped.
fn fixture_root() -> TempDir {
    create_root(Builder::new().prefix("clippy-allow-reasons-")).unwrap_or_else(|error| panic!("{error}"))
}

/// Creates the root folder that `builder` names. The tests run in parallel, so a folder that already exists can belong
/// to another fixture: it is never used again. With the random part of the name, `tempfile` tries another name.
fn create_root(builder: &Builder<'_, '_>) -> Result<TempDir, String> {
    builder
        .tempdir()
        .map_err(|error| format!("failed to create the fixture root: {error}"))
}

#[test]
fn it_should_name_the_fixture_root_that_already_exists() {
    let existing = fixture_root();
    let name = existing.path().file_name().unwrap();

    let error = create_root(Builder::new().prefix(name).rand_bytes(0)).unwrap_err();

    assert!(error.contains(&existing.path().display().to_string()), "{error}");
}

fn git<const N: usize>(directory: &Path, arguments: [&str; N]) {
    try_git(directory, &arguments).unwrap_or_else(|error| panic!("{error}"));
}

/// Runs a fixture Git command. The error has the command and what Git printed, so a failed test explains itself.
fn try_git(directory: &Path, arguments: &[&str]) -> Result<(), String> {
    let output = fixture_command("git")
        .args(arguments)
        .current_dir(directory)
        // The messages of Git are translated in some locales, and a test compares one.
        .env("LC_ALL", "C")
        .output()
        .map_err(|error| format!("failed to run `git {}`: {error}", arguments.join(" ")))?;

    if output.status.success() {
        return Ok(());
    }

    Err(format!(
        "`git {}` failed in {} with {}\nstdout:\n{}\nstderr:\n{}",
        arguments.join(" "),
        directory.display(),
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

#[test]
fn it_should_report_the_command_and_the_stderr_of_a_failed_fixture_git_command() {
    let workspace = FixtureRepository::new();

    let error = try_git(workspace.path(), &["switch", "missing-branch"]).unwrap_err();

    assert!(error.contains("`git switch missing-branch` failed"), "{error}");
    assert!(error.contains("fatal: invalid reference: missing-branch"), "{error}");
}

#[test]
fn it_should_report_the_stdout_of_a_failed_fixture_git_command() {
    let workspace = FixtureRepository::new();

    // Git explains an empty commit on its stdout.
    let error = try_git(
        workspace.path(),
        &["-c", "core.hooksPath=/dev/null", "commit", "--message", "Empty commit"],
    )
    .unwrap_err();

    assert!(error.contains("nothing to commit"), "{error}");
}

fn write_file(path: &Path, contents: &str) {
    fs::write(path, contents).expect("failed to write fixture source");
}
