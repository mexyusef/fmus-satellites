//! Operator definitions for satellite operations

use std::fmt;
use serde::{Serialize, Deserialize};

/// Satellite operators
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Operator {
    // United States
    /// National Reconnaissance Office (USA)
    NRO,
    /// National Geospatial-Intelligence Agency (USA)
    NGA,
    /// National Security Agency (USA)
    NSA,
    /// United States Space Force
    USSF,
    /// National Oceanic and Atmospheric Administration (USA)
    NOAA,
    /// National Aeronautics and Space Administration (USA)
    NASA,
    
    // Russia
    /// Russian Aerospace Forces
    VKS,
    /// Roscosmos State Corporation
    Roscosmos,
    /// Russian Space Forces
    VKO,
    
    // China
    /// People's Liberation Army Strategic Support Force (China)
    PLASSF,
    /// China National Space Administration
    CNSA,
    
    // Military organizations
    /// United States Department of Defense
    DOD,
    /// Ministry of Defence (UK)
    MOD_UK,
    /// Ministry of Defence (Russia)
    MOD_Russia,
    /// Ministry of National Defense (China)
    MND_China,
    /// Ministry of Defense (Japan)
    MOD_Japan,
    /// Ministry of Defence (India)
    MOD_India,
    /// Israel Defense Forces
    IDF,
    
    // International organizations
    /// European Space Agency
    ESA,
    /// North Atlantic Treaty Organization
    NATO,
    
    // Commercial operators frequently used for military purposes
    /// Space Exploration Technologies Corp.
    SpaceX,
    /// United Launch Alliance
    ULA,
    /// Maxar Technologies
    Maxar,
    /// Orbital ATK (now part of Northrop Grumman)
    OrbitalATK,
    /// Airbus Defence and Space
    Airbus,
    /// Thales Alenia Space
    Thales,
    
    /// Other specified operator
    Other(String),
}

impl fmt::Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Operator::NRO => write!(f, "National Reconnaissance Office"),
            Operator::NGA => write!(f, "National Geospatial-Intelligence Agency"),
            Operator::NSA => write!(f, "National Security Agency"),
            Operator::USSF => write!(f, "United States Space Force"),
            Operator::NOAA => write!(f, "National Oceanic and Atmospheric Administration"),
            Operator::NASA => write!(f, "National Aeronautics and Space Administration"),
            Operator::VKS => write!(f, "Russian Aerospace Forces"),
            Operator::Roscosmos => write!(f, "Roscosmos State Corporation"),
            Operator::VKO => write!(f, "Russian Space Forces"),
            Operator::PLASSF => write!(f, "People's Liberation Army Strategic Support Force"),
            Operator::CNSA => write!(f, "China National Space Administration"),
            Operator::DOD => write!(f, "United States Department of Defense"),
            Operator::MOD_UK => write!(f, "UK Ministry of Defence"),
            Operator::MOD_Russia => write!(f, "Russian Ministry of Defence"),
            Operator::MND_China => write!(f, "Chinese Ministry of National Defense"),
            Operator::MOD_Japan => write!(f, "Japanese Ministry of Defense"),
            Operator::MOD_India => write!(f, "Indian Ministry of Defence"),
            Operator::IDF => write!(f, "Israel Defense Forces"),
            Operator::ESA => write!(f, "European Space Agency"),
            Operator::NATO => write!(f, "North Atlantic Treaty Organization"),
            Operator::SpaceX => write!(f, "SpaceX"),
            Operator::ULA => write!(f, "United Launch Alliance"),
            Operator::Maxar => write!(f, "Maxar Technologies"),
            Operator::OrbitalATK => write!(f, "Orbital ATK"),
            Operator::Airbus => write!(f, "Airbus Defence and Space"),
            Operator::Thales => write!(f, "Thales Alenia Space"),
            Operator::Other(name) => write!(f, "{}", name),
        }
    }
}

impl Operator {
    /// Get the country typically associated with this operator
    pub fn primary_country(&self) -> Option<super::Country> {
        use super::Country;
        
        match self {
            Operator::NRO | Operator::NGA | Operator::NSA | Operator::USSF |
            Operator::NOAA | Operator::NASA | Operator::DOD | Operator::ULA => Some(Country::USA),
            
            Operator::VKS | Operator::Roscosmos | Operator::VKO | 
            Operator::MOD_Russia => Some(Country::Russia),
            
            Operator::PLASSF | Operator::CNSA | Operator::MND_China => Some(Country::China),
            
            Operator::MOD_UK => Some(Country::UK),
            Operator::MOD_Japan => Some(Country::Japan),
            Operator::MOD_India => Some(Country::India),
            Operator::IDF => Some(Country::Israel),
            
            Operator::ESA => Some(Country::ESA),
            Operator::NATO => Some(Country::NATO),
            
            Operator::SpaceX => Some(Country::USA),
            Operator::Maxar => Some(Country::USA),
            Operator::OrbitalATK => Some(Country::USA),
            Operator::Airbus => Some(Country::ESA),
            Operator::Thales => Some(Country::France),
            
            Operator::Other(_) => None,
        }
    }
    
    /// Check if the operator is military
    pub fn is_military(&self) -> bool {
        match self {
            Operator::NRO | Operator::NGA | Operator::NSA | Operator::USSF |
            Operator::DOD | Operator::MOD_UK | Operator::MOD_Russia |
            Operator::MND_China | Operator::MOD_Japan | Operator::MOD_India |
            Operator::IDF | Operator::VKS | Operator::VKO | Operator::PLASSF |
            Operator::NATO => true,
            
            _ => false,
        }
    }
    
    /// Check if the operator is civilian/commercial
    pub fn is_civilian(&self) -> bool {
        !self.is_military()
    }
} 