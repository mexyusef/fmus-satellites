//! Physical properties definitions for satellites

use std::fmt;
use serde::{Serialize, Deserialize};

/// Satellite dimensions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dimensions {
    /// Length in meters
    pub length: f64,
    
    /// Width in meters (or diameter for cylindrical satellites)
    pub width: Option<f64>,
    
    /// Height in meters (if applicable)
    pub height: Option<f64>,
    
    /// Diameter in meters (for cylindrical satellites)
    pub diameter: Option<f64>,
}

/// Satellite power system
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerSystem {
    /// Solar panels
    SolarPanels,
    
    /// Radioisotope thermoelectric generator (RTG)
    RTG,
    
    /// Fuel cells
    FuelCells,
    
    /// Nuclear reactor
    NuclearReactor,
    
    /// Battery only
    Battery,
    
    /// Custom power system
    Custom(String),
}

/// Attitude control system
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttitudeControl {
    /// Reaction wheels
    ReactionWheels,
    
    /// Control moment gyroscopes
    CMG,
    
    /// Magnetorquers
    Magnetorquers,
    
    /// Thrusters
    Thrusters,
    
    /// Gravity gradient stabilization
    GravityGradient,
    
    /// Three-axis stabilized
    ThreeAxis,
    
    /// Spin stabilized
    SpinStabilized,
    
    /// Dual-spin stabilized
    DualSpin,
    
    /// Custom attitude control system
    Custom(String),
}

/// Thermal control system
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThermalControl {
    /// Passive thermal control (insulation, surface coatings)
    Passive,
    
    /// Heat pipes
    HeatPipes,
    
    /// Radiators
    Radiators,
    
    /// Heaters
    Heaters,
    
    /// Louvers
    Louvers,
    
    /// Cryogenic cooling
    Cryogenic,
    
    /// Custom thermal control system
    Custom(String),
}

/// Standard satellite bus platforms
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BusType {
    /// Lockheed Martin A2100
    A2100,
    
    /// Lockheed Martin LM-900
    LM900,
    
    /// Northrop Grumman GEOStar
    GEOStar,
    
    /// Boeing 702
    Boeing702,
    
    /// CAST DFH-4
    DFH4,
    
    /// CAST DFH-5
    DFH5,
    
    /// Airbus Eurostar E3000
    EurostarE3000,
    
    /// Orbital ATK GEOStar
    GeoBus,
    
    /// SSL 1300
    SSL1300,
    
    /// Custom bus type
    Custom(String),
}

/// Physical properties of a satellite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhysicalProperties {
    /// Mass in kilograms
    pub mass_kg: f64,
    
    /// Satellite dimensions
    pub dimensions_m: Dimensions,
    
    /// Power system
    pub power_system: PowerSystem,
    
    /// Power generation capacity in watts
    pub power_generation_w: Option<f64>,
    
    /// Thermal control system
    pub thermal_control: Option<ThermalControl>,
    
    /// Attitude control system
    pub attitude_control: Option<AttitudeControl>,
    
    /// Design lifetime in years
    pub design_life_years: Option<f64>,
    
    /// Satellite bus platform
    pub bus_type: Option<BusType>,
    
    /// Propulsion system description
    pub propulsion: Option<String>,
    
    /// Fuel mass in kilograms
    pub fuel_mass_kg: Option<f64>,
    
    /// Solar array area in square meters
    pub solar_array_area_m2: Option<f64>,
}

impl PhysicalProperties {
    /// Create a new physical properties instance
    pub fn new(mass_kg: f64, power_system: PowerSystem) -> Self {
        Self {
            mass_kg,
            dimensions_m: Dimensions {
                length: 0.0,
                width: None,
                height: None,
                diameter: None,
            },
            power_system,
            power_generation_w: None,
            thermal_control: None,
            attitude_control: None,
            design_life_years: None,
            bus_type: None,
            propulsion: None,
            fuel_mass_kg: None,
            solar_array_area_m2: None,
        }
    }
    
    /// Set dimensions by length, width, and height
    pub fn with_dimensions(mut self, length: f64, width: f64, height: f64) -> Self {
        self.dimensions_m = Dimensions {
            length,
            width: Some(width),
            height: Some(height),
            diameter: None,
        };
        self
    }
    
    /// Set dimensions for a cylindrical satellite
    pub fn with_cylindrical_dimensions(mut self, length: f64, diameter: f64) -> Self {
        self.dimensions_m = Dimensions {
            length,
            width: None,
            height: None,
            diameter: Some(diameter),
        };
        self
    }
    
    /// Set power generation capacity
    pub fn with_power_generation(mut self, watts: f64) -> Self {
        self.power_generation_w = Some(watts);
        self
    }
    
    /// Set thermal control system
    pub fn with_thermal_control(mut self, thermal: ThermalControl) -> Self {
        self.thermal_control = Some(thermal);
        self
    }
    
    /// Set attitude control system
    pub fn with_attitude_control(mut self, attitude: AttitudeControl) -> Self {
        self.attitude_control = Some(attitude);
        self
    }
    
    /// Set design lifetime
    pub fn with_design_life(mut self, years: f64) -> Self {
        self.design_life_years = Some(years);
        self
    }
    
    /// Set bus type
    pub fn with_bus(mut self, bus: BusType) -> Self {
        self.bus_type = Some(bus);
        self
    }
    
    /// Set propulsion system
    pub fn with_propulsion<S: Into<String>>(mut self, propulsion: S) -> Self {
        self.propulsion = Some(propulsion.into());
        self
    }
    
    /// Set fuel mass
    pub fn with_fuel_mass(mut self, kg: f64) -> Self {
        self.fuel_mass_kg = Some(kg);
        self
    }
    
    /// Set solar array area
    pub fn with_solar_array_area(mut self, m2: f64) -> Self {
        self.solar_array_area_m2 = Some(m2);
        self
    }
    
    /// Calculate power-to-mass ratio (W/kg)
    pub fn power_to_mass_ratio(&self) -> Option<f64> {
        self.power_generation_w.map(|power| power / self.mass_kg)
    }
    
    /// Calculate dry mass (without fuel)
    pub fn dry_mass_kg(&self) -> f64 {
        self.mass_kg - self.fuel_mass_kg.unwrap_or(0.0)
    }
}

impl fmt::Display for Dimensions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(diameter) = self.diameter {
            write!(f, "{}m × Ø{}m", self.length, diameter)
        } else if let (Some(width), Some(height)) = (self.width, self.height) {
            write!(f, "{}m × {}m × {}m", self.length, width, height)
        } else if let Some(width) = self.width {
            write!(f, "{}m × {}m", self.length, width)
        } else {
            write!(f, "{}m", self.length)
        }
    }
}

impl fmt::Display for PowerSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PowerSystem::SolarPanels => write!(f, "Solar Panels"),
            PowerSystem::RTG => write!(f, "RTG"),
            PowerSystem::FuelCells => write!(f, "Fuel Cells"),
            PowerSystem::NuclearReactor => write!(f, "Nuclear Reactor"),
            PowerSystem::Battery => write!(f, "Battery"),
            PowerSystem::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl fmt::Display for PhysicalProperties {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}kg, {}", self.mass_kg, self.dimensions_m)?;
        
        if let Some(power) = self.power_generation_w {
            write!(f, ", {}W {}", power, self.power_system)?;
        } else {
            write!(f, ", {}", self.power_system)?;
        }
        
        if let Some(life) = self.design_life_years {
            write!(f, ", {}yr design life", life)?;
        }
        
        Ok(())
    }
} 