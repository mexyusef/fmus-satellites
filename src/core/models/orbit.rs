//! Orbit model definition

use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use nalgebra::{Vector3, Matrix3};

use crate::core::error::{Error, Result};

/// Orbit category
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrbitCategory {
    /// Low Earth Orbit (160-2000 km)
    LEO,
    
    /// Medium Earth Orbit (2000-35786 km)
    MEO,
    
    /// Geostationary Orbit (~35786 km)
    GEO,
    
    /// Highly Elliptical Orbit
    HEO,
    
    /// Molniya Orbit (specific type of HEO)
    Molniya,
    
    /// Custom orbit type
    Custom(String),
}

/// Coverage area
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Coverage {
    /// Global coverage
    Global,
    
    /// Regional coverage
    Regional(String),
    
    /// Polar coverage
    Polar,
    
    /// Equatorial coverage
    Equatorial,
    
    /// Custom coverage area
    Custom(String),
}

/// Keplerian elements for orbit definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeplerianElements {
    /// Semi-major axis in kilometers
    pub semi_major_axis_km: f64,
    
    /// Eccentricity (0 to 1)
    pub eccentricity: f64,
    
    /// Inclination in degrees
    pub inclination_deg: f64,
    
    /// Right ascension of the ascending node in degrees
    pub raan_deg: f64,
    
    /// Argument of perigee in degrees
    pub arg_perigee_deg: f64,
    
    /// Mean anomaly in degrees
    pub mean_anomaly_deg: f64,
    
    /// Epoch of the elements
    pub epoch: DateTime<Utc>,
}

impl Default for KeplerianElements {
    fn default() -> Self {
        Self {
            semi_major_axis_km: 0.0,
            eccentricity: 0.0,
            inclination_deg: 0.0,
            raan_deg: 0.0,
            arg_perigee_deg: 0.0,
            mean_anomaly_deg: 0.0,
            epoch: Utc::now(),
        }
    }
}

/// Orbit model representing satellite orbit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Orbit {
    /// Orbit category
    pub category: OrbitCategory,
    
    /// Perigee altitude in kilometers
    pub altitude_perigee_km: f64,
    
    /// Apogee altitude in kilometers
    pub altitude_apogee_km: f64,
    
    /// Inclination in degrees
    pub inclination_deg: f64,
    
    /// Orbital period in minutes
    pub period_min: f64,
    
    /// Eccentricity (0 to 1)
    pub eccentricity: f64,
    
    /// Coverage area
    pub coverage: Coverage,
    
    /// Keplerian elements
    pub parameters: KeplerianElements,
    
    /// Epoch of the orbital elements
    pub epoch: DateTime<Utc>,
}

impl Orbit {
    /// Create a new Low Earth Orbit
    pub fn leo(perigee_km: f64, apogee_km: f64, inclination_deg: f64) -> Self {
        // Calculate period using Kepler's Third Law
        let semi_major_axis_km = (perigee_km + apogee_km) / 2.0 + 6371.0; // Earth radius = 6371 km
        let period_min = 2.0 * std::f64::consts::PI * 
            (semi_major_axis_km.powi(3) / 398600.4418).sqrt() / 60.0; // µ = 398600.4418 km³/s²
        
        let eccentricity = if perigee_km == apogee_km {
            0.0
        } else {
            (apogee_km - perigee_km) / (apogee_km + perigee_km + 2.0 * 6371.0)
        };
        
        let now = Utc::now();
        
        Self {
            category: OrbitCategory::LEO,
            altitude_perigee_km: perigee_km,
            altitude_apogee_km: apogee_km,
            inclination_deg,
            period_min,
            eccentricity,
            coverage: if inclination_deg > 80.0 {
                Coverage::Polar
            } else if inclination_deg < 30.0 {
                Coverage::Equatorial
            } else {
                Coverage::Global
            },
            parameters: KeplerianElements {
                semi_major_axis_km,
                eccentricity,
                inclination_deg,
                raan_deg: 0.0,
                arg_perigee_deg: 0.0,
                mean_anomaly_deg: 0.0,
                epoch: now,
            },
            epoch: now,
        }
    }
    
