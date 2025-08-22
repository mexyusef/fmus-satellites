//! Role definitions for satellites

use std::fmt;
use serde::{Serialize, Deserialize};

/// Types of surveillance capabilities
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurveillanceType {
    /// Optical imaging
    Optical,
    
    /// Synthetic aperture radar
    SAR,
    
    /// Infrared imaging
    Infrared,
    
    /// Hyperspectral imaging
    Hyperspectral,
    
    /// Ocean surveillance
    Ocean,
    
    /// Ground moving target indicator
    GMTI,
    
    /// Electronic intelligence
    Elint,
    
    /// Signal intelligence
    Sigint,
    
    /// Missile detection
    MissileDetection,
    
    /// Nuclear detection
    NuclearDetection,
    
    /// Custom surveillance type
    Custom(String),
}

impl fmt::Display for SurveillanceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SurveillanceType::Optical => write!(f, "Optical"),
            SurveillanceType::SAR => write!(f, "SAR"),
            SurveillanceType::Infrared => write!(f, "Infrared"),
            SurveillanceType::Hyperspectral => write!(f, "Hyperspectral"),
            SurveillanceType::Ocean => write!(f, "Ocean"),
            SurveillanceType::GMTI => write!(f, "GMTI"),
            SurveillanceType::Elint => write!(f, "ELINT"),
            SurveillanceType::Sigint => write!(f, "SIGINT"),
            SurveillanceType::MissileDetection => write!(f, "Missile Detection"),
            SurveillanceType::NuclearDetection => write!(f, "Nuclear Detection"),
            SurveillanceType::Custom(name) => write!(f, "{}", name),
        }
    }
}

/// Satellite roles
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Role {
    /// Reconnaissance satellites
    Reconnaissance,
    
    /// Surveillance satellites with specified types
    Surveillance {
        /// Types of surveillance capabilities
        types: Vec<SurveillanceType>,
    },
    
    /// Communications satellites
    Communications,
    
    /// Navigation satellites (GPS, GLONASS, etc.)
    Navigation,
    
    /// Early warning satellites
    EarlyWarning,
    
    /// Signal intelligence satellites
    SignalIntelligence,
    
    /// Electronic intelligence satellites
    ElectronicIntelligence,
    
    /// Anti-satellite capabilities
    AntiSatellite,
    
    /// Experimental or technology demonstration
    Experimental,
    
    /// Weather/meteorological satellites
    Weather,
    
    /// Earth observation
    Imaging,
    
    /// Space situational awareness
    SpaceSituationalAwareness,
    
    /// Custom role
    Custom(String),
}

impl Role {
    /// Create a new surveillance role with specified types
    pub fn surveillance(types: Vec<SurveillanceType>) -> Self {
        Role::Surveillance { types }
    }
    
    /// Check if the role is related to intelligence gathering
    pub fn is_intelligence(&self) -> bool {
        matches!(
            self,
            Role::Reconnaissance
                | Role::SignalIntelligence
                | Role::ElectronicIntelligence
                | Role::Surveillance { .. }
        )
    }
    
    /// Check if the role is offensive or has weapons capabilities
    pub fn is_offensive(&self) -> bool {
        matches!(self, Role::AntiSatellite)
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Role::Reconnaissance => write!(f, "Reconnaissance"),
            Role::Surveillance { types } => {
                write!(f, "Surveillance (")?;
                for (i, t) in types.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", t)?;
                }
                write!(f, ")")
            },
            Role::Communications => write!(f, "Communications"),
            Role::Navigation => write!(f, "Navigation"),
            Role::EarlyWarning => write!(f, "Early Warning"),
            Role::SignalIntelligence => write!(f, "SIGINT"),
            Role::ElectronicIntelligence => write!(f, "ELINT"),
            Role::AntiSatellite => write!(f, "Anti-Satellite"),
            Role::Experimental => write!(f, "Experimental"),
            Role::Weather => write!(f, "Weather"),
            Role::Imaging => write!(f, "Imaging"),
            Role::SpaceSituationalAwareness => write!(f, "Space Situational Awareness"),
            Role::Custom(name) => write!(f, "{}", name),
        }
    }
} 