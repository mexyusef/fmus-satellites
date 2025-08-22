//! SQL query utilities for database operations

use crate::core::error::{Error, Result};
use crate::core::models::{Satellite, Country, Operator, Status};
use super::ConnectionPool;

/// Criteria for filtering satellites
pub struct SatelliteQuery {
    /// Filter by country
    pub country: Option<Country>,
    
    /// Filter by operator
    pub operator: Option<Operator>,
    
    /// Filter by status
    pub status: Option<Status>,
    
    /// Search by name or ID
    pub search: Option<String>,
    
    /// Minimum altitude in km
    pub min_altitude_km: Option<f64>,
    
    /// Maximum altitude in km
    pub max_altitude_km: Option<f64>,
    
    /// Minimum inclination in degrees
    pub min_inclination_deg: Option<f64>,
    
    /// Maximum inclination in degrees
    pub max_inclination_deg: Option<f64>,
    
    /// Limit number of results
    pub limit: Option<i64>,
    
    /// Skip number of results (for pagination)
    pub offset: Option<i64>,
}

impl SatelliteQuery {
    /// Create a new query with no filters
    pub fn new() -> Self {
        Self {
            country: None,
            operator: None,
            status: None,
            search: None,
            min_altitude_km: None,
            max_altitude_km: None,
            min_inclination_deg: None,
            max_inclination_deg: None,
            limit: None,
            offset: None,
        }
    }
    
    /// Filter by country
    pub fn with_country(mut self, country: Country) -> Self {
        self.country = Some(country);
        self
    }
    
    /// Filter by operator
    pub fn with_operator(mut self, operator: Operator) -> Self {
        self.operator = Some(operator);
        self
    }
    
