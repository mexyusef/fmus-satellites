//! Error handling for the fmus-satellites library

use std::fmt;
use thiserror::Error;

/// Result type for the fmus-satellites library
pub type Result<T> = std::result::Result<T, Error>;

/// Error type for the fmus-satellites library
#[derive(Error, Debug)]
pub enum Error {
    /// Invalid satellite configuration
    #[error("Invalid satellite: {0}")]
    InvalidSatellite(String),

    /// Invalid orbit parameters
    #[error("Invalid orbit: {0}")]
    InvalidOrbit(String),

    /// Invalid payload configuration
    #[error("Invalid payload: {0}")]
    InvalidPayload(String),

    /// Invalid time range
    #[error("Invalid time range: {0}")]
    InvalidTimeRange(String),

    /// Data not found
    #[error("Data not found: {0}")]
    DataNotFound(String),

    /// Simulation error
    #[error("Simulation error: {0}")]
    SimulationError(String),

    /// Database error
    #[cfg(feature = "database")]
    #[error("Database error: {0}")]
    DatabaseError(String),

    /// Network error
    #[cfg(feature = "network")]
    #[error("Network error: {0}")]
    NetworkError(String),

    /// Visualization error
    #[cfg(feature = "visualization")]
    #[error("Visualization error: {0}")]
    VisualizationError(String),

    /// IO error
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// Serialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),

    /// Time error
    #[error("Time error: {0}")]
    TimeError(String),

    /// Calculation error
    #[error("Calculation error: {0}")]
    CalculationError(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigurationError(String),

    /// External API error
    #[error("External API error: {0}")]
    ExternalApiError(String),

    /// Other error
    #[error("Error: {0}")]
    Other(String),
}

#[cfg(feature = "database")]
impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        Error::DatabaseError(err.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Error::SerializationError(err.to_string())
    }
}

impl From<serde_yaml::Error> for Error {
    fn from(err: serde_yaml::Error) -> Self {
        Error::SerializationError(err.to_string())
    }
}

#[cfg(feature = "network")]
impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        Error::NetworkError(err.to_string())
    }
}

impl From<String> for Error {
    fn from(err: String) -> Self {
        Error::Other(err)
    }
}

impl From<&str> for Error {
    fn from(err: &str) -> Self {
        Error::Other(err.to_string())
    }
} 