//! High-level desk command implementations.
//!
//! Each sub-module corresponds to one CLI sub-command.
//! All modules return `anyhow::Result<()>`.

pub mod height;
pub mod height_util;
pub mod preset;
pub mod scan;
pub mod status;