    /// Filter by status
    pub fn with_status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }
    
    /// Search by name or ID
    pub fn with_search<S: Into<String>>(mut self, search: S) -> Self {
        self.search = Some(search.into());
        self
    }
    
    /// Filter by altitude range
    pub fn with_altitude_range(mut self, min_km: f64, max_km: f64) -> Self {
        self.min_altitude_km = Some(min_km);
        self.max_altitude_km = Some(max_km);
        self
    }
    
    /// Filter by inclination range
    pub fn with_inclination_range(mut self, min_deg: f64, max_deg: f64) -> Self {
        self.min_inclination_deg = Some(min_deg);
        self.max_inclination_deg = Some(max_deg);
        self
    }
    
    /// Set limit and offset for pagination
    pub fn with_pagination(mut self, limit: i64, offset: i64) -> Self {
        self.limit = Some(limit);
        self.offset = Some(offset);
        self
    }
    
    /// Build a SQL query string for SQLite
    pub fn build_sqlite_query(&self) -> (String, Vec<(String, String)>) {
        let mut query = String::from(
            "SELECT s.* FROM satellites s
             JOIN orbits o ON s.id = o.satellite_id
             WHERE 1=1"
        );
        
        let mut params = Vec::new();
        
        if let Some(country) = &self.country {
            query.push_str(" AND s.country = ?");
            params.push(("country".to_string(), country.to_string()));
        }
        
        if let Some(operator) = &self.operator {
            query.push_str(" AND s.operator = ?");
            params.push(("operator".to_string(), operator.to_string()));
        }
        
        if let Some(status) = &self.status {
            query.push_str(" AND s.status = ?");
            params.push(("status".to_string(), status.to_string()));
        }
        
        if let Some(search) = &self.search {
            query.push_str(" AND (s.name LIKE ? OR s.id LIKE ?)");
            let search_pattern = format!("%{}%", search);
            params.push(("search_name".to_string(), search_pattern.clone()));
            params.push(("search_id".to_string(), search_pattern));
        }
        
        if let Some(min_altitude) = self.min_altitude_km {
            query.push_str(" AND o.altitude_perigee_km >= ?");
            params.push(("min_altitude".to_string(), min_altitude.to_string()));
        }
        
        if let Some(max_altitude) = self.max_altitude_km {
            query.push_str(" AND o.altitude_apogee_km <= ?");
            params.push(("max_altitude".to_string(), max_altitude.to_string()));
        }
        
        if let Some(min_inclination) = self.min_inclination_deg {
            query.push_str(" AND o.inclination_deg >= ?");
            params.push(("min_inclination".to_string(), min_inclination.to_string()));
        }
        
        if let Some(max_inclination) = self.max_inclination_deg {
            query.push_str(" AND o.inclination_deg <= ?");
            params.push(("max_inclination".to_string(), max_inclination.to_string()));
        }
        
        // Add order by
        query.push_str(" ORDER BY s.name");
        
        // Add limit and offset
        if let Some(limit) = self.limit {
            query.push_str(" LIMIT ?");
            params.push(("limit".to_string(), limit.to_string()));
        }
        
        if let Some(offset) = self.offset {
            query.push_str(" OFFSET ?");
            params.push(("offset".to_string(), offset.to_string()));
        }
        
        (query, params)
    }
    
    /// Build a SQL query string for PostgreSQL
    pub fn build_postgres_query(&self) -> (String, Vec<(String, String)>) {
        let mut query = String::from(
            "SELECT s.* FROM satellites s
             JOIN orbits o ON s.id = o.satellite_id
             WHERE 1=1"
        );
        
        let mut params = Vec::new();
        
        if let Some(country) = &self.country {
            query.push_str(" AND s.country = $");
            params.push(("country".to_string(), country.to_string()));
        }
        
        if let Some(operator) = &self.operator {
            query.push_str(" AND s.operator = $");
            params.push(("operator".to_string(), operator.to_string()));
        }
        
        if let Some(status) = &self.status {
            query.push_str(" AND s.status = $");
            params.push(("status".to_string(), status.to_string()));
        }
        
        if let Some(search) = &self.search {
            query.push_str(" AND (s.name ILIKE $ OR s.id ILIKE $)");
            let search_pattern = format!("%{}%", search);
            params.push(("search_name".to_string(), search_pattern.clone()));
            params.push(("search_id".to_string(), search_pattern));
        }
        
        if let Some(min_altitude) = self.min_altitude_km {
            query.push_str(" AND o.altitude_perigee_km >= $");
            params.push(("min_altitude".to_string(), min_altitude.to_string()));
        }
        
        if let Some(max_altitude) = self.max_altitude_km {
            query.push_str(" AND o.altitude_apogee_km <= $");
            params.push(("max_altitude".to_string(), max_altitude.to_string()));
        }
        
        if let Some(min_inclination) = self.min_inclination_deg {
            query.push_str(" AND o.inclination_deg >= $");
            params.push(("min_inclination".to_string(), min_inclination.to_string()));
        }
        
        if let Some(max_inclination) = self.max_inclination_deg {
            query.push_str(" AND o.inclination_deg <= $");
            params.push(("max_inclination".to_string(), max_inclination.to_string()));
        }
        
        // Add order by
        query.push_str(" ORDER BY s.name");
        
        // Add limit and offset
        if let Some(limit) = self.limit {
            query.push_str(" LIMIT $");
            params.push(("limit".to_string(), limit.to_string()));
        }
        
        if let Some(offset) = self.offset {
            query.push_str(" OFFSET $");
            params.push(("offset".to_string(), offset.to_string()));
        }
        
        // Replace placeholders with proper numbered parameters
        let mut counter = 1;
        for (_, _) in &params {
            let placeholder = format!("$");
            let replacement = format!("${}", counter);
            query = query.replacen(&placeholder, &replacement, 1);
            counter += 1;
        }
        
        (query, params)
    }
}

/// Execute a satellite query
pub async fn execute_satellite_query(conn: &ConnectionPool, query: &SatelliteQuery) -> Result<Vec<sqlx::any::AnyRow>> {
    if conn.is_sqlite() {
        let (query_str, params) = query.build_sqlite_query();
        
        // This is a simplification; in a real implementation,
        // you would need to properly bind parameters to the query
        // SQLx doesn't support dynamic parameter binding easily,
        // so this would require more complex handling
        
        return Err(Error::DatabaseError(
            "Dynamic query execution not implemented for SQLite".to_string()
        ));
    } else if conn.is_postgres() {
        let (query_str, params) = query.build_postgres_query();
        
        // Same limitation as above
        
        return Err(Error::DatabaseError(
            "Dynamic query execution not implemented for PostgreSQL".to_string()
        ));
    }
    
    Err(Error::DatabaseError("Unsupported database type".to_string()))
} 