    /// Create a new Medium Earth Orbit
    pub fn meo(perigee_km: f64, apogee_km: f64, inclination_deg: f64) -> Self {
        // Similar calculation as LEO but with MEO category
        let mut orbit = Self::leo(perigee_km, apogee_km, inclination_deg);
        orbit.category = OrbitCategory::MEO;
        orbit
    }
    
    /// Create a Geostationary Orbit
    pub fn geo() -> Self {
        // Standard GEO orbit
        Self {
            category: OrbitCategory::GEO,
            altitude_perigee_km: 35786.0,
            altitude_apogee_km: 35786.0,
            inclination_deg: 0.0,
            period_min: 1436.0, // 23 hours 56 minutes
            eccentricity: 0.0,
            coverage: Coverage::Equatorial,
            parameters: KeplerianElements {
                semi_major_axis_km: 42157.0, // 35786 + 6371
                eccentricity: 0.0,
                inclination_deg: 0.0,
                raan_deg: 0.0,
                arg_perigee_deg: 0.0,
                mean_anomaly_deg: 0.0,
                epoch: Utc::now(),
            },
            epoch: Utc::now(),
        }
    }
    
    /// Create a Highly Elliptical Orbit
    pub fn heo(perigee_km: f64, apogee_km: f64, inclination_deg: f64) -> Self {
        let mut orbit = Self::leo(perigee_km, apogee_km, inclination_deg);
        orbit.category = OrbitCategory::HEO;
        orbit
    }
    
    /// Create a Molniya Orbit
    pub fn molniya(perigee_km: f64, apogee_km: f64) -> Self {
        // Molniya orbits have ~63.4° inclination and 12-hour period
        let mut orbit = Self::heo(perigee_km, apogee_km, 63.4);
        orbit.category = OrbitCategory::Molniya;
        orbit.period_min = 718.0; // 12 hours
        
        // Update Keplerian elements
        orbit.parameters.inclination_deg = 63.4;
        orbit.parameters.arg_perigee_deg = 270.0; // Apogee over Northern Hemisphere
        
        orbit
    }
    
    /// Create a custom orbit
    pub fn custom<S: Into<String>>(
        name: S,
        perigee_km: f64,
        apogee_km: f64,
        inclination_deg: f64,
        period_min: f64,
    ) -> Self {
        let mut orbit = Self::leo(perigee_km, apogee_km, inclination_deg);
        orbit.category = OrbitCategory::Custom(name.into());
        orbit.period_min = period_min;
        orbit
    }
    
    /// Calculate distance from Earth center
    pub fn distance_at_true_anomaly(&self, true_anomaly_deg: f64) -> f64 {
        let true_anomaly_rad = true_anomaly_deg.to_radians();
        let p = self.parameters.semi_major_axis_km * (1.0 - self.parameters.eccentricity.powi(2));
        
        p / (1.0 + self.parameters.eccentricity * true_anomaly_rad.cos())
    }
    
    /// Calculate orbital velocity at a specific point
    pub fn velocity_at_true_anomaly(&self, true_anomaly_deg: f64) -> f64 {
        let mu = 398600.4418; // Earth's gravitational parameter in km³/s²
        let r = self.distance_at_true_anomaly(true_anomaly_deg);
        
        (mu * (2.0 / r - 1.0 / self.parameters.semi_major_axis_km)).sqrt()
    }
    
    /// Convert Keplerian elements to position and velocity vectors
    pub fn to_position_velocity(&self, true_anomaly_deg: f64) -> Result<(Vector3<f64>, Vector3<f64>)> {
        // This is a simplified implementation
        // A complete implementation would use proper orbital mechanics calculations
        Err(Error::Other("Not implemented".into()))
    }
    
    /// Calculate orbital period using Kepler's Third Law
    pub fn calculate_period(&self) -> f64 {
        let mu = 398600.4418; // Earth's gravitational parameter in km³/s²
        let a = self.parameters.semi_major_axis_km;
        
        2.0 * std::f64::consts::PI * (a.powi(3) / mu).sqrt() / 60.0 // period in minutes
    }
} 