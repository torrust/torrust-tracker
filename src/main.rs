use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use tokio::task::JoinError;
use torrust_tracker_lib::app;
use torrust_tracker_lib::bootstrap::{exit_code, logging};

/// Command-line arguments accepted by the tracker executable.
#[derive(Debug, Parser)]
#[command(name = "torrust-tracker")]
struct Cli {
    /// Path to the TOML configuration file to load.
    // issue: #2151
    #[arg(short = 'c', long, value_parser = parse_non_empty_path)]
    config_toml_path: Option<PathBuf>,
}

fn parse_non_empty_path(value: &str) -> Result<PathBuf, String> {
    if value.is_empty() {
        return Err("configuration TOML path must not be empty".to_owned());
    }

    Ok(PathBuf::from(value))
}

#[tokio::main]
async fn main() -> ExitCode {
    logging::install();
    logging::install_panic_hook();

    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => return report_argument_error(&error),
    };

    // The application runs in its own task: a panic that unwinds out of it ends the task, the hook has
    // already written the `panic` record, and the process exits `1` instead of Rust's own `101`.
    exit_code_after(tokio::spawn(run(cli)).await)
}

async fn run(cli: Cli) -> ExitCode {
    match app::start_with_explicit_config_toml_path(cli.config_toml_path).await {
        Ok((app_container, jobs)) => app::run_until_shutdown_signal(app_container, jobs).await,
        Err(error) => {
            let exit_code = error.exit_code();
            logging::report_startup_failure(&error, exit_code);
            ExitCode::from(exit_code)
        }
    }
}

/// The exit code of the process: the one the application returned, or `1` when it panicked.
fn exit_code_after(outcome: Result<ExitCode, JoinError>) -> ExitCode {
    outcome.unwrap_or_else(|_| ExitCode::from(exit_code::RUNTIME_FAILURE))
}

/// Reports what `clap` stopped for as a record on standard error: `--help` is a `help` record and a
/// success; anything else is a `usage_error` record.
fn report_argument_error(error: &clap::Error) -> ExitCode {
    if error.use_stderr() {
        logging::report_usage_error(&error.to_string(), exit_code::USAGE_ERROR);
        ExitCode::from(exit_code::USAGE_ERROR)
    } else {
        logging::report_help(&error.to_string());
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::ExitCode;

    use clap::error::ErrorKind;
    use clap::{CommandFactory, Parser};

    use super::Cli;

    #[test]
    fn it_should_parse_a_short_config_toml_path_argument() {
        // Arrange
        let arguments = ["torrust-tracker", "-c", "tracker.toml"];

        // Act
        let cli = Cli::try_parse_from(arguments).expect("short option should parse");

        // Assert
        assert_eq!(cli.config_toml_path, Some(PathBuf::from("tracker.toml")));
    }

    #[test]
    fn it_should_parse_a_long_config_toml_path_argument() {
        // Arrange
        let arguments = ["torrust-tracker", "--config-toml-path", "/etc/torrust/tracker.toml"];

        // Act
        let cli = Cli::try_parse_from(arguments).expect("long option should parse");

        // Assert
        assert_eq!(cli.config_toml_path, Some(PathBuf::from("/etc/torrust/tracker.toml")));
    }

    #[test]
    fn it_should_return_a_usage_error_when_the_config_toml_path_value_is_missing() {
        // Arrange
        let arguments = ["torrust-tracker", "--config-toml-path"];

        // Act
        let error = Cli::try_parse_from(arguments).expect_err("missing option value should fail");

        // Assert
        assert_eq!(error.kind(), ErrorKind::InvalidValue);
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn it_should_return_a_usage_error_when_the_config_toml_path_value_is_empty() {
        // Arrange
        let arguments = ["torrust-tracker", "--config-toml-path", ""];

        // Act
        let error = Cli::try_parse_from(arguments).expect_err("empty option value should fail");

        // Assert
        assert_eq!(error.kind(), ErrorKind::ValueValidation);
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn it_should_return_a_usage_error_when_an_argument_is_unknown() {
        // Arrange
        let arguments = ["torrust-tracker", "--unknown"];

        // Act
        let error = Cli::try_parse_from(arguments).expect_err("unknown option should fail");

        // Assert
        assert_eq!(error.kind(), ErrorKind::UnknownArgument);
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn it_should_render_help() {
        // Arrange
        let arguments = ["torrust-tracker", "--help"];

        // Act
        let error = Cli::try_parse_from(arguments).expect_err("help should stop parsing");

        // Assert
        assert_eq!(error.kind(), ErrorKind::DisplayHelp);
        assert_eq!(error.exit_code(), 0);
        assert!(error.to_string().contains("--config-toml-path <CONFIG_TOML_PATH>"));
    }

    #[test]
    fn it_should_not_bind_the_config_toml_path_argument_from_the_environment() {
        // Arrange

        // Act
        let command = Cli::command();
        let argument = command
            .get_arguments()
            .find(|argument| argument.get_id() == "config_toml_path")
            .expect("config TOML path argument should exist");

        // Assert
        assert_eq!(argument.get_env(), None);
    }

    #[tokio::test]
    async fn it_should_exit_with_the_runtime_failure_code_when_the_application_panics() {
        // Arrange
        let panicked = tokio::spawn(async { panic!("the application panicked") });

        // Act
        let exit_code = super::exit_code_after(panicked.await);

        // Assert
        assert_eq!(format!("{exit_code:?}"), format!("{:?}", ExitCode::from(1)));
    }

    #[tokio::test]
    async fn it_should_keep_the_exit_code_of_the_application_when_it_does_not_panic() {
        // Arrange
        let finished = tokio::spawn(async { ExitCode::SUCCESS });

        // Act
        let exit_code = super::exit_code_after(finished.await);

        // Assert
        assert_eq!(format!("{exit_code:?}"), format!("{:?}", ExitCode::SUCCESS));
    }
}
