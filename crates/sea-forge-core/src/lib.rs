//! Synchronous governed capability-execution kernel types.

#![forbid(unsafe_code)]

pub mod approvals;
pub mod canonical;
pub mod contract;
pub mod errors;
pub mod field_case;
pub mod ids;
pub mod improvement_scope;
pub mod instant;
pub mod path;
pub mod pipe_name;
pub mod residue;
pub mod standing;
pub mod timefmt;
pub mod types;
pub mod workload_image;
pub mod yaml;

pub use pipe_name::pipe_name_for;

pub const RECORD_VERSION: &str = "0.1";

pub use errors::ForgeError;
