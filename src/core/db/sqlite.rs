//! SQLite repository implementations

use std::sync::Arc;
use sqlx::Row;
use serde_json::json;
use chrono::Utc;

use crate::core::error::{Error, Result};
use crate::core::models::{Satellite, Country, Operator, Status, Orbit, Payload, Role, Source};
use super::{ConnectionPool, Repository};

/// SQLite repository for satellite data
pub struct SqliteSatelliteRepository {
    /// Connection pool
    conn: ConnectionPool,
}

impl SqliteSatelliteRepository {
    /// Create a new SQLite satellite repository
    pub fn new(conn: ConnectionPool) -> Self {
        Self { conn }
    }
    
    /// Convert a database row to a Satellite
    async fn row_to_satellite(&self, row: sqlx::sqlite::SqliteRow) -> Result<Satellite> {
        let id: String = row.get("id");
        let name: String = row.get("name");
        let code: Option<String> = row.get("code");
        let country_str: String = row.get("country");
        let operator_str: String = row.get("operator");
        let status_str: String = row.get("status");
        let roles_json: String = row.get("roles");
        let manufacturer: Option<String> = row.get("manufacturer");
        let program: Option<String> = row.get("program");
        let last_updated: chrono::DateTime<Utc> = row.get("last_updated");
        let data_json: String = row.get("data");
        
        // Parse country, operator, and status from strings
        let country = match country_str.as_str() {
            "United States" => Country::UnitedStates,
            "Russia" => Country::Russia,
            "China" => Country::China,
            // Add more countries as needed
            _ => Country::Other(country_str),
        };
        
        let operator = match operator_str.as_str() {
            "NRO" => Operator::NRO,
            "USAF" => Operator::USAF,
            "NASA" => Operator::NASA,
            // Add more operators as needed
            _ => Operator::Other(operator_str),
        };
        
        let status = match status_str.as_str() {
            "Active" => Status::Active,
            "Inactive" => Status::Inactive,
            "Decommissioned" => Status::Decommissioned,
            // Add more statuses as needed
            _ => Status::Unknown,
        };
        
        // Parse roles from JSON
        let roles: Vec<Role> = match serde_json::from_str(&roles_json) {
            Ok(r) => r,
            Err(e) => return Err(Error::DatabaseError(format!("Failed to parse roles: {}", e))),
        };
        
        // Get orbit data
        let orbit = self.get_orbit_for_satellite(&id).await?;
        
        // Get payloads
        let payloads = self.get_payloads_for_satellite(&id).await?;
        
        // Get sources
        let sources = self.get_sources_for_satellite(&id).await?;
        
        // Create the satellite builder
        let builder = Satellite::new(id)
            .with_name(name)
            .with_country(country)
            .with_operator(operator)
            .with_orbit(orbit)
            .with_roles(roles)
            .with_status(status);
        
        // Add optional fields
        let builder = if let Some(c) = code {
            builder.with_code(c)
        } else {
            builder
        };
        
        let builder = if let Some(m) = manufacturer {
            builder.with_manufacturer(m)
        } else {
            builder
        };
        
        let builder = if let Some(p) = program {
            builder.with_program(p)
        } else {
            builder
        };
        
        // Add payloads
        let mut builder_with_payloads = builder;
        for payload in payloads {
            builder_with_payloads = builder_with_payloads.with_payload(payload);
        }
        
        // Add sources
        let mut builder_with_sources = builder_with_payloads;
        for source in sources {
            builder_with_sources = builder_with_sources.with_source(source);
        }
        
        // Build the satellite
        let mut satellite = builder_with_sources.build()?;
        
        // Manually set last_updated because the builder doesn't expose it
        satellite.last_updated = last_updated;
        
        Ok(satellite)
    }
    
    /// Get orbit data for a satellite
    async fn get_orbit_for_satellite(&self, satellite_id: &str) -> Result<Orbit> {
        let row = sqlx::query(
            "SELECT * FROM orbits WHERE satellite_id = ?"
        )
        .bind(satellite_id)
        .fetch_optional(&self.conn.pool)
        .await
        .map_err(|e| Error::DatabaseError(format!("Failed to fetch orbit: {}", e)))?;
        
        if let Some(row) = row {
            let category_str: String = row.get("category");
            let altitude_perigee_km: f64 = row.get("altitude_perigee_km");
            let altitude_apogee_km: f64 = row.get("altitude_apogee_km");
            let inclination_deg: f64 = row.get("inclination_deg");
            let period_min: f64 = row.get("period_min");
            let eccentricity: Option<f64> = row.get("eccentricity");
            
            // Create the basic orbit based on category
            let orbit = match category_str.as_str() {
                "LEO" => Orbit::leo(altitude_perigee_km, altitude_apogee_km, inclination_deg),
                "MEO" => Orbit::meo(altitude_perigee_km, altitude_apogee_km, inclination_deg),
                "GEO" => Orbit::geo(inclination_deg),
                "HEO" => Orbit::heo(altitude_perigee_km, altitude_apogee_km, inclination_deg),
                _ => Orbit::custom(altitude_perigee_km, altitude_apogee_km, inclination_deg),
            };
            
            return Ok(orbit);
        }
        
        // If no orbit is found, return a default one
        Err(Error::DatabaseError(format!("No orbit found for satellite {}", satellite_id)))
    }
    
