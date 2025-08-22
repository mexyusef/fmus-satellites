//! Coverage model for satellite analysis

use std::fmt;
use chrono::{DateTime, Utc, Duration};
use serde::{Serialize, Deserialize};

/// Satellite coverage analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coverage {
    /// Minimum latitude covered in degrees
    pub min_latitude_deg: f64,
    
    /// Maximum latitude covered in degrees
    pub max_latitude_deg: f64,
    
    /// Minimum longitude covered in degrees (may wrap around)
    pub min_longitude_deg: Option<f64>,
    
    /// Maximum longitude covered in degrees (may wrap around)
    pub max_longitude_deg: Option<f64>,
    
    /// Whether the satellite has global coverage
    pub is_global: bool,
    
    /// Whether the satellite has polar coverage
    pub is_polar: bool,
    
    /// Coverage area in square kilometers
    pub area_sq_km: f64,
    
    /// Revisit time in minutes (time between passes over the same location)
    pub revisit_time_min: Option<f64>,
    
    /// Start time of the coverage analysis
    pub start_time: Option<DateTime<Utc>>,
    
    /// End time of the coverage analysis
    pub end_time: Option<DateTime<Utc>>,
    
    /// Resolution in kilometers (distance between coverage points)
    pub resolution_km: f64,
    
    /// Coverage percentage of Earth's surface
    pub coverage_percentage: f64,
    
    /// Access times for specific locations (location coordinates -> access times)
    pub access_times: Option<Vec<AccessPeriod>>,
}

/// Access period for a specific location
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessPeriod {
    /// Latitude in degrees
    pub latitude_deg: f64,
    
    /// Longitude in degrees
    pub longitude_deg: f64,
    
    /// Start time of the access period
    pub start_time: DateTime<Utc>,
    
    /// End time of the access period
    pub end_time: DateTime<Utc>,
    
    /// Maximum elevation angle in degrees
    pub max_elevation_deg: f64,
    
    /// Duration of access in seconds
    pub duration_sec: f64,
}

impl Default for Coverage {
    fn default() -> Self {
        Self {
            min_latitude_deg: -90.0,
            max_latitude_deg: 90.0,
            min_longitude_deg: Some(-180.0),
            max_longitude_deg: Some(180.0),
            is_global: true,
            is_polar: true,
            area_sq_km: 510_072_000.0, // Earth's surface area
            revisit_time_min: None,
            start_time: None,
            end_time: None,
            resolution_km: 100.0,
            coverage_percentage: 100.0,
            access_times: None,
        }
    }
}

impl fmt::Display for Coverage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_global {
            write!(f, "Global coverage")?;
        } else {
            write!(
                f,
                "Coverage: Lat [{:.1}°, {:.1}°]",
                self.min_latitude_deg, self.max_latitude_deg
            )?;
            
            if let (Some(min_lon), Some(max_lon)) = (self.min_longitude_deg, self.max_longitude_deg) {
                write!(f, ", Lon [{:.1}°, {:.1}°]", min_lon, max_lon)?;
            }
        }
        
        if let Some(revisit) = self.revisit_time_min {
            write!(f, ", Revisit: {:.1} min", revisit)?;
        }
        
        if !self.is_global {
            write!(f, ", {:.1}% of Earth", self.coverage_percentage)?;
        }
        
        Ok(())
    }
}

impl AccessPeriod {
    /// Create a new access period
    pub fn new(
        latitude_deg: f64,
        longitude_deg: f64,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        max_elevation_deg: f64,
    ) -> Self {
        let duration_sec = (end_time - start_time).num_seconds() as f64;
        
        Self {
            latitude_deg,
            longitude_deg,
            start_time,
            end_time,
            max_elevation_deg,
            duration_sec,
        }
    }
    
    /// Get the duration of the access period
    pub fn duration(&self) -> Duration {
        self.end_time - self.start_time
    }
    
    /// Check if a given time is within this access period
    pub fn contains(&self, time: DateTime<Utc>) -> bool {
        time >= self.start_time && time <= self.end_time
    }
} 