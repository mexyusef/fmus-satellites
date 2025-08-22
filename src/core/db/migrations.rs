//! Database migrations for schema creation and updates

use crate::core::error::{Error, Result};
use super::ConnectionPool;

/// Run all migrations for the database
pub async fn run_migrations(conn: &ConnectionPool) -> Result<()> {
    if conn.is_sqlite() {
        run_sqlite_migrations(conn).await?;
    } else if conn.is_postgres() {
        run_postgres_migrations(conn).await?;
    } else {
        return Err(Error::DatabaseError("Unsupported database type".to_string()));
    }
    
    Ok(())
}

/// Run SQLite-specific migrations
async fn run_sqlite_migrations(conn: &ConnectionPool) -> Result<()> {
    // Create the migrations table if it doesn't exist
    conn.execute(
        "CREATE TABLE IF NOT EXISTS migrations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            applied_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        )"
    ).await?;
    
    // Check which migrations have been applied
    let applied_migrations = get_applied_migrations(conn).await?;
    
    // Define migrations
    let migrations = vec![
        ("001_create_satellites_table", create_satellites_table_sqlite()),
        ("002_create_orbits_table", create_orbits_table_sqlite()),
        ("003_create_payloads_table", create_payloads_table_sqlite()),
        ("004_create_launch_history_table", create_launch_history_table_sqlite()),
        ("005_create_sources_table", create_sources_table_sqlite()),
    ];
    
    // Apply each migration if not already applied
    for (name, sql) in migrations {
        if !applied_migrations.contains(&name.to_string()) {
            conn.execute(&sql).await?;
            
            // Record that the migration has been applied
            conn.execute(&format!(
                "INSERT INTO migrations (name) VALUES ('{}')", 
                name
            )).await?;
            
            println!("Applied migration: {}", name);
        }
    }
    
    Ok(())
}

/// Run PostgreSQL-specific migrations
async fn run_postgres_migrations(conn: &ConnectionPool) -> Result<()> {
    // Create the migrations table if it doesn't exist
    conn.execute(
        "CREATE TABLE IF NOT EXISTS migrations (
            id SERIAL PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            applied_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        )"
    ).await?;
    
    // Check which migrations have been applied
    let applied_migrations = get_applied_migrations(conn).await?;
    
    // Define migrations
    let migrations = vec![
        ("001_create_satellites_table", create_satellites_table_postgres()),
        ("002_create_orbits_table", create_orbits_table_postgres()),
        ("003_create_payloads_table", create_payloads_table_postgres()),
        ("004_create_launch_history_table", create_launch_history_table_postgres()),
        ("005_create_sources_table", create_sources_table_postgres()),
    ];
    
    // Apply each migration if not already applied
    for (name, sql) in migrations {
        if !applied_migrations.contains(&name.to_string()) {
            conn.execute(&sql).await?;
            
            // Record that the migration has been applied
            conn.execute(&format!(
                "INSERT INTO migrations (name) VALUES ('{}')", 
                name
            )).await?;
            
            println!("Applied migration: {}", name);
        }
    }
    
    Ok(())
}

/// Get a list of migrations that have already been applied
async fn get_applied_migrations(conn: &ConnectionPool) -> Result<Vec<String>> {
    let rows = sqlx::query("SELECT name FROM migrations ORDER BY id")
        .fetch_all(&conn.pool)
        .await
        .map_err(|e| Error::DatabaseError(format!("Failed to fetch migrations: {}", e)))?;
    
    let names = rows.iter()
        .map(|row| row.get::<String, _>("name"))
        .collect();
    
    Ok(names)
}

/// SQLite migration for creating satellites table
fn create_satellites_table_sqlite() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS satellites (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            code TEXT,
            country TEXT NOT NULL,
            operator TEXT NOT NULL,
            roles TEXT NOT NULL,
            status TEXT NOT NULL,
            manufacturer TEXT,
            program TEXT,
            last_updated TIMESTAMP NOT NULL,
            data JSON NOT NULL
        )"
    )
}

/// SQLite migration for creating orbits table
fn create_orbits_table_sqlite() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS orbits (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            satellite_id TEXT NOT NULL,
            category TEXT NOT NULL,
            altitude_perigee_km REAL NOT NULL,
            altitude_apogee_km REAL NOT NULL,
            inclination_deg REAL NOT NULL,
            period_min REAL NOT NULL,
            eccentricity REAL,
            semi_major_axis_km REAL,
            raan_deg REAL,
            arg_perigee_deg REAL,
            data JSON,
            FOREIGN KEY (satellite_id) REFERENCES satellites (id) ON DELETE CASCADE
        )"
    )
}

