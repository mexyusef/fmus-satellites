//! Launch history definitions for satellite deployments

use std::fmt;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

/// Launch vehicle for satellite deployment
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaunchVehicle {
    /// Delta IV Heavy (ULA)
    DeltaIVHeavy,
    
    /// Delta IV (ULA)
    DeltaIV,
    
    /// Atlas V (ULA)
    AtlasV,
    
    /// Falcon 9 (SpaceX)
    Falcon9,
    
    /// Falcon Heavy (SpaceX)
    FalconHeavy,
    
    /// Soyuz (Russia)
    Soyuz,
    
    /// Proton (Russia)
    Proton,
    
    /// Angara (Russia)
    Angara,
    
    /// Long March (China)
    LongMarch,
    
    /// PSLV (India)
    PSLV,
    
    /// GSLV (India)
    GSLV,
    
    /// Ariane 5 (ESA)
    Ariane5,
    
    /// Ariane 6 (ESA)
    Ariane6,
    
    /// Vega (ESA)
    Vega,
    
    /// H-2A (Japan)
    H2A,
    
    /// H-3 (Japan)
    H3,
    
    /// Electron (Rocket Lab)
    Electron,
    
    /// Shavit (Israel)
    Shavit,
    
    /// Antares (Northrop Grumman)
    Antares,
    
    /// Custom launch vehicle
    Custom(String),
}

/// Launch site for satellite deployment
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaunchSite {
    /// Vandenberg Space Force Base, California, USA
    Vandenberg,
    
    /// Cape Canaveral Space Force Station, Florida, USA
    CapeCanaveral,
    
    /// Kennedy Space Center, Florida, USA
    KennedySpaceCenter,
    
    /// Baikonur Cosmodrome, Kazakhstan (Russia)
    Baikonur,
    
    /// Plesetsk Cosmodrome, Russia
    Plesetsk,
    
    /// Vostochny Cosmodrome, Russia
    Vostochny,
    
    /// Jiuquan Satellite Launch Center, China
    Jiuquan,
    
    /// Taiyuan Satellite Launch Center, China
    Taiyuan,
    
    /// Xichang Satellite Launch Center, China
    Xichang,
    
    /// Wenchang Spacecraft Launch Site, China
    Wenchang,
    
    /// Satish Dhawan Space Centre, India
    SatishDhawan,
    
    /// Guiana Space Centre, French Guiana (ESA)
    Kourou,
    
    /// Tanegashima Space Center, Japan
    Tanegashima,
    
    /// Uchinoura Space Center, Japan
    Uchinoura,
    
    /// Palmachim Airbase, Israel
    Palmachim,
    
    /// Mahia Peninsula, New Zealand (Rocket Lab)
    Mahia,
    
    /// Custom launch site
    Custom(String),
}

/// Launch history for a satellite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchHistory {
    /// Date of first launch
    pub first_launch: Option<DateTime<Utc>>,
    
    /// Date of most recent launch
    pub latest_launch: Option<DateTime<Utc>>,
    
    /// All launch dates
    pub launch_dates: Vec<DateTime<Utc>>,
    
    /// Launch vehicle used
    pub launch_vehicle: Option<LaunchVehicle>,
    
    /// Launch site
    pub launch_site: Option<LaunchSite>,
    
    /// Any launch failures
    pub failures: Vec<LaunchFailure>,
}

/// Launch failure information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchFailure {
    /// Date of the failure
    pub date: DateTime<Utc>,
    
    /// Description of the failure
    pub description: String,
    
    /// Launch vehicle used
    pub launch_vehicle: Option<LaunchVehicle>,
    
    /// Launch site
    pub launch_site: Option<LaunchSite>,
}

impl Default for LaunchHistory {
    fn default() -> Self {
        Self {
            first_launch: None,
            latest_launch: None,
            launch_dates: Vec::new(),
            launch_vehicle: None,
            launch_site: None,
            failures: Vec::new(),
        }
    }
}

impl LaunchHistory {
    /// Create a new launch history
    pub fn new() -> Self {
        Default::default()
    }
    
    /// Add a launch date
    pub fn add_launch(&mut self, date: DateTime<Utc>) {
        self.launch_dates.push(date);
        
        // Update first launch if not set or if this is earlier
        if self.first_launch.is_none() || self.first_launch.unwrap() > date {
            self.first_launch = Some(date);
        }
        
        // Update latest launch if not set or if this is later
        if self.latest_launch.is_none() || self.latest_launch.unwrap() < date {
            self.latest_launch = Some(date);
        }
        
        // Sort launch dates chronologically
        self.launch_dates.sort();
    }
    
