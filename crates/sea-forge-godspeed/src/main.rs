#![forbid(unsafe_code)]

use clap::{Args, Parser, Subcommand};
use sea_forge_godspeed::{render_human, run_doctor, DoctorOptions};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "godspeed",
    version,
    about = "GodSpeed operator CLI",
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// The dispatcher surface is intentionally open: `pair --bootstrap` (#141)
/// and the installer entrypoint (#149) add subcommands here without changing
/// the `godspeed <subcommand>` invocation contract.
#[derive(Subcommand)]
enum Command {
    /// Inspect this Cell and report what is wrong, even while it is broken.
    Doctor(DoctorArgs),
}

#[derive(Args)]
struct DoctorArgs {
    /// Cell root to inspect (defaults to SEA_FORGE_ROOT, then ./.sea-forge).
    #[arg(long)]
    root: Option<PathBuf>,
    /// Emit one JSON object instead of human-readable text.
    #[arg(long)]
    json: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Doctor(args) => {
            let report = run_doctor(DoctorOptions { root: args.root });
            if args.json {
                match serde_json::to_string_pretty(&report) {
                    Ok(json) => println!("{json}"),
                    Err(error) => {
                        eprintln!("godspeed doctor: cannot encode report: {error}");
                        return ExitCode::from(2);
                    }
                }
            } else {
                print!("{}", render_human(&report));
            }
            ExitCode::from(report.exit_code)
        }
    }
}
