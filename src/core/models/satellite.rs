//! Satellite model definition

use std::fmt;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

use crate::core::error::{Error, Result};
use super::{
    Orbit, Payload, Country, Operator, Role, Status, Position,
    LaunchHistory, PhysicalProperties, Communications, Source,
};
// Import Mission but don't make it ambiguous with unused imports
use super::Mission;

/// Satellite model representing a single satellite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Satellite {
    /// Unique identifier
    pub id: String,
    
    /// Display name
    pub name: String,
    
    /// Code name (e.g., KH-11)
    pub code: Option<String>,
    
    /// Country of origin
    pub country: Country,
    
    /// Operating entity
    pub operator: Operator,
    
    /// Satellite roles
    pub roles: Vec<Role>,
    
    /// Orbit parameters
    pub orbit: Orbit,
    
    /// Satellite payloads
    pub payloads: Vec<Payload>,
    
    /// Launch history
    pub launch_history: LaunchHistory,
    
    /// Current status
    pub status: Status,
    
    /// Manufacturer
    pub manufacturer: Option<String>,
    
    /// Program name
    pub program: Option<String>,
    
    /// Physical properties
    pub physical: Option<PhysicalProperties>,
    
    /// Communications capabilities
    pub communications: Option<Communications>,
    
    /// Associated missions
    pub missions: Vec<String>,
    
    /// Data sources
    pub sources: Vec<Source>,
    
    /// Last updated timestamp
    pub last_updated: DateTime<Utc>,
}

/// Builder for creating Satellite instances
pub struct SatelliteBuilder {
    id: String,
    name: Option<String>,
    code: Option<String>,
    country: Option<Country>,
    operator: Option<Operator>,
    roles: Vec<Role>,
    orbit: Option<Orbit>,
    payloads: Vec<Payload>,
    launch_history: LaunchHistory,
    status: Status,
    manufacturer: Option<String>,
    program: Option<String>,
    physical: Option<PhysicalProperties>,
    communications: Option<Communications>,
    missions: Vec<String>,
    sources: Vec<Source>,
}

impl Satellite {
    /// Create a new satellite builder with the given ID
    pub fn new<S: Into<String>>(id: S) -> SatelliteBuilder {
        SatelliteBuilder {
            id: id.into(),
            name: None,
            code: None,
            country: None,
            operator: None,
            roles: Vec::new(),
            orbit: None,
            payloads: Vec::new(),
            launch_history: LaunchHistory::default(),
            status: Status::Unknown,
            manufacturer: None,
            program: None,
            physical: None,
            communications: None,
            missions: Vec::new(),
            sources: Vec::new(),
        }
    }
    
    /// Calculate the satellite position at a specific time
    pub fn position_at(&self, _time: DateTime<Utc>) -> Result<Position> {
        // Basic placeholder implementation
        // In a real implementation, this would use orbital mechanics to calculate position
        Err(Error::Other("Not implemented".into()))
    }
    
    /// Calculate the ground track for a time range
    pub fn ground_track(
        &self, 
        start_time: DateTime<Utc>, 
        end_time: DateTime<Utc>,
        _step_min: f64
    ) -> Result<Vec<Position>> {
        if start_time >= end_time {
            return Err(Error::InvalidTimeRange("Start time must be before end time".into()));
        }
        
        // Basic placeholder implementation
        // In a real implementation, this would calculate positions at each step
        Err(Error::Other("Not implemented".into()))
    }
    
    /// Get coverage analysis for the satellite
    pub fn coverage(&self) -> CoverageBuilder {
        CoverageBuilder::new(self)
    }
    
    /// Check if the satellite is active
    pub fn is_active(&self) -> bool {
        self.status == Status::Active
    }
    
    /// Get the primary role of the satellite
    pub fn primary_role(&self) -> Option<&Role> {
        self.roles.first()
    }
    
    /// Add a data source to the satellite
    pub fn add_source(&mut self, source: Source) {
        self.sources.push(source);
    }
    
    /// Add a mission reference to the satellite
    pub fn add_mission<S: Into<String>>(&mut self, mission_id: S) {
        self.missions.push(mission_id.into());
    }
    
    /// Get reliable sources only
    pub fn reliable_sources(&self) -> Vec<&Source> {
        self.sources.iter().filter(|s| s.is_reliable()).collect()
    }
    
    /// Check if the satellite data is backed by reliable sources
    pub fn has_reliable_sources(&self) -> bool {
        self.sources.iter().any(|s| s.is_reliable())
    }
}

impl fmt::Display for Satellite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.id)
    }
}

/// Builder for coverage analysis
pub struct CoverageBuilder<'a> {
    satellite: &'a Satellite,
    start_time: Option<DateTime<Utc>>,
    end_time: Option<DateTime<Utc>>,
    resolution: f64,
}

impl<'a> CoverageBuilder<'a> {
    /// Create a new coverage builder for a satellite
    fn new(satellite: &'a Satellite) -> Self {
        Self {
            satellite,
            start_time: None,
            end_time: None,
            resolution: 1.0,
        }
    }
    
    /// Set the time range for coverage analysis
    pub fn time_range(mut self, start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        self.start_time = Some(start);
        self.end_time = Some(end);
        self
    }
    
    /// Set the resolution for coverage analysis
    pub fn resolution(mut self, resolution: f64) -> Self {
        self.resolution = resolution;
        self
    }
    
    /// Run the coverage analysis
    pub fn analyze(self) -> Result<super::coverage::Coverage> {
        // Basic placeholder implementation
        // In a real implementation, this would calculate coverage based on orbit and payload
        Err(Error::Other("Not implemented".into()))
    }
}

impl SatelliteBuilder {
    /// Set the satellite name
    pub fn with_name<S: Into<String>>(mut self, name: S) -> Self {
        self.name = Some(name.into());
        self
    }
    
    /// Set the satellite code
    pub fn with_code<S: Into<String>>(mut self, code: S) -> Self {
        self.code = Some(code.into());
        self
    }
    
    /// Set the country of origin
    pub fn with_country(mut self, country: Country) -> Self {
        self.country = Some(country);
        self
    }
    
    /// Set the operator
    pub fn with_operator(mut self, operator: Operator) -> Self {
        self.operator = Some(operator);
        self
    }
    
    /// Add a role to the satellite
    pub fn with_role(mut self, role: Role) -> Self {
        self.roles.push(role);
        self
    }
    
    /// Set multiple roles at once
    pub fn with_roles(mut self, roles: Vec<Role>) -> Self {
        self.roles = roles;
        self
    }
    
    /// Set the orbit
    pub fn with_orbit(mut self, orbit: Orbit) -> Self {
        self.orbit = Some(orbit);
        self
    }
    
    /// Add a payload to the satellite
    pub fn with_payload(mut self, payload: Payload) -> Self {
        self.payloads.push(payload);
        self
    }
    
    /// Set the launch history
    pub fn with_launch_history(mut self, launch_history: LaunchHistory) -> Self {
        self.launch_history = launch_history;
        self
    }
    
    /// Set the satellite status
    pub fn with_status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
    
    /// Set the manufacturer
    pub fn with_manufacturer<S: Into<String>>(mut self, manufacturer: S) -> Self {
        self.manufacturer = Some(manufacturer.into());
        self
    }
    
    /// Set the program
    pub fn with_program<S: Into<String>>(mut self, program: S) -> Self {
        self.program = Some(program.into());
        self
    }
    
    /// Set the physical properties
    pub fn with_physical(mut self, physical: PhysicalProperties) -> Self {
        self.physical = Some(physical);
        self
    }
    
    /// Set the communications capabilities
    pub fn with_communications(mut self, communications: Communications) -> Self {
        self.communications = Some(communications);
        self
    }
    
    /// Add a mission to the satellite
    pub fn with_mission<S: Into<String>>(mut self, mission_id: S) -> Self {
        self.missions.push(mission_id.into());
        self
    }
    
    /// Add a data source to the satellite
    pub fn with_source(mut self, source: Source) -> Self {
        self.sources.push(source);
        self
    }
    
    /// Build the satellite
    pub fn build(self) -> Result<Satellite> {
        // Validate required fields
        let country = self.country.ok_or_else(|| 
            Error::InvalidSatellite("Country is required".into()))?;
            
        let operator = self.operator.ok_or_else(|| 
            Error::InvalidSatellite("Operator is required".into()))?;
            
        let orbit = self.orbit.ok_or_else(|| 
            Error::InvalidSatellite("Orbit is required".into()))?;
            
        // Use the ID as the name if none is provided
        let name = self.name.unwrap_or_else(|| self.id.clone());
        
        Ok(Satellite {
            id: self.id,
            name,
            code: self.code,
            country,
            operator,
            roles: self.roles,
            orbit,
            payloads: self.payloads,
            launch_history: self.launch_history,
            status: self.status,
            manufacturer: self.manufacturer,
            program: self.program,
            physical: self.physical,
            communications: self.communications,
            missions: self.missions,
            sources: self.sources,
            last_updated: Utc::now(),
        })
    }
} 