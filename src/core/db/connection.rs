//! Database connection management

use sqlx::pool::Pool;
use sqlx::{Sqlite, Postgres, AnyPool, Any, Database};
use crate::core::config::{DatabaseConfig, DatabaseType};
use crate::core::error::{Error, Result};

/// Database connection pool supporting multiple database types
pub struct ConnectionPool {
    /// Inner connection pool
    pub pool: AnyPool,
    /// Database type
    pub db_type: DatabaseType,
}

impl ConnectionPool {
    /// Create a new connection pool from the configuration
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let pool = match config.db_type {
            DatabaseType::SQLite => {
                let sqlite_options = sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(&config.connection)
                    .create_if_missing(true)
                    .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
                    .synchronous(sqlx::sqlite::SqliteSynchronous::Normal);
                
                let pool_options = sqlx::pool::PoolOptions::<Sqlite>::new()
                    .max_connections(config.max_connections.unwrap_or(5))
                    .connect_with(sqlite_options)
                    .await
                    .map_err(|e| Error::DatabaseError(format!("Failed to connect to SQLite database: {}", e)))?;
                
                AnyPool::from(pool_options)
            },
            DatabaseType::PostgreSQL => {
                let pool_options = sqlx::pool::PoolOptions::<Postgres>::new()
                    .max_connections(config.max_connections.unwrap_or(5))
                    .connect(&config.connection)
                    .await
                    .map_err(|e| Error::DatabaseError(format!("Failed to connect to PostgreSQL database: {}", e)))?;
                
                AnyPool::from(pool_options)
            },
            DatabaseType::InMemory => {
                let sqlite_options = sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(":memory:")
                    .create_if_missing(true);
                
                let pool_options = sqlx::pool::PoolOptions::<Sqlite>::new()
                    .max_connections(1) // In-memory DB should use a single connection
                    .connect_with(sqlite_options)
                    .await
                    .map_err(|e| Error::DatabaseError(format!("Failed to create in-memory database: {}", e)))?;
                
                AnyPool::from(pool_options)
            },
        };
        
        Ok(Self {
            pool,
            db_type: config.db_type.clone(),
        })
    }
    
    /// Get the raw connection pool
    pub fn pool(&self) -> &AnyPool {
        &self.pool
    }
    
    /// Clone the connection pool
    pub fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
            db_type: self.db_type.clone(),
        }
    }
    
    /// Close the connection pool
    pub async fn close(&self) -> Result<()> {
        self.pool.close().await;
        Ok(())
    }
    
    /// Check if the database is SQLite
    pub fn is_sqlite(&self) -> bool {
        matches!(self.db_type, DatabaseType::SQLite | DatabaseType::InMemory)
    }
    
    /// Check if the database is PostgreSQL
    pub fn is_postgres(&self) -> bool {
        matches!(self.db_type, DatabaseType::PostgreSQL)
    }
    
    /// Execute a query on the database
    pub async fn execute(&self, query: &str) -> Result<()> {
        sqlx::query(query)
            .execute(&self.pool)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to execute query: {}", e)))?;
        
        Ok(())
    }
} 