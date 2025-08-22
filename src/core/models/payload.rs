//! Payload definitions for satellite instruments and sensors

use std::fmt;
use serde::{Serialize, Deserialize};

/// Types of satellite sensors
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SensorType {
    /// Optical imaging sensors
    Optical,
    
    /// Infrared sensors
    Infrared,
    
    /// Radar imaging systems (e.g., SAR)
    Radar,
    
    /// Multispectral imaging
    Multispectral,
    
    /// Hyperspectral imaging
    Hyperspectral,
    
    /// SIGINT (Signal Intelligence) antennas/receivers
    Sigint,
    
    /// ELINT (Electronic Intelligence) equipment
    Elint,
    
    /// Communications relay and antennas
    Communications,
    
    /// Navigation signal transmitters
    Navigation,
    
    /// Early warning sensors (e.g., missile launch detection)
    EarlyWarning,
    
    /// Weather sensors
    Weather,
    
    /// Custom sensor type
    Custom(String),
}

/// Imaging modes for optical and radar payloads
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImagingMode {
    /// Panchromatic (black and white) imagery
    Panchromatic,
    
    /// RGB color imagery
    Color,
    
    /// Near-infrared imagery
    NearInfrared,
    
    /// Thermal infrared imagery
    ThermalInfrared,
    
    /// Synthetic Aperture Radar (SAR) imaging
    SAR,
    
    /// Multispectral imaging
    Multispectral,
    
    /// Hyperspectral imaging
    Hyperspectral,
    
    /// Custom imaging mode
    Custom(String),
}

/// Frequency bands for sensors and communication
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrequencyBand {
    /// Visible light spectrum
    Visible,
    
    /// Near-infrared spectrum
    NearInfrared,
    
    /// Mid-infrared spectrum
    MidInfrared,
    
    /// Thermal infrared spectrum
    ThermalInfrared,
    
    /// X-band radar (8-12 GHz)
    XBand,
    
    /// C-band radar (4-8 GHz)
    CBand,
    
    /// L-band radar (1-2 GHz)
    LBand,
    
    /// S-band radar (2-4 GHz)
    SBand,
    
    /// Ka-band (26.5-40 GHz)
    KaBand,
    
    /// Ku-band (12-18 GHz)
    KuBand,
    
    /// UHF band (300-1000 MHz)
    UHF,
    
    /// VHF band (30-300 MHz)
    VHF,
    
    /// HF band (3-30 MHz)
    HF,
    
    /// Optical communication (laser)
    Optical,
    
    /// Custom frequency band
    Custom(String),
}

/// Payload model representing satellite instruments
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payload {
    /// Name of the payload
    pub name: String,
    
    /// Type of sensor
    pub sensor_type: SensorType,
    
    /// Resolution in meters (if applicable)
    pub resolution_m: Option<f64>,
    
    /// Imaging modes (if applicable)
    pub imaging_modes: Vec<ImagingMode>,
    
    /// Frequency bands used
    pub frequency_bands: Vec<FrequencyBand>,
    
    /// Power consumption in watts
    pub power_consumption_w: Option<f64>,
    
    /// Mass in kilograms
    pub mass_kg: Option<f64>,
    
    /// Purpose description
    pub purpose: String,
    
    /// Manufacturer
    pub manufacturer: Option<String>,
}

impl Payload {
    /// Create a new optical sensor payload
    pub fn optical_sensor(resolution_m: f64) -> Self {
        Self {
            name: "Optical Imaging System".to_string(),
            sensor_type: SensorType::Optical,
            resolution_m: Some(resolution_m),
            imaging_modes: vec![ImagingMode::Panchromatic, ImagingMode::Color],
            frequency_bands: vec![FrequencyBand::Visible],
            power_consumption_w: None,
            mass_kg: None,
            purpose: "High-resolution optical imaging".to_string(),
            manufacturer: None,
        }
    }
    
