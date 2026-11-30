//! Command-line surface: parsing, runtime policy, progress, and presentation.

mod analyze;
mod audit_files;
mod backup;
pub(crate) mod command;
mod cues;
mod health;
mod hydrate;
mod library;
mod mcp_config;
mod presentation;
pub(crate) mod runtime;
mod setup;
mod tags;

pub(crate) use command::run;