    /// Get payloads for a satellite
    async fn get_payloads_for_satellite(&self, satellite_id: &str) -> Result<Vec<Payload>> {
        let rows = sqlx::query(
            "SELECT * FROM payloads WHERE satellite_id = ?"
        )
        .bind(satellite_id)
        .fetch_all(&self.conn.pool)
        .await
        .map_err(|e| Error::DatabaseError(format!("Failed to fetch payloads: {}", e)))?;
        
        let mut payloads = Vec::new();
        
        for row in rows {
            let name: String = row.get("name");
            let sensor_type_str: String = row.get("sensor_type");
            let resolution_m: Option<f64> = row.get("resolution_m");
            
            // Convert sensor type from string
            let sensor_type = match sensor_type_str.as_str() {
                "Optical" => crate::core::models::payload::SensorType::Optical,
                "Radar" => crate::core::models::payload::SensorType::Radar,
                "Infrared" => crate::core::models::payload::SensorType::Infrared,
                // Add more sensor types as needed
                _ => crate::core::models::payload::SensorType::Custom(sensor_type_str),
            };
            
            // Create a basic payload (simplified for example)
            let mut payload = Payload {
                name,
                sensor_type,
                resolution_m,
                imaging_modes: Vec::new(),
                frequency_bands: Vec::new(),
                power_consumption_w: row.get("power_consumption_w"),
                mass_kg: row.get("mass_kg"),
                purpose: row.get("purpose"),
                manufacturer: row.get("manufacturer"),
            };
            
            payloads.push(payload);
        }
        
        Ok(payloads)
    }
    
    /// Get sources for a satellite
    async fn get_sources_for_satellite(&self, satellite_id: &str) -> Result<Vec<Source>> {
        let rows = sqlx::query(
            "SELECT * FROM sources WHERE satellite_id = ?"
        )
        .bind(satellite_id)
        .fetch_all(&self.conn.pool)
        .await
        .map_err(|e| Error::DatabaseError(format!("Failed to fetch sources: {}", e)))?;
        
        let mut sources = Vec::new();
        
        for row in rows {
            let name: String = row.get("name");
            let source_type_str: String = row.get("source_type");
            let reliability_str: String = row.get("reliability");
            
            // Convert source type from string
            let source_type = match source_type_str.as_str() {
                "Government" => crate::core::models::source::SourceType::Government,
                "Military" => crate::core::models::source::SourceType::Military,
                "Academic" => crate::core::models::source::SourceType::Academic,
                // Add more source types as needed
                _ => crate::core::models::source::SourceType::Custom(source_type_str),
            };
            
            // Convert reliability level from string
            let reliability = match reliability_str.as_str() {
                "Confirmed" => crate::core::models::source::ReliabilityLevel::Confirmed,
                "Likely" => crate::core::models::source::ReliabilityLevel::Likely,
                "Possible" => crate::core::models::source::ReliabilityLevel::Possible,
                // Add more reliability levels as needed
                _ => crate::core::models::source::ReliabilityLevel::Unknown,
            };
            
            // Create a basic source
            let source = Source::new(name, source_type, reliability)
                .with_url(row.get::<Option<String>, _>("url").unwrap_or_default())
                .with_notes(row.get::<Option<String>, _>("notes").unwrap_or_default());
            
            sources.push(source);
        }
        
        Ok(sources)
    }
}

impl Repository<Satellite> for SqliteSatelliteRepository {
    fn find_by_id(&self, id: &str) -> Result<Option<Satellite>> {
        let fut = async {
            let row = sqlx::query(
                "SELECT * FROM satellites WHERE id = ?"
            )
            .bind(id)
            .fetch_optional(&self.conn.pool)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to fetch satellite: {}", e)))?;
            
            if let Some(row) = row {
                let satellite = self.row_to_satellite(row).await?;
                Ok(Some(satellite))
            } else {
                Ok(None)
            }
        };
        
        // We need to adapt from async to sync because Repository trait isn't async
        // In a real implementation, consider making Repository trait async
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| Error::DatabaseError(format!("Failed to create runtime: {}", e)))?;
        