    /// Create a new radar sensor payload
    pub fn radar_sensor(resolution_m: f64, band: FrequencyBand) -> Self {
        Self {
            name: "SAR Imaging System".to_string(),
            sensor_type: SensorType::Radar,
            resolution_m: Some(resolution_m),
            imaging_modes: vec![ImagingMode::SAR],
            frequency_bands: vec![band],
            power_consumption_w: None,
            mass_kg: None,
            purpose: "All-weather radar imaging".to_string(),
            manufacturer: None,
        }
    }
    
    /// Create a new multispectral sensor
    pub fn multispectral_sensor(resolution_m: f64) -> Self {
        Self {
            name: "Multispectral Imaging System".to_string(),
            sensor_type: SensorType::Multispectral,
            resolution_m: Some(resolution_m),
            imaging_modes: vec![ImagingMode::Multispectral],
            frequency_bands: vec![
                FrequencyBand::Visible, 
                FrequencyBand::NearInfrared
            ],
            power_consumption_w: None,
            mass_kg: None,
            purpose: "Multispectral remote sensing".to_string(),
            manufacturer: None,
        }
    }
    
    /// Create a new SIGINT payload
    pub fn sigint_payload() -> Self {
        Self {
            name: "Signal Intelligence System".to_string(),
            sensor_type: SensorType::Sigint,
            resolution_m: None,
            imaging_modes: vec![],
            frequency_bands: vec![
                FrequencyBand::UHF,
                FrequencyBand::VHF,
                FrequencyBand::HF
            ],
            power_consumption_w: None,
            mass_kg: None,
            purpose: "Communications intelligence".to_string(),
            manufacturer: None,
        }
    }
    
    /// Create a new communications payload
    pub fn communications_payload(band: FrequencyBand) -> Self {
        Self {
            name: "Communications Relay".to_string(),
            sensor_type: SensorType::Communications,
            resolution_m: None,
            imaging_modes: vec![],
            frequency_bands: vec![band],
            power_consumption_w: None,
            mass_kg: None,
            purpose: "Communications relay".to_string(),
            manufacturer: None,
        }
    }
    
    /// Set the name
    pub fn with_name<S: Into<String>>(mut self, name: S) -> Self {
        self.name = name.into();
        self
    }
    
    /// Set the manufacturer
    pub fn with_manufacturer<S: Into<String>>(mut self, manufacturer: S) -> Self {
        self.manufacturer = Some(manufacturer.into());
        self
    }
    
    /// Set the power consumption
    pub fn with_power(mut self, watts: f64) -> Self {
        self.power_consumption_w = Some(watts);
        self
    }
    
    /// Set the mass
    pub fn with_mass(mut self, kg: f64) -> Self {
        self.mass_kg = Some(kg);
        self
    }
    
    /// Add an imaging mode
    pub fn add_imaging_mode(mut self, mode: ImagingMode) -> Self {
        self.imaging_modes.push(mode);
        self
    }
    
    /// Add a frequency band
    pub fn add_frequency_band(mut self, band: FrequencyBand) -> Self {
        self.frequency_bands.push(band);
        self
    }
}

impl fmt::Display for SensorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SensorType::Optical => write!(f, "Optical"),
            SensorType::Infrared => write!(f, "Infrared"),
            SensorType::Radar => write!(f, "Radar"),
            SensorType::Multispectral => write!(f, "Multispectral"),
            SensorType::Hyperspectral => write!(f, "Hyperspectral"),
            SensorType::Sigint => write!(f, "SIGINT"),
            SensorType::Elint => write!(f, "ELINT"),
            SensorType::Communications => write!(f, "Communications"),
            SensorType::Navigation => write!(f, "Navigation"),
            SensorType::EarlyWarning => write!(f, "Early Warning"),
            SensorType::Weather => write!(f, "Weather"),
            SensorType::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl fmt::Display for Payload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.sensor_type)?;
        
        if let Some(resolution) = self.resolution_m {
            write!(f, ", Resolution: {}m", resolution)?;
        }
        
        Ok(())
    }
} 