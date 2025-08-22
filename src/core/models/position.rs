//! Position definitions for satellites

use std::fmt;
use serde::{Serialize, Deserialize};
use nalgebra::Vector3;

/// Position in space with cartesian coordinates
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Position {
    /// X coordinate in kilometers
    pub x_km: f64,
    
    /// Y coordinate in kilometers
    pub y_km: f64,
    
    /// Z coordinate in kilometers
    pub z_km: f64,
    
    /// Latitude in degrees
    pub latitude_deg: f64,
    
    /// Longitude in degrees
    pub longitude_deg: f64,
    
    /// Altitude in kilometers
    pub altitude_km: f64,
}

impl Position {
    /// Create a new position from cartesian coordinates
    pub fn from_cartesian(x_km: f64, y_km: f64, z_km: f64) -> Self {
        // Convert cartesian to spherical coordinates
        let r = (x_km.powi(2) + y_km.powi(2) + z_km.powi(2)).sqrt();
        let latitude_deg = (z_km / r).asin().to_degrees();
        let longitude_deg = y_km.atan2(x_km).to_degrees();
        
        // Earth radius is approximately 6371 km
        let altitude_km = r - 6371.0;
        
        Self {
            x_km,
            y_km,
            z_km,
            latitude_deg,
            longitude_deg,
            altitude_km,
        }
    }
    
    /// Create a new position from geographic coordinates
    pub fn from_geographic(latitude_deg: f64, longitude_deg: f64, altitude_km: f64) -> Self {
        // Convert geographic to cartesian coordinates
        // Earth radius is approximately 6371 km
        let r = 6371.0 + altitude_km;
        let lat_rad = latitude_deg.to_radians();
        let lon_rad = longitude_deg.to_radians();
        
        let x_km = r * lat_rad.cos() * lon_rad.cos();
        let y_km = r * lat_rad.cos() * lon_rad.sin();
        let z_km = r * lat_rad.sin();
        
        Self {
            x_km,
            y_km,
            z_km,
            latitude_deg,
            longitude_deg,
            altitude_km,
        }
    }
    
    /// Convert to vector
    pub fn to_vector(&self) -> Vector3<f64> {
        Vector3::new(self.x_km, self.y_km, self.z_km)
    }
    
    /// Calculate distance from another position in kilometers
    pub fn distance(&self, other: &Position) -> f64 {
        let dx = self.x_km - other.x_km;
        let dy = self.y_km - other.y_km;
        let dz = self.z_km - other.z_km;
        
        (dx.powi(2) + dy.powi(2) + dz.powi(2)).sqrt()
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Lat: {:.4}°, Lon: {:.4}°, Alt: {:.1} km",
            self.latitude_deg, self.longitude_deg, self.altitude_km
        )
    }
} 