//! Communications capabilities for satellites

use std::fmt;
use serde::{Serialize, Deserialize};

/// Communication frequency band
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrequencyBand {
    /// Ultra High Frequency (300 MHz - 3 GHz)
    UHF,
    
    /// L-band (1-2 GHz)
    LBand,
    
    /// S-band (2-4 GHz)
    SBand,
    
    /// C-band (4-8 GHz)
    CBand,
    
    /// X-band (8-12 GHz)
    XBand,
    
    /// Ku-band (12-18 GHz)
    KuBand,
    
    /// K-band (18-27 GHz)
    KBand,
    
    /// Ka-band (27-40 GHz)
    KaBand,
    
    /// V-band (40-75 GHz)
    VBand,
    
    /// Optical/Laser
    Optical,
    
    /// EHF (Extremely High Frequency, 30-300 GHz)
    EHF,
    
    /// Custom frequency band
    Custom(String),
}

/// Encryption type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EncryptionType {
    /// Advanced Encryption Standard
    AES,
    
    /// Military-grade encryption
    Military,
    
    /// National Security Agency Type 1 encryption
    NSAType1,
    
    /// Commercial encryption
    Commercial,
    
    /// Triple Data Encryption Standard
    TripleDES,
    
    /// RSA encryption
    RSA,
    
    /// None/Unencrypted
    None,
    
    /// Custom encryption type
    Custom(String),
}

/// Antenna type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AntennaType {
    /// Parabolic dish antenna
    Dish,
    
    /// Phased array antenna
    PhasedArray,
    
    /// Helical antenna
    Helical,
    
    /// Dipole antenna
    Dipole,
    
    /// Horn antenna
    Horn,
    
    /// Yagi antenna
    Yagi,
    
    /// Whip/Monopole antenna
    Whip,
    
    /// Patch antenna
    Patch,
    
    /// Optical/Laser communications
    Optical,
    
    /// Custom antenna type
    Custom(String),
}

/// Data rates for uplink/downlink
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataRate {
    /// Downlink data rate in bits per second
    pub downlink_bps: f64,
    
    /// Uplink data rate in bits per second
    pub uplink_bps: f64,
}

/// Communication antenna
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Antenna {
    /// Antenna name/designation
    pub name: String,
    
    /// Antenna type
    pub antenna_type: AntennaType,
    
    /// Frequency band
    pub frequency_band: FrequencyBand,
    
    /// Gain in dBi
    pub gain_dbi: Option<f64>,
    
    /// Beam width in degrees
    pub beam_width_degrees: Option<f64>,
    
    /// Transmit power in watts
    pub transmit_power_w: Option<f64>,
    
    /// Is this antenna steerable
    pub is_steerable: bool,
}

/// Communications capability for a satellite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Communications {
    /// List of antennas on the satellite
    pub antennas: Vec<Antenna>,
    
    /// Data rates for uplink/downlink
    pub data_rate: DataRate,
    
    /// Encryption type used
    pub encryption: EncryptionType,
    
    /// Whether the satellite has crosslink capabilities
    pub has_crosslink: bool,
    
    /// Whether the satellite has relay capabilities
    pub is_relay: bool,
    
    /// Whether communications are encrypted
    pub is_encrypted: bool,
    
    /// Modulation schemes supported
    pub modulation_schemes: Vec<String>,
    
    /// Communication protocols supported
    pub protocols: Vec<String>,
    
    /// Operating frequency ranges in MHz
    pub frequency_ranges_mhz: Vec<(f64, f64)>,
}

impl Communications {
    /// Create a new communications capability with minimum required fields
    pub fn new(data_rate: DataRate, encryption: EncryptionType) -> Self {
        let is_encrypted = encryption != EncryptionType::None;
        Self {
            antennas: Vec::new(),
            data_rate,
            encryption,
            has_crosslink: false,
            is_relay: false,
            is_encrypted,
            modulation_schemes: Vec::new(),
            protocols: Vec::new(),
            frequency_ranges_mhz: Vec::new(),
        }
    }
    
    /// Add an antenna to the satellite
    pub fn add_antenna(&mut self, antenna: Antenna) {
        self.antennas.push(antenna);
    }
    
    /// Create and add a simple antenna
    pub fn with_antenna<S: Into<String>>(
        mut self,
        name: S,
        antenna_type: AntennaType,
        frequency_band: FrequencyBand,
    ) -> Self {
        let antenna = Antenna {
            name: name.into(),
            antenna_type,
            frequency_band,
            gain_dbi: None,
            beam_width_degrees: None,
            transmit_power_w: None,
            is_steerable: false,
        };
        self.antennas.push(antenna);
        self
    }
    
    /// Enable crosslink capabilities
    pub fn with_crosslink(mut self) -> Self {
        self.has_crosslink = true;
        self
    }
    