        rt.block_on(fut)
    }
    
    fn find_all(&self) -> Result<Vec<Satellite>> {
        let fut = async {
            let rows = sqlx::query(
                "SELECT * FROM satellites"
            )
            .fetch_all(&self.conn.pool)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to fetch satellites: {}", e)))?;
            
            let mut satellites = Vec::new();
            
            for row in rows {
                let satellite = self.row_to_satellite(row).await?;
                satellites.push(satellite);
            }
            
            Ok(satellites)
        };
        
        // We need to adapt from async to sync because Repository trait isn't async
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| Error::DatabaseError(format!("Failed to create runtime: {}", e)))?;
        
        rt.block_on(fut)
    }
    
    fn save(&self, entity: &Satellite) -> Result<()> {
        let fut = async {
            // Serialize roles to JSON
            let roles_json = serde_json::to_string(&entity.roles)
                .map_err(|e| Error::DatabaseError(format!("Failed to serialize roles: {}", e)))?;
            
            // Serialize the entire entity for the data column
            let data_json = serde_json::to_string(entity)
                .map_err(|e| Error::DatabaseError(format!("Failed to serialize satellite: {}", e)))?;
            
            // Start a transaction
            let mut tx = self.conn.pool.begin().await
                .map_err(|e| Error::DatabaseError(format!("Failed to begin transaction: {}", e)))?;
            
            // Check if the satellite exists
            let existing = sqlx::query("SELECT COUNT(*) as count FROM satellites WHERE id = ?")
                .bind(&entity.id)
                .fetch_one(&mut tx)
                .await
                .map_err(|e| Error::DatabaseError(format!("Failed to check satellite existence: {}", e)))?;
            
            let count: i64 = existing.get("count");
            
            if count > 0 {
                // Update existing satellite
                sqlx::query(
                    "UPDATE satellites SET 
                     name = ?, 
                     code = ?, 
                     country = ?, 
                     operator = ?, 
                     roles = ?, 
                     status = ?, 
                     manufacturer = ?, 
                     program = ?, 
                     last_updated = ?, 
                     data = ? 
                     WHERE id = ?"
                )
                .bind(&entity.name)
                .bind(&entity.code)
                .bind(&entity.country.to_string())
                .bind(&entity.operator.to_string())
                .bind(&roles_json)
                .bind(&entity.status.to_string())
                .bind(&entity.manufacturer)
                .bind(&entity.program)
                .bind(&entity.last_updated)
                .bind(&data_json)
                .bind(&entity.id)
                .execute(&mut tx)
                .await
                .map_err(|e| Error::DatabaseError(format!("Failed to update satellite: {}", e)))?;
            } else {
                // Insert new satellite
                sqlx::query(
                    "INSERT INTO satellites 
                     (id, name, code, country, operator, roles, status, manufacturer, program, last_updated, data) 
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
                )
                .bind(&entity.id)
                .bind(&entity.name)
                .bind(&entity.code)
                .bind(&entity.country.to_string())
                .bind(&entity.operator.to_string())
                .bind(&roles_json)
                .bind(&entity.status.to_string())
                .bind(&entity.manufacturer)
                .bind(&entity.program)
                .bind(&entity.last_updated)
                .bind(&data_json)
                .execute(&mut tx)
                .await
                .map_err(|e| Error::DatabaseError(format!("Failed to insert satellite: {}", e)))?;
            }
            
            // Save orbit
            self.save_orbit(&mut tx, &entity.id, &entity.orbit).await?;
            
            // Save payloads
            self.save_payloads(&mut tx, &entity.id, &entity.payloads).await?;
            
            // Save launch history
            self.save_launch_history(&mut tx, &entity.id, &entity.launch_history).await?;
            
            // Save sources
            self.save_sources(&mut tx, &entity.id, &entity.sources).await?;
            
            // Commit the transaction
            tx.commit().await
                .map_err(|e| Error::DatabaseError(format!("Failed to commit transaction: {}", e)))?;
            
            Ok(())
        };
        
        // We need to adapt from async to sync because Repository trait isn't async
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| Error::DatabaseError(format!("Failed to create runtime: {}", e)))?;
        
        rt.block_on(fut)
    }
    
    fn delete(&self, id: &str) -> Result<bool> {
        let fut = async {
            // Start a transaction
            let mut tx = self.conn.pool.begin().await
                .map_err(|e| Error::DatabaseError(format!("Failed to begin transaction: {}", e)))?;
            
            // Delete satellite (cascades to related tables due to foreign key constraints)
            let result = sqlx::query("DELETE FROM satellites WHERE id = ?")
                .bind(id)
                .execute(&mut tx)
                .await
                .map_err(|e| Error::DatabaseError(format!("Failed to delete satellite: {}", e)))?;
            
            // Commit the transaction
            tx.commit().await
                .map_err(|e| Error::DatabaseError(format!("Failed to commit transaction: {}", e)))?;
            
            Ok(result.rows_affected() > 0)
        };
        
        // We need to adapt from async to sync because Repository trait isn't async
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| Error::DatabaseError(format!("Failed to create runtime: {}", e)))?;
        
        rt.block_on(fut)
    }
    
    fn count(&self) -> Result<i64> {
        let fut = async {
            let row = sqlx::query("SELECT COUNT(*) as count FROM satellites")
                .fetch_one(&self.conn.pool)
                .await
                .map_err(|e| Error::DatabaseError(format!("Failed to count satellites: {}", e)))?;
            
            let count: i64 = row.get("count");
            Ok(count)
        };
        
        // We need to adapt from async to sync because Repository trait isn't async
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| Error::DatabaseError(format!("Failed to create runtime: {}", e)))?;
        
        rt.block_on(fut)
    }
}

