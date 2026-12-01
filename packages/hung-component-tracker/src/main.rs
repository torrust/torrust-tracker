//! Test-only tracker executable: the real tracker plus one component that never stops.
//!
//! It starts the tracker exactly as the `torrust-tracker` executable does, then reserves and spawns
//! one extra component, `hung_component`, whose future never completes and never observes its
//! cancellation token. It then runs the same shutdown sequence as the shipped executable
//! ([`app::run_until_shutdown_signal`]), so on `SIGINT` or `SIGTERM` the supervisor must abort the
//! hung component at the process shutdown deadline and exit with the incomplete-shutdown code.
//!
//! The integration tests of this crate run it as a child process. It is never shipped: the crate is
//! not published and is not a default workspace member.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use torrust_tracker_lib::app;
use torrust_tracker_lib::bootstrap::jobs::manager::ComponentResult;
use torrust_tracker_lib::bootstrap::{exit_code, logging};

/// The name the supervisor logs for the component that never stops.
const HUNG_COMPONENT: &str = "hung_component";

/// Command-line arguments: the shipped executable's `--config-toml-path` flag, without its check that
/// rejects an empty path (the tests always pass a path).
#[derive(Debug, Parser)]
#[command(name = "hung-component-tracker")]
struct Cli {
    /// Path to the TOML configuration file to load.
    #[arg(short = 'c', long)]
    config_toml_path: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> ExitCode {
    logging::install();
    logging::install_panic_hook();

    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => return report_argument_error(&error),
    };

    // Like the daemon, run the application in its own task: a panic ends the task, the hook has
    // already written the `panic` record, and the process exits `1` instead of Rust's own `101`.
    tokio::spawn(run(cli))
        .await
        .unwrap_or_else(|_| ExitCode::from(exit_code::RUNTIME_FAILURE))
}

async fn run(cli: Cli) -> ExitCode {
    match app::start_with_explicit_config_toml_path(cli.config_toml_path).await {
        Ok((app_container, mut jobs)) => {
            // The reservation's cancellation token is dropped unused: the component never stops.
            let reservation = jobs.reserve(HUNG_COMPONENT);
            jobs.spawn(reservation, never_stops())
                .expect("the hung component is reserved from the same manager that spawns it");

            app::run_until_shutdown_signal(app_container, jobs).await
        }
        Err(error) => {
            let exit_code = error.exit_code();
            logging::report_startup_failure(&error, exit_code);
            ExitCode::from(exit_code)
        }
    }
}

/// A component runner that never completes, fails or observes cancellation.
async fn never_stops() -> ComponentResult {
    std::future::pending().await
}

/// Reports what `clap` stopped for as a record on standard error, like the shipped executable.
fn report_argument_error(error: &clap::Error) -> ExitCode {
    if error.use_stderr() {
        logging::report_usage_error(&error.to_string(), exit_code::USAGE_ERROR);
        ExitCode::from(exit_code::USAGE_ERROR)
    } else {
        logging::report_help(&error.to_string());
        ExitCode::SUCCESS
    }
}