    /// Set the launch vehicle
    pub fn with_vehicle(mut self, vehicle: LaunchVehicle) -> Self {
        self.launch_vehicle = Some(vehicle);
        self
    }
    
    /// Set the launch site
    pub fn with_site(mut self, site: LaunchSite) -> Self {
        self.launch_site = Some(site);
        self
    }
    
    /// Add a launch failure
    pub fn add_failure(&mut self, failure: LaunchFailure) {
        self.failures.push(failure);
    }
    
    /// Get the total number of launches
    pub fn launch_count(&self) -> usize {
        self.launch_dates.len()
    }
    
    /// Get the number of failures
    pub fn failure_count(&self) -> usize {
        self.failures.len()
    }
    
    /// Check if there have been any launches
    pub fn has_launched(&self) -> bool {
        !self.launch_dates.is_empty()
    }
    
    /// Check if there have been any failures
    pub fn has_failures(&self) -> bool {
        !self.failures.is_empty()
    }
}

impl fmt::Display for LaunchVehicle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LaunchVehicle::DeltaIVHeavy => write!(f, "Delta IV Heavy"),
            LaunchVehicle::DeltaIV => write!(f, "Delta IV"),
            LaunchVehicle::AtlasV => write!(f, "Atlas V"),
            LaunchVehicle::Falcon9 => write!(f, "Falcon 9"),
            LaunchVehicle::FalconHeavy => write!(f, "Falcon Heavy"),
            LaunchVehicle::Soyuz => write!(f, "Soyuz"),
            LaunchVehicle::Proton => write!(f, "Proton"),
            LaunchVehicle::Angara => write!(f, "Angara"),
            LaunchVehicle::LongMarch => write!(f, "Long March"),
            LaunchVehicle::PSLV => write!(f, "PSLV"),
            LaunchVehicle::GSLV => write!(f, "GSLV"),
            LaunchVehicle::Ariane5 => write!(f, "Ariane 5"),
            LaunchVehicle::Ariane6 => write!(f, "Ariane 6"),
            LaunchVehicle::Vega => write!(f, "Vega"),
            LaunchVehicle::H2A => write!(f, "H-2A"),
            LaunchVehicle::H3 => write!(f, "H-3"),
            LaunchVehicle::Electron => write!(f, "Electron"),
            LaunchVehicle::Shavit => write!(f, "Shavit"),
            LaunchVehicle::Antares => write!(f, "Antares"),
            LaunchVehicle::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl fmt::Display for LaunchSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LaunchSite::Vandenberg => write!(f, "Vandenberg SFB"),
            LaunchSite::CapeCanaveral => write!(f, "Cape Canaveral SFS"),
            LaunchSite::KennedySpaceCenter => write!(f, "Kennedy Space Center"),
            LaunchSite::Baikonur => write!(f, "Baikonur Cosmodrome"),
            LaunchSite::Plesetsk => write!(f, "Plesetsk Cosmodrome"),
            LaunchSite::Vostochny => write!(f, "Vostochny Cosmodrome"),
            LaunchSite::Jiuquan => write!(f, "Jiuquan Satellite Launch Center"),
            LaunchSite::Taiyuan => write!(f, "Taiyuan Satellite Launch Center"),
            LaunchSite::Xichang => write!(f, "Xichang Satellite Launch Center"),
            LaunchSite::Wenchang => write!(f, "Wenchang Spacecraft Launch Site"),
            LaunchSite::SatishDhawan => write!(f, "Satish Dhawan Space Centre"),
            LaunchSite::Kourou => write!(f, "Guiana Space Centre"),
            LaunchSite::Tanegashima => write!(f, "Tanegashima Space Center"),
            LaunchSite::Uchinoura => write!(f, "Uchinoura Space Center"),
            LaunchSite::Palmachim => write!(f, "Palmachim Airbase"),
            LaunchSite::Mahia => write!(f, "Mahia Peninsula"),
            LaunchSite::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl fmt::Display for LaunchHistory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(first) = self.first_launch {
            write!(f, "First launch: {}", first.format("%Y-%m-%d"))?;
            
            if let Some(latest) = self.latest_launch {
                if latest != first {
                    write!(f, ", Latest: {}", latest.format("%Y-%m-%d"))?;
                }
            }
            
            if let Some(vehicle) = &self.launch_vehicle {
                write!(f, " on {}", vehicle)?;
            }
            
            if let Some(site) = &self.launch_site {
                write!(f, " from {}", site)?;
            }
            
            if !self.failures.is_empty() {
                write!(f, " ({} failures)", self.failures.len())?;
            }
        } else {
            write!(f, "No launch data available")?;
        }
        
        Ok(())
    }
} 