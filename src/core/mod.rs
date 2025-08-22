//! Core types and utilities for the fmus-satellites library
//!
//! This module contains the fundamental data structures, error handling,
//! and utility functions used throughout the library.

pub mod models;
pub mod error;
pub mod config;
// pub mod utils;

#[cfg(feature = "database")]
pub mod db; 