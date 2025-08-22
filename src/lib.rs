//! # FMUS-Satellites
//!
//! A comprehensive Rust library for modeling, tracking, analyzing, and simulating 
//! military and dual-use satellites.
//!
//! ## Overview
//!
//! `fmus-satellites` provides tools for satellite management, orbital mechanics,
//! analysis, visualization, and simulation with a focus on military applications.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod core;
// pub mod orbit;
// pub mod catalog;
// pub mod analysis;
// pub mod simulation;
// pub mod api;
// pub mod integrations;
// pub mod presets;

// #[cfg(feature = "visualization")]
// pub mod visualization;

// Re-exports of common types
pub use crate::core::models::{
    Satellite, Orbit, Payload, Country, Operator, Role, Status, 
    SurveillanceType, Position, 
    // Coverage, // Ambiguous, so not re-exported at top level
};
pub use crate::core::error::{Error, Result};
pub use crate::core::config::Config;

// Re-export database module if enabled
#[cfg(feature = "database")]
#[cfg_attr(docsrs, doc(cfg(feature = "database")))]
pub use crate::core::db;

// Version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AUTHORS: &str = env!("CARGO_PKG_AUTHORS");

/// Initialize the library with default configuration
pub fn init() -> Result<Config> {
    Config::default().build()
}

/// Initialize the library with custom configuration
pub fn init_with_config(config: Config) -> Result<Config> {
    config.build()
} 