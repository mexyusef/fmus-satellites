//! Country definitions for satellite origins and operations

use std::fmt;
use serde::{Serialize, Deserialize};

/// Countries operating military satellites
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Country {
    /// United States of America
    USA,
    
    /// Russia
    Russia,
    
    /// China
    China,
    
    /// United Kingdom
    UK,
    
    /// France
    France,
    
    /// Israel
    Israel,
    
    /// India
    India,
    
    /// Japan
    Japan,
    
    /// Germany
    Germany,
    
    /// Italy
    Italy,
    
    /// Canada
    Canada,
    
    /// Australia
    Australia,
    
    /// Brazil
    Brazil,
    
    /// South Korea
    SouthKorea,
    
    /// North Korea
    NorthKorea,
    
    /// Pakistan
    Pakistan,
    
    /// Iran
    Iran,
    
    /// European Space Agency (multinational)
    ESA,
    
    /// NATO (multinational)
    NATO,
    
    /// Other specified country
    Other(String),
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Country::USA => write!(f, "United States"),
            Country::Russia => write!(f, "Russia"),
            Country::China => write!(f, "China"),
            Country::UK => write!(f, "United Kingdom"),
            Country::France => write!(f, "France"),
            Country::Israel => write!(f, "Israel"),
            Country::India => write!(f, "India"),
            Country::Japan => write!(f, "Japan"),
            Country::Germany => write!(f, "Germany"),
            Country::Italy => write!(f, "Italy"),
            Country::Canada => write!(f, "Canada"),
            Country::Australia => write!(f, "Australia"),
            Country::Brazil => write!(f, "Brazil"),
            Country::SouthKorea => write!(f, "South Korea"),
            Country::NorthKorea => write!(f, "North Korea"),
            Country::Pakistan => write!(f, "Pakistan"),
            Country::Iran => write!(f, "Iran"),
            Country::ESA => write!(f, "European Space Agency"),
            Country::NATO => write!(f, "NATO"),
            Country::Other(name) => write!(f, "{}", name),
        }
    }
}

impl Country {
    /// Get country code (ISO 3166-1 alpha-2 when applicable)
    pub fn code(&self) -> String {
        match self {
            Country::USA => "US".to_string(),
            Country::Russia => "RU".to_string(),
            Country::China => "CN".to_string(),
            Country::UK => "GB".to_string(),
            Country::France => "FR".to_string(),
            Country::Israel => "IL".to_string(),
            Country::India => "IN".to_string(),
            Country::Japan => "JP".to_string(),
            Country::Germany => "DE".to_string(),
            Country::Italy => "IT".to_string(),
            Country::Canada => "CA".to_string(),
            Country::Australia => "AU".to_string(),
            Country::Brazil => "BR".to_string(),
            Country::SouthKorea => "KR".to_string(),
            Country::NorthKorea => "KP".to_string(),
            Country::Pakistan => "PK".to_string(),
            Country::Iran => "IR".to_string(),
            Country::ESA => "ESA".to_string(),
            Country::NATO => "NATO".to_string(),
            Country::Other(name) => name.clone(),
        }
    }
    
    /// Find country by code
    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_uppercase().as_str() {
            "US" => Some(Country::USA),
            "RU" => Some(Country::Russia),
            "CN" => Some(Country::China),
            "GB" => Some(Country::UK),
            "FR" => Some(Country::France),
            "IL" => Some(Country::Israel),
            "IN" => Some(Country::India),
            "JP" => Some(Country::Japan),
            "DE" => Some(Country::Germany),
            "IT" => Some(Country::Italy),
            "CA" => Some(Country::Canada),
            "AU" => Some(Country::Australia),
            "BR" => Some(Country::Brazil),
            "KR" => Some(Country::SouthKorea),
            "KP" => Some(Country::NorthKorea),
            "PK" => Some(Country::Pakistan),
            "IR" => Some(Country::Iran),
            "ESA" => Some(Country::ESA),
            "NATO" => Some(Country::NATO),
            _ => Some(Country::Other(code.to_string())),
        }
    }
} 