/// SQLite migration for creating payloads table
fn create_payloads_table_sqlite() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS payloads (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            satellite_id TEXT NOT NULL,
            name TEXT NOT NULL,
            sensor_type TEXT NOT NULL,
            resolution_m REAL,
            imaging_modes TEXT,
            frequency_bands TEXT,
            power_consumption_w REAL,
            mass_kg REAL,
            purpose TEXT,
            manufacturer TEXT,
            data JSON,
            FOREIGN KEY (satellite_id) REFERENCES satellites (id) ON DELETE CASCADE
        )"
    )
}

/// SQLite migration for creating launch history table
fn create_launch_history_table_sqlite() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS launch_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            satellite_id TEXT NOT NULL,
            first_launch TIMESTAMP,
            latest_launch TIMESTAMP,
            launch_vehicle TEXT,
            launch_site TEXT,
            data JSON,
            FOREIGN KEY (satellite_id) REFERENCES satellites (id) ON DELETE CASCADE
        )"
    )
}

/// SQLite migration for creating sources table
fn create_sources_table_sqlite() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS sources (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            satellite_id TEXT NOT NULL,
            name TEXT NOT NULL,
            source_type TEXT NOT NULL,
            url TEXT,
            publication_date TIMESTAMP,
            access_date TIMESTAMP,
            reliability TEXT NOT NULL,
            classification TEXT NOT NULL,
            authors TEXT,
            notes TEXT,
            citation TEXT,
            FOREIGN KEY (satellite_id) REFERENCES satellites (id) ON DELETE CASCADE
        )"
    )
}

/// PostgreSQL migration for creating satellites table
fn create_satellites_table_postgres() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS satellites (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            code TEXT,
            country TEXT NOT NULL,
            operator TEXT NOT NULL,
            roles JSONB NOT NULL,
            status TEXT NOT NULL,
            manufacturer TEXT,
            program TEXT,
            last_updated TIMESTAMP NOT NULL,
            data JSONB NOT NULL
        )"
    )
}

/// PostgreSQL migration for creating orbits table
fn create_orbits_table_postgres() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS orbits (
            id SERIAL PRIMARY KEY,
            satellite_id TEXT NOT NULL,
            category TEXT NOT NULL,
            altitude_perigee_km REAL NOT NULL,
            altitude_apogee_km REAL NOT NULL,
            inclination_deg REAL NOT NULL,
            period_min REAL NOT NULL,
            eccentricity REAL,
            semi_major_axis_km REAL,
            raan_deg REAL,
            arg_perigee_deg REAL,
            data JSONB,
            FOREIGN KEY (satellite_id) REFERENCES satellites (id) ON DELETE CASCADE
        )"
    )
}

/// PostgreSQL migration for creating payloads table
fn create_payloads_table_postgres() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS payloads (
            id SERIAL PRIMARY KEY,
            satellite_id TEXT NOT NULL,
            name TEXT NOT NULL,
            sensor_type TEXT NOT NULL,
            resolution_m REAL,
            imaging_modes JSONB,
            frequency_bands JSONB,
            power_consumption_w REAL,
            mass_kg REAL,
            purpose TEXT,
            manufacturer TEXT,
            data JSONB,
            FOREIGN KEY (satellite_id) REFERENCES satellites (id) ON DELETE CASCADE
        )"
    )
}

/// PostgreSQL migration for creating launch history table
fn create_launch_history_table_postgres() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS launch_history (
            id SERIAL PRIMARY KEY,
            satellite_id TEXT NOT NULL,
            first_launch TIMESTAMP,
            latest_launch TIMESTAMP,
            launch_vehicle TEXT,
            launch_site TEXT,
            data JSONB,
            FOREIGN KEY (satellite_id) REFERENCES satellites (id) ON DELETE CASCADE
        )"
    )
}

/// PostgreSQL migration for creating sources table
fn create_sources_table_postgres() -> String {
    String::from(
        "CREATE TABLE IF NOT EXISTS sources (
            id SERIAL PRIMARY KEY,
            satellite_id TEXT NOT NULL,
            name TEXT NOT NULL,
            source_type TEXT NOT NULL,
            url TEXT,
            publication_date TIMESTAMP,
            access_date TIMESTAMP,
            reliability TEXT NOT NULL,
            classification TEXT NOT NULL,
            authors JSONB,
            notes TEXT,
            citation TEXT,
            FOREIGN KEY (satellite_id) REFERENCES satellites (id) ON DELETE CASCADE
        )"
    )
} 