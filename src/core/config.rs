//! Configuration for the fmus-satellites library

use std::collections::HashMap;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

use crate::core::error::{Error, Result};

/// Ephemeris source for orbit calculations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EphemerisSource {
    /// NASA JPL ephemeris
    NASA,
    /// Local ephemeris file
    Local,
    /// Custom ephemeris source
    Custom,
}

/// Log level for the library
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogLevel {
    /// Error level logging only
    Error,
    /// Warning level and above
    Warning,
    /// Info level and above
    Info,
    /// Debug level and above
    Debug,
    /// Trace level and above (most verbose)
    Trace,
}

/// Database type for the library
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatabaseType {
    /// SQLite database
    SQLite,
    /// PostgreSQL database
    PostgreSQL,
    /// In-memory database
    InMemory,
}

/// Configuration for the library
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Database configuration
    #[cfg(feature = "database")]
    pub database: Option<DatabaseConfig>,
    
    /// API keys for external services
    #[cfg(feature = "network")]
    pub api_keys: HashMap<String, String>,
    
    /// Ephemeris source for orbit calculations
    pub ephemeris_source: EphemerisSource,
    
    /// Path to data files
    pub data_path: Option<PathBuf>,
    
    /// Log level
    pub log_level: LogLevel,
    
    /// Custom configuration options
    pub custom: HashMap<String, serde_json::Value>,
}

/// Database configuration
#[cfg(feature = "database")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Database type
    pub db_type: DatabaseType,
    
    /// Database path or connection string
    pub connection: String,
    
    /// Maximum number of connections
    pub max_connections: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            #[cfg(feature = "database")]
            database: Some(DatabaseConfig {
                db_type: DatabaseType::SQLite,
                connection: "satellites.db".to_string(),
                max_connections: Some(5),
            }),
            
            #[cfg(feature = "network")]
            api_keys: HashMap::new(),
            
            ephemeris_source: EphemerisSource::NASA,
            
            data_path: Some(PathBuf::from("data")),
            
            log_level: LogLevel::Info,
            
            custom: HashMap::new(),
        }
    }
}

impl Config {
    /// Create a new configuration with default values
    pub fn new() -> Self {
        Default::default()
    }
    
    /// Set the database configuration
    #[cfg(feature = "database")]
    pub fn with_database<S: Into<String>>(mut self, connection: S) -> Self {
        self.database = Some(DatabaseConfig {
            db_type: DatabaseType::SQLite,
            connection: connection.into(),
            max_connections: Some(5),
        });
        self
    }
    
    /// Set the database type
    #[cfg(feature = "database")]
    pub fn with_database_type(mut self, db_type: DatabaseType) -> Self {
        if let Some(db) = &mut self.database {
            db.db_type = db_type.clone();
        } else {
            let connection = match db_type {
                DatabaseType::SQLite => "satellites.db".to_string(),
                DatabaseType::PostgreSQL => "postgres://localhost/satellites".to_string(),
                DatabaseType::InMemory => ":memory:".to_string(),
            };
            
            self.database = Some(DatabaseConfig {
                db_type,
                connection,
                max_connections: Some(5),
            });
        }
        self
    }
    
    /// Set an API key
    #[cfg(feature = "network")]
    pub fn with_api_key<S: Into<String>>(mut self, key_name: S, key_value: S) -> Self {
        self.api_keys.insert(key_name.into(), key_value.into());
        self
    }
    
    /// Set the ephemeris source
    pub fn with_ephemeris_source(mut self, source: EphemerisSource) -> Self {
        self.ephemeris_source = source;
        self
    }
    
    /// Set the data path
    pub fn with_data_path<P: Into<PathBuf>>(mut self, path: P) -> Self {
        self.data_path = Some(path.into());
        self
    }
    
    /// Set the log level
    pub fn with_logging_level(mut self, level: LogLevel) -> Self {
        self.log_level = level;
        self
    }
    
    /// Set a custom configuration option
    pub fn with_custom<S: Into<String>, V: Serialize>(mut self, key: S, value: V) -> Result<Self> {
        let value = serde_json::to_value(value)
            .map_err(|e| Error::ConfigurationError(format!("Failed to serialize custom value: {}", e)))?;
        self.custom.insert(key.into(), value);
        Ok(self)
    }
    
    /// Validate and build the configuration
    pub fn build(self) -> Result<Config> {
        // Validate database config
        #[cfg(feature = "database")]
        if let Some(db) = &self.database {
            match db.db_type {
                DatabaseType::SQLite => {
                    if db.connection != ":memory:" && !PathBuf::from(&db.connection).parent().map_or(false, |p| p.exists()) {
                        return Err(Error::ConfigurationError(format!(
                            "SQLite database parent directory does not exist: {}", db.connection
                        )));
                    }
                }
                DatabaseType::PostgreSQL => {
                    if !db.connection.starts_with("postgres://") {
                        return Err(Error::ConfigurationError(format!(
                            "Invalid PostgreSQL connection string: {}", db.connection
                        )));
                    }
                }
                _ => {}
            }
        }
        
        // Validate data path
        if let Some(path) = &self.data_path {
            if !path.exists() && !path.to_string_lossy().is_empty() {
                std::fs::create_dir_all(path)
                    .map_err(|e| Error::ConfigurationError(format!("Failed to create data directory: {}", e)))?;
            }
        }
        
        Ok(self)
    }
} 