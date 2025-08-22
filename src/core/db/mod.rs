//! Database abstraction layer for the fmus-satellites library
//!
//! This module provides database connectivity and storage for satellite data.

use crate::core::config::{Config, DatabaseType};
use crate::core::error::{Error, Result};
use crate::core::models::{Satellite, Orbit, Payload};

#[cfg(feature = "database")]
mod connection;
#[cfg(feature = "database")]
mod sqlite;
#[cfg(feature = "database")]
mod postgres;
#[cfg(feature = "database")]
mod migrations;
#[cfg(feature = "database")]
mod queries;

#[cfg(feature = "database")]
pub use connection::*;

/// Database repository trait defining operations for data access
pub trait Repository<T> {
    /// Find a record by its ID
    fn find_by_id(&self, id: &str) -> Result<Option<T>>;
    
    /// Find all records
    fn find_all(&self) -> Result<Vec<T>>;
    
    /// Save a record (create or update)
    fn save(&self, entity: &T) -> Result<()>;
    
    /// Delete a record by its ID
    fn delete(&self, id: &str) -> Result<bool>;
    
    /// Count total number of records
    fn count(&self) -> Result<i64>;
}

/// Database manager for handling connections and repositories
#[cfg(feature = "database")]
pub struct DatabaseManager {
    /// Connection pool
    pub connection: ConnectionPool,
    /// Satellite repository
    pub satellites: Box<dyn Repository<Satellite> + Send + Sync>,
}

#[cfg(feature = "database")]
impl DatabaseManager {
    /// Create a new database manager with the given configuration
    pub async fn new(config: &Config) -> Result<Self> {
        let db_config = config.database.as_ref().ok_or_else(|| {
            Error::ConfigurationError("Database configuration is missing".to_string())
        })?;
        
        let connection = ConnectionPool::new(db_config).await?;
        
        // Run migrations
        migrations::run_migrations(&connection).await?;
        
        // Create repositories based on database type
        let satellites: Box<dyn Repository<Satellite> + Send + Sync> = match db_config.db_type {
            DatabaseType::SQLite => Box::new(sqlite::SqliteSatelliteRepository::new(connection.clone())),
            DatabaseType::PostgreSQL => Box::new(postgres::PostgresSatelliteRepository::new(connection.clone())),
            DatabaseType::InMemory => Box::new(sqlite::SqliteSatelliteRepository::new(connection.clone())),
        };
        
        Ok(Self {
            connection,
            satellites,
        })
    }
    
    /// Close database connections
    pub async fn close(&self) -> Result<()> {
        self.connection.close().await?;
        Ok(())
    }
} 