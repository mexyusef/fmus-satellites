//! Mission definitions for satellites

use std::fmt;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

/// Mission status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionStatus {
    /// Mission is in the planning phase
    Planning,
    
    /// Mission is in development
    Development,
    
    /// Mission is preparing for launch
    PreLaunch,
    
    /// Mission has been launched and is active
    Active,
    
    /// Mission is complete
    Complete,
    
    /// Mission was canceled
    Canceled,
    
    /// Mission failed
    Failed,
    
    /// Mission status is extended beyond original timeline
    Extended,
    
    /// Custom mission status
    Custom(String),
}

/// Mission type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionType {
    /// Earth observation and remote sensing
    EarthObservation,
    
    /// Intelligence, surveillance, and reconnaissance
    ISR,
    
    /// Communications mission
    Communications,
    
    /// Navigation mission (GPS, GLONASS, etc.)
    Navigation,
    
    /// Scientific research mission
    Scientific,
    
    /// Technology demonstration mission
    TechnologyDemo,
    
    /// Space situational awareness
    SpaceSituationalAwareness,
    
    /// Weather monitoring
    Weather,
    
    /// Signals intelligence
    Sigint,
    
    /// Electronic intelligence
    Elint,
    
    /// Missile early warning
    MissileWarning,
    
    /// Nuclear detonation detection
    NuclearDetection,
    
    /// Custom mission type
    Custom(String),
}

/// Mission phase
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionPhase {
    /// Concept development
    Concept,
    
    /// Design phase
    Design,
    
    /// Development phase
    Development,
    
    /// Integration and testing
    IntegrationAndTest,
    
    /// Pre-launch activities
    PreLaunch,
    
    /// Launch and early orbit phase
    LaunchAndEarlyOrbit,
    
    /// Commissioning phase
    Commissioning,
    
    /// Primary operations
    Operations,
    
    /// Extended operations
    ExtendedOperations,
    
    /// Decommissioning phase
    Decommissioning,
    
    /// End of life activities
    EndOfLife,
    
    /// Custom mission phase
    Custom(String),
}

/// Mission milestone
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Milestone {
    /// Milestone name
    pub name: String,
    
    /// Milestone description
    pub description: Option<String>,
    
    /// Planned date for milestone
    pub planned_date: Option<DateTime<Utc>>,
    
    /// Actual date milestone was achieved (None if not yet reached)
    pub actual_date: Option<DateTime<Utc>>,
    
    /// Whether the milestone has been completed
    pub completed: bool,
}

/// Satellite mission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mission {
    /// Mission name
    pub name: String,
    
    /// Mission identifier/code
    pub mission_id: String,
    
    /// Mission description
    pub description: Option<String>,
    
    /// Mission type
    pub mission_type: MissionType,
    
    /// Mission status
    pub status: MissionStatus,
    
    /// Current mission phase
    pub phase: MissionPhase,
    
    /// Lead organization for the mission
    pub lead_organization: Option<String>,
    
    /// Partner organizations
    pub partners: Vec<String>,
    
    /// Mission start date (planned)
    pub start_date: Option<DateTime<Utc>>,
    
    /// Mission end date (planned)
    pub end_date: Option<DateTime<Utc>>,
    
    /// Mission duration in months
    pub duration_months: Option<f64>,
    
    /// Mission milestones
    pub milestones: Vec<Milestone>,
    
    /// Primary objectives
    pub objectives: Vec<String>,
    
    /// Mission budget (if available, in millions USD)
    pub budget_millions_usd: Option<f64>,
    
    /// Associated spacecraft identifiers
    pub spacecraft_ids: Vec<String>,
}

impl Mission {
    /// Create a new mission with the required fields
    pub fn new<S: Into<String>>(name: S, mission_id: S, mission_type: MissionType) -> Self {
        Self {
            name: name.into(),
            mission_id: mission_id.into(),
            description: None,
            mission_type,
            status: MissionStatus::Planning,
            phase: MissionPhase::Concept,
            lead_organization: None,
            partners: Vec::new(),
            start_date: None,
            end_date: None,
            duration_months: None,
            milestones: Vec::new(),
            objectives: Vec::new(),
            budget_millions_usd: None,
            spacecraft_ids: Vec::new(),
        }
    }
    
    /// Set the mission description
    pub fn with_description<S: Into<String>>(mut self, description: S) -> Self {
        self.description = Some(description.into());
        self
    }
    
    /// Set the mission status
    pub fn with_status(mut self, status: MissionStatus) -> Self {
        self.status = status;
        self
    }
    
    /// Set the mission phase
    pub fn with_phase(mut self, phase: MissionPhase) -> Self {
        self.phase = phase;
        self
    }
    
    /// Set the lead organization
    pub fn with_lead_organization<S: Into<String>>(mut self, org: S) -> Self {
        self.lead_organization = Some(org.into());
        self
    }
    
    /// Add a partner organization
    pub fn add_partner<S: Into<String>>(&mut self, partner: S) {
        self.partners.push(partner.into());
    }
    
    /// Set planned start and end dates
    pub fn with_dates(mut self, start_date: DateTime<Utc>, end_date: DateTime<Utc>) -> Self {
        self.start_date = Some(start_date);
        self.end_date = Some(end_date);
        
        // Calculate duration in months (approximate)
        let start = start_date.timestamp() as f64;
        let end = end_date.timestamp() as f64;
        let seconds_diff = end - start;
        let months = seconds_diff / (30.0 * 24.0 * 60.0 * 60.0); // Approx 30 days per month
        self.duration_months = Some(months);
        
        self
    }
    