impl SqliteSatelliteRepository {
    /// Save orbit data
    async fn save_orbit<'a>(&self, tx: &mut sqlx::Transaction<'a, sqlx::Sqlite>, satellite_id: &str, orbit: &Orbit) -> Result<()> {
        // Check if an orbit already exists for this satellite
        let existing = sqlx::query("SELECT COUNT(*) as count FROM orbits WHERE satellite_id = ?")
            .bind(satellite_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to check orbit existence: {}", e)))?;
        
        let count: i64 = existing.get("count");
        
        // Serialize orbit data
        let data_json = serde_json::to_string(orbit)
            .map_err(|e| Error::DatabaseError(format!("Failed to serialize orbit: {}", e)))?;
        
        if count > 0 {
            // Update existing orbit
            sqlx::query(
                "UPDATE orbits SET 
                 category = ?, 
                 altitude_perigee_km = ?, 
                 altitude_apogee_km = ?, 
                 inclination_deg = ?, 
                 period_min = ?, 
                 eccentricity = ?, 
                 semi_major_axis_km = ?, 
                 raan_deg = ?, 
                 arg_perigee_deg = ?, 
                 data = ? 
                 WHERE satellite_id = ?"
            )
            .bind(orbit.category.to_string())
            .bind(orbit.altitude_perigee_km)
            .bind(orbit.altitude_apogee_km)
            .bind(orbit.inclination_deg)
            .bind(orbit.period_min)
            .bind(orbit.eccentricity)
            .bind(orbit.semi_major_axis_km)
            .bind(orbit.raan_deg)
            .bind(orbit.arg_perigee_deg)
            .bind(&data_json)
            .bind(satellite_id)
            .execute(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to update orbit: {}", e)))?;
        } else {
            // Insert new orbit
            sqlx::query(
                "INSERT INTO orbits 
                 (satellite_id, category, altitude_perigee_km, altitude_apogee_km, inclination_deg, 
                  period_min, eccentricity, semi_major_axis_km, raan_deg, arg_perigee_deg, data) 
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
            )
            .bind(satellite_id)
            .bind(orbit.category.to_string())
            .bind(orbit.altitude_perigee_km)
            .bind(orbit.altitude_apogee_km)
            .bind(orbit.inclination_deg)
            .bind(orbit.period_min)
            .bind(orbit.eccentricity)
            .bind(orbit.semi_major_axis_km)
            .bind(orbit.raan_deg)
            .bind(orbit.arg_perigee_deg)
            .bind(&data_json)
            .execute(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to insert orbit: {}", e)))?;
        }
        
        Ok(())
    }
    
    /// Save payloads
    async fn save_payloads<'a>(&self, tx: &mut sqlx::Transaction<'a, sqlx::Sqlite>, satellite_id: &str, payloads: &[Payload]) -> Result<()> {
        // Delete existing payloads for this satellite
        sqlx::query("DELETE FROM payloads WHERE satellite_id = ?")
            .bind(satellite_id)
            .execute(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to delete payloads: {}", e)))?;
        
        // Insert new payloads
        for payload in payloads {
            // Serialize imaging modes and frequency bands
            let imaging_modes_json = serde_json::to_string(&payload.imaging_modes)
                .map_err(|e| Error::DatabaseError(format!("Failed to serialize imaging modes: {}", e)))?;
            
            let frequency_bands_json = serde_json::to_string(&payload.frequency_bands)
                .map_err(|e| Error::DatabaseError(format!("Failed to serialize frequency bands: {}", e)))?;
            
            // Serialize the entire payload for the data column
            let data_json = serde_json::to_string(payload)
                .map_err(|e| Error::DatabaseError(format!("Failed to serialize payload: {}", e)))?;
            
            sqlx::query(
                "INSERT INTO payloads 
                 (satellite_id, name, sensor_type, resolution_m, imaging_modes, frequency_bands, 
                  power_consumption_w, mass_kg, purpose, manufacturer, data) 
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
            )
            .bind(satellite_id)
            .bind(&payload.name)
            .bind(payload.sensor_type.to_string())
            .bind(payload.resolution_m)
            .bind(&imaging_modes_json)
            .bind(&frequency_bands_json)
            .bind(payload.power_consumption_w)
            .bind(payload.mass_kg)
            .bind(&payload.purpose)
            .bind(&payload.manufacturer)
            .bind(&data_json)
            .execute(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to insert payload: {}", e)))?;
        }
        
        Ok(())
    }
    
    /// Save launch history
    async fn save_launch_history<'a>(&self, tx: &mut sqlx::Transaction<'a, sqlx::Sqlite>, satellite_id: &str, launch_history: &crate::core::models::LaunchHistory) -> Result<()> {
        // Check if launch history already exists for this satellite
        let existing = sqlx::query("SELECT COUNT(*) as count FROM launch_history WHERE satellite_id = ?")
            .bind(satellite_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to check launch history existence: {}", e)))?;
        
        let count: i64 = existing.get("count");
        
        // Serialize launch history data
        let data_json = serde_json::to_string(launch_history)
            .map_err(|e| Error::DatabaseError(format!("Failed to serialize launch history: {}", e)))?;
        
        if count > 0 {
            // Update existing launch history
            sqlx::query(
                "UPDATE launch_history SET 
                 first_launch = ?, 
                 latest_launch = ?, 
                 launch_vehicle = ?, 
                 launch_site = ?, 
                 data = ? 
                 WHERE satellite_id = ?"
            )
            .bind(launch_history.first_launch)
            .bind(launch_history.latest_launch)
            .bind(launch_history.launch_vehicle.as_ref().map(|v| v.to_string()))
            .bind(launch_history.launch_site.as_ref().map(|s| s.to_string()))
            .bind(&data_json)
            .bind(satellite_id)
            .execute(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to update launch history: {}", e)))?;
        } else {
            // Insert new launch history
            sqlx::query(
                "INSERT INTO launch_history 
                 (satellite_id, first_launch, latest_launch, launch_vehicle, launch_site, data) 
                 VALUES (?, ?, ?, ?, ?, ?)"
            )
            .bind(satellite_id)
            .bind(launch_history.first_launch)
            .bind(launch_history.latest_launch)
            .bind(launch_history.launch_vehicle.as_ref().map(|v| v.to_string()))
            .bind(launch_history.launch_site.as_ref().map(|s| s.to_string()))
            .bind(&data_json)
            .execute(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to insert launch history: {}", e)))?;
        }
        
        Ok(())
    }
    
    /// Save sources
    async fn save_sources<'a>(&self, tx: &mut sqlx::Transaction<'a, sqlx::Sqlite>, satellite_id: &str, sources: &[Source]) -> Result<()> {
        // Delete existing sources for this satellite
        sqlx::query("DELETE FROM sources WHERE satellite_id = ?")
            .bind(satellite_id)
            .execute(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to delete sources: {}", e)))?;
        
        // Insert new sources
        for source in sources {
            // Serialize authors
            let authors_json = serde_json::to_string(&source.authors)
                .map_err(|e| Error::DatabaseError(format!("Failed to serialize authors: {}", e)))?;
            
            sqlx::query(
                "INSERT INTO sources 
                 (satellite_id, name, source_type, url, publication_date, access_date, 
                  reliability, classification, authors, notes, citation) 
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
            )
            .bind(satellite_id)
            .bind(&source.name)
            .bind(source.source_type.to_string())
            .bind(&source.url)
            .bind(source.publication_date)
            .bind(source.access_date)
            .bind(source.reliability.to_string())
            .bind(source.classification.to_string())
            .bind(&authors_json)
            .bind(&source.notes)
            .bind(&source.citation)
            .execute(&mut **tx)
            .await
            .map_err(|e| Error::DatabaseError(format!("Failed to insert source: {}", e)))?;
        }
        
        Ok(())
    }
} 