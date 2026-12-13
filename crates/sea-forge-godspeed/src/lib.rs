//! `godspeed` operator CLI.
//!
//! The first subcommand is `doctor`: a Cell inspection that must complete while
//! the Cell is broken. It therefore depends on nothing the running Cell owns —
//! no durable store handle, no server socket connection, no provider client —
//! and reads configuration and filesystem metadata directly.

#![forbid(unsafe_code)]

pub mod config;
pub mod doctor;
pub(crate) mod file_lock;
pub mod pair;
pub mod platform;
pub mod report;
pub mod safe_mode;

pub use doctor::{run_doctor, DoctorOptions};
pub use pair::{run_pair_bootstrap, PairError, PairOptions, PairOutcome};
pub use report::{render_human, Check, Report, Status};
pub use safe_mode::{
    render_safe_mode_human, run_safe_mode, SafeModeError, SafeModeOptions, SafeModeOutcome,
};
