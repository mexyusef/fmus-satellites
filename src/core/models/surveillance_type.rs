//! Surveillance type definitions for satellites

use std::fmt;
use serde::{Serialize, Deserialize};

/// Types of surveillance capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SurveillanceType {
    /// Optical imaging
    Optical,
    
    /// Infrared imaging
    Infrared,
    
    /// Radar imaging (e.g., SAR)
    Radar,
    
    /// Multispectral imaging (multiple bands)
    Multispectral,
    
    /// Hyperspectral imaging (many narrow bands)
    Hyperspectral,
    
    /// Custom type
    Custom(String),
}

impl fmt::Display for SurveillanceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SurveillanceType::Optical => write!(f, "Optical"),
            SurveillanceType::Infrared => write!(f, "Infrared"),
            SurveillanceType::Radar => write!(f, "Radar"),
            SurveillanceType::Multispectral => write!(f, "Multispectral"),
            SurveillanceType::Hyperspectral => write!(f, "Hyperspectral"),
            SurveillanceType::Custom(name) => write!(f, "{}", name),
        }
    }
} 