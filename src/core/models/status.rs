//! Status definitions for satellite operations

use std::fmt;
use serde::{Serialize, Deserialize};

/// Satellite operational status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    /// Active and operational
    Active,
    
    /// Decommissioned or retired
    Decommissioned,
    
    /// In standby mode (inactive but can be reactivated)
    Standby,
    
    /// Failed or non-operational
    Failed,
    
    /// Experimental phase
    Experimental,
    
    /// In deployment phase
    Deploying,
    
    /// In testing phase
    Testing,
    
    /// Unknown status
    Unknown,
    
    /// Custom status
    Custom(String),
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::Active => write!(f, "Active"),
            Status::Decommissioned => write!(f, "Decommissioned"),
            Status::Standby => write!(f, "Standby"),
            Status::Failed => write!(f, "Failed"),
            Status::Experimental => write!(f, "Experimental"),
            Status::Deploying => write!(f, "Deploying"),
            Status::Testing => write!(f, "Testing"),
            Status::Unknown => write!(f, "Unknown"),
            Status::Custom(status) => write!(f, "{}", status),
        }
    }
} 