    /// Add a milestone to the mission
    pub fn add_milestone<S: Into<String>>(&mut self, name: S, planned_date: Option<DateTime<Utc>>) {
        let milestone = Milestone {
            name: name.into(),
            description: None,
            planned_date,
            actual_date: None,
            completed: false,
        };
        self.milestones.push(milestone);
    }
    
    /// Add a mission objective
    pub fn add_objective<S: Into<String>>(&mut self, objective: S) {
        self.objectives.push(objective.into());
    }
    
    /// Set the mission budget in millions USD
    pub fn with_budget(mut self, budget_millions: f64) -> Self {
        self.budget_millions_usd = Some(budget_millions);
        self
    }
    
    /// Add a spacecraft to the mission
    pub fn add_spacecraft<S: Into<String>>(&mut self, spacecraft_id: S) {
        self.spacecraft_ids.push(spacecraft_id.into());
    }
    
    /// Mark a milestone as completed
    pub fn complete_milestone(&mut self, milestone_name: &str, actual_date: DateTime<Utc>) -> bool {
        if let Some(milestone) = self.milestones.iter_mut().find(|m| m.name == milestone_name) {
            milestone.completed = true;
            milestone.actual_date = Some(actual_date);
            true
        } else {
            false
        }
    }
    
    /// Calculate mission progress as percentage based on completed milestones
    pub fn progress_percentage(&self) -> f64 {
        if self.milestones.is_empty() {
            return 0.0;
        }
        
        let completed = self.milestones.iter().filter(|m| m.completed).count() as f64;
        let total = self.milestones.len() as f64;
        
        (completed / total) * 100.0
    }
    
    /// Check if mission is active
    pub fn is_active(&self) -> bool {
        matches!(self.status, MissionStatus::Active | MissionStatus::Extended)
    }
    
    /// Check if mission is completed or terminated
    pub fn is_terminated(&self) -> bool {
        matches!(
            self.status,
            MissionStatus::Complete | MissionStatus::Canceled | MissionStatus::Failed
        )
    }
}

impl fmt::Display for MissionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MissionStatus::Planning => write!(f, "Planning"),
            MissionStatus::Development => write!(f, "Development"),
            MissionStatus::PreLaunch => write!(f, "Pre-Launch"),
            MissionStatus::Active => write!(f, "Active"),
            MissionStatus::Complete => write!(f, "Complete"),
            MissionStatus::Canceled => write!(f, "Canceled"),
            MissionStatus::Failed => write!(f, "Failed"),
            MissionStatus::Extended => write!(f, "Extended"),
            MissionStatus::Custom(status) => write!(f, "{}", status),
        }
    }
}

impl fmt::Display for MissionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MissionType::EarthObservation => write!(f, "Earth Observation"),
            MissionType::ISR => write!(f, "ISR"),
            MissionType::Communications => write!(f, "Communications"),
            MissionType::Navigation => write!(f, "Navigation"),
            MissionType::Scientific => write!(f, "Scientific"),
            MissionType::TechnologyDemo => write!(f, "Technology Demo"),
            MissionType::SpaceSituationalAwareness => write!(f, "Space Situational Awareness"),
            MissionType::Weather => write!(f, "Weather"),
            MissionType::Sigint => write!(f, "SIGINT"),
            MissionType::Elint => write!(f, "ELINT"),
            MissionType::MissileWarning => write!(f, "Missile Warning"),
            MissionType::NuclearDetection => write!(f, "Nuclear Detection"),
            MissionType::Custom(type_name) => write!(f, "{}", type_name),
        }
    }
}

impl fmt::Display for MissionPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MissionPhase::Concept => write!(f, "Concept"),
            MissionPhase::Design => write!(f, "Design"),
            MissionPhase::Development => write!(f, "Development"),
            MissionPhase::IntegrationAndTest => write!(f, "Integration & Test"),
            MissionPhase::PreLaunch => write!(f, "Pre-Launch"),
            MissionPhase::LaunchAndEarlyOrbit => write!(f, "LEOP"),
            MissionPhase::Commissioning => write!(f, "Commissioning"),
            MissionPhase::Operations => write!(f, "Operations"),
            MissionPhase::ExtendedOperations => write!(f, "Extended Ops"),
            MissionPhase::Decommissioning => write!(f, "Decommissioning"),
            MissionPhase::EndOfLife => write!(f, "End of Life"),
            MissionPhase::Custom(phase) => write!(f, "{}", phase),
        }
    }
}

impl fmt::Display for Milestone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)?;
        
        if let Some(date) = self.actual_date {
            write!(f, " (Completed: {})", date.format("%Y-%m-%d"))?;
        } else if let Some(date) = self.planned_date {
            write!(f, " (Planned: {})", date.format("%Y-%m-%d"))?;
        }
        
        Ok(())
    }
}

impl fmt::Display for Mission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}): {} - {}", self.name, self.mission_id, self.mission_type, self.status)?;
        
        if let Some(org) = &self.lead_organization {
            write!(f, ", Lead: {}", org)?;
        }
        
        if let (Some(start), Some(end)) = (self.start_date, self.end_date) {
            write!(
                f,
                ", {} to {}",
                start.format("%Y-%m-%d"),
                end.format("%Y-%m-%d")
            )?;
        }
        
        Ok(())
    }
} 