#![forbid(unsafe_code)]

use clap::{Args, Parser, Subcommand};
use sea_forge_godspeed::{
    render_human, render_safe_mode_human, run_doctor, run_pair_bootstrap, run_safe_mode,
    DoctorOptions, PairOptions, SafeModeOptions,
};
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

/// The dispatcher surface is intentionally open: the installer entrypoint
/// (#149) adds a subcommand here without changing the
/// `godspeed <subcommand>` invocation contract.
#[derive(Subcommand)]
enum Command {
    /// Inspect this Cell and report what is wrong, even while it is broken.
    Doctor(DoctorArgs),
    /// Mint a headless bootstrap credential (`pair --bootstrap`, #141).
    Pair(PairArgs),
    /// Record an outer safe-mode boot attempt (#147).
    SafeMode(SafeModeArgs),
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

#[derive(Args)]
struct PairArgs {
    /// Mint a single-use 5-minute bootstrap token and print its redeem URL.
    #[arg(long)]
    bootstrap: bool,
    /// Cell root holding horizon.yaml (defaults to SEA_FORGE_ROOT, then
    /// ./.sea-forge).
    #[arg(long)]
    root: Option<PathBuf>,
    /// Operator id recorded in the bootstrap file (env
    /// GODSPEED_BOOTSTRAP_OPERATOR).
    #[arg(long)]
    operator: Option<String>,
    /// Tenant id recorded in the bootstrap file (env
    /// GODSPEED_BOOTSTRAP_TENANT).
    #[arg(long)]
    tenant: Option<String>,
    /// Bootstrap file path (env HORIZON_BOOTSTRAP_FILE; defaults to
    /// <root>/horizon-bootstrap.json).
    #[arg(long)]
    file: Option<PathBuf>,
}

#[derive(Args)]
struct SafeModeArgs {
    /// Cell root holding safe-mode-counter.json (defaults to
    /// SEA_FORGE_ROOT, then ./.sea-forge; created when missing).
    #[arg(long)]
    root: Option<PathBuf>,
    /// Failure reason recorded as last_failure in the counter (recorded
    /// in the file only, never echoed). Absent preserves the previous
    /// last_failure.
    #[arg(long)]
    failure: Option<String>,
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
        Command::Pair(args) => {
            if !args.bootstrap {
                eprintln!(
                    "godspeed pair: --bootstrap is required (only bootstrap pairing is supported)"
                );
                return ExitCode::from(2);
            }
            match run_pair_bootstrap(PairOptions {
                root: args.root,
                operator: args.operator,
                tenant: args.tenant,
                file: args.file,
            }) {
                Ok(outcome) => {
                    // Stdout is exactly the redeem URL: it carries the raw
                    // token and is the credential handoff. The path/expiry
                    // note goes to stderr and names no credential.
                    println!("{}", outcome.redeem_url);
                    eprintln!(
                        "godspeed pair: bootstrap file {} expires {}",
                        outcome.bootstrap_file.display(),
                        outcome.expires_at
                    );
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("godspeed pair: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Command::SafeMode(args) => {
            match run_safe_mode(SafeModeOptions {
                root: args.root,
                failure: args.failure,
            }) {
                Ok(outcome) => {
                    if args.json {
                        match serde_json::to_string_pretty(&outcome) {
                            Ok(json) => println!("{json}"),
                            Err(error) => {
                                eprintln!("godspeed safe-mode: cannot encode outcome: {error}");
                                return ExitCode::from(2);
                            }
                        }
                    } else {
                        print!("{}", render_safe_mode_human(&outcome));
                    }
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("godspeed safe-mode: {error}");
                    ExitCode::from(2)
                }
            }
        }
    }
}