    /// Enable relay capabilities
    pub fn with_relay(mut self) -> Self {
        self.is_relay = true;
        self
    }
    
    /// Add a modulation scheme
    pub fn add_modulation<S: Into<String>>(&mut self, scheme: S) {
        self.modulation_schemes.push(scheme.into());
    }
    
    /// Add a communication protocol
    pub fn add_protocol<S: Into<String>>(&mut self, protocol: S) {
        self.protocols.push(protocol.into());
    }
    
    /// Add a frequency range
    pub fn add_frequency_range(&mut self, min_mhz: f64, max_mhz: f64) {
        self.frequency_ranges_mhz.push((min_mhz, max_mhz));
    }
    
    /// Get total downlink data volume per day (in GB)
    pub fn daily_downlink_capacity_gb(&self) -> f64 {
        // Calculate GB per day (bits per second * seconds in day / bits in GB)
        self.data_rate.downlink_bps * 86400.0 / 8.0 / 1_000_000_000.0
    }
    
    /// Get the maximum transmit power across all antennas
    pub fn max_transmit_power(&self) -> Option<f64> {
        self.antennas
            .iter()
            .filter_map(|a| a.transmit_power_w)
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }
}

impl fmt::Display for FrequencyBand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrequencyBand::UHF => write!(f, "UHF"),
            FrequencyBand::LBand => write!(f, "L-band"),
            FrequencyBand::SBand => write!(f, "S-band"),
            FrequencyBand::CBand => write!(f, "C-band"),
            FrequencyBand::XBand => write!(f, "X-band"),
            FrequencyBand::KuBand => write!(f, "Ku-band"),
            FrequencyBand::KBand => write!(f, "K-band"),
            FrequencyBand::KaBand => write!(f, "Ka-band"),
            FrequencyBand::VBand => write!(f, "V-band"),
            FrequencyBand::Optical => write!(f, "Optical"),
            FrequencyBand::EHF => write!(f, "EHF"),
            FrequencyBand::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl fmt::Display for AntennaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AntennaType::Dish => write!(f, "Dish"),
            AntennaType::PhasedArray => write!(f, "Phased Array"),
            AntennaType::Helical => write!(f, "Helical"),
            AntennaType::Dipole => write!(f, "Dipole"),
            AntennaType::Horn => write!(f, "Horn"),
            AntennaType::Yagi => write!(f, "Yagi"),
            AntennaType::Whip => write!(f, "Whip"),
            AntennaType::Patch => write!(f, "Patch"),
            AntennaType::Optical => write!(f, "Optical"),
            AntennaType::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl fmt::Display for EncryptionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncryptionType::AES => write!(f, "AES"),
            EncryptionType::Military => write!(f, "Military"),
            EncryptionType::NSAType1 => write!(f, "NSA Type 1"),
            EncryptionType::Commercial => write!(f, "Commercial"),
            EncryptionType::TripleDES => write!(f, "Triple DES"),
            EncryptionType::RSA => write!(f, "RSA"),
            EncryptionType::None => write!(f, "None"),
            EncryptionType::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl fmt::Display for DataRate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Format data rates in appropriate units (bps, kbps, Mbps, Gbps)
        fn format_rate(bps: f64) -> String {
            if bps >= 1_000_000_000.0 {
                format!("{:.2} Gbps", bps / 1_000_000_000.0)
            } else if bps >= 1_000_000.0 {
                format!("{:.2} Mbps", bps / 1_000_000.0)
            } else if bps >= 1_000.0 {
                format!("{:.2} kbps", bps / 1_000.0)
            } else {
                format!("{:.0} bps", bps)
            }
        }
        
        write!(
            f,
            "↓{} / ↑{}",
            format_rate(self.downlink_bps),
            format_rate(self.uplink_bps)
        )
    }
}

impl fmt::Display for Antenna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({} {})", self.name, self.antenna_type, self.frequency_band)?;
        
        if let Some(gain) = self.gain_dbi {
            write!(f, ", {:.1}dBi", gain)?;
        }
        
        if let Some(power) = self.transmit_power_w {
            write!(f, ", {:.1}W", power)?;
        }
        
        if self.is_steerable {
            write!(f, ", steerable")?;
        }
        
        Ok(())
    }
}

impl fmt::Display for Communications {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.data_rate)?;
        
        if !self.antennas.is_empty() {
            write!(f, ", {} antenna(s)", self.antennas.len())?;
        }
        
        if self.is_encrypted {
            write!(f, ", {} encryption", self.encryption)?;
        }
        
        if self.has_crosslink {
            write!(f, ", crosslink")?;
        }
        
        if self.is_relay {
            write!(f, ", relay")?;
        }
        
        Ok(())
    }
} 