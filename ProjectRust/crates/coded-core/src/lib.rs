//! Provider-neutral contracts and compatible persistence shared by Coded frontends.
pub mod agent;
pub mod catalog;
pub mod client;
pub mod config;
pub mod diff;
pub mod discovery;
pub mod error;
mod glob_pattern;
pub mod model_client;
pub mod modes;
pub mod paths;
pub mod permissions;
pub mod prompt;
pub mod providers;
pub mod session;
pub mod shell;
pub mod sse;
pub mod text;
pub mod tools;
pub mod types;
mod workspace_files;

pub use error::{CodedError, ErrorCode, Result};
