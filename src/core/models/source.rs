//! Source definitions for satellite data

use std::fmt;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

/// Source reliability level
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReliabilityLevel {
    /// Confirmed by multiple authoritative sources
    Confirmed,
    
    /// Likely accurate but not fully confirmed
    Likely,
    
    /// Possible but unconfirmed information
    Possible,
    
    /// Questionable reliability
    Questionable,
    
    /// Unknown reliability
    Unknown,
}

/// Source classification level
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClassificationLevel {
    /// Unclassified information
    Unclassified,
    
    /// Restricted information
    Restricted,
    
    /// Confidential information
    Confidential,
    
    /// Secret information
    Secret,
    
    /// Top Secret information
    TopSecret,
    
    /// Custom classification level
    Custom(String),
}

/// Source type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceType {
    /// Official government publication
    Government,
    
    /// Military publication
    Military,
    
    /// Academic publication
    Academic,
    
    /// Commercial/industry publication
    Commercial,
    
    /// News media publication
    Media,
    
    /// Technical publication
    Technical,
    
    /// Amateur observation
    Amateur,
    
    /// Derived from analysis
    Analysis,
    
    /// Internal database
    Internal,
    
    /// Custom source type
    Custom(String),
}

/// Data source information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    /// Name of the source
    pub name: String,
    
    /// Source type
    pub source_type: SourceType,
    
    /// Source URL (if available)
    pub url: Option<String>,
    
    /// Date when the information was published
    pub publication_date: Option<DateTime<Utc>>,
    
    /// Date when the information was accessed/retrieved
    pub access_date: Option<DateTime<Utc>>,
    
    /// Reliability of the source
    pub reliability: ReliabilityLevel,
    
    /// Classification level of the source
    pub classification: ClassificationLevel,
    
    /// Authors or contributors
    pub authors: Vec<String>,
    
    /// Additional notes about the source
    pub notes: Option<String>,
    
    /// Citation format
    pub citation: Option<String>,
}

impl Source {
    /// Create a new source with required fields
    pub fn new<S: Into<String>>(name: S, source_type: SourceType, reliability: ReliabilityLevel) -> Self {
        Self {
            name: name.into(),
            source_type,
            url: None,
            publication_date: None,
            access_date: Some(Utc::now()),
            reliability,
            classification: ClassificationLevel::Unclassified,
            authors: Vec::new(),
            notes: None,
            citation: None,
        }
    }
    
    /// Set the source URL
    pub fn with_url<S: Into<String>>(mut self, url: S) -> Self {
        self.url = Some(url.into());
        self
    }
    
    /// Set the publication date
    pub fn with_publication_date(mut self, date: DateTime<Utc>) -> Self {
        self.publication_date = Some(date);
        self
    }
    
    /// Set the access date
    pub fn with_access_date(mut self, date: DateTime<Utc>) -> Self {
        self.access_date = Some(date);
        self
    }
    
    /// Set the classification level
    pub fn with_classification(mut self, classification: ClassificationLevel) -> Self {
        self.classification = classification;
        self
    }
    
    /// Add an author to the source
    pub fn add_author<S: Into<String>>(&mut self, author: S) {
        self.authors.push(author.into());
    }
    
    /// Set notes about the source
    pub fn with_notes<S: Into<String>>(mut self, notes: S) -> Self {
        self.notes = Some(notes.into());
        self
    }
    
    /// Set citation format
    pub fn with_citation<S: Into<String>>(mut self, citation: S) -> Self {
        self.citation = Some(citation.into());
        self
    }
    
    /// Check if the source is classified
    pub fn is_classified(&self) -> bool {
        matches!(
            self.classification,
            ClassificationLevel::Confidential
                | ClassificationLevel::Secret
                | ClassificationLevel::TopSecret
        )
    }
    
    /// Check if the source is reliable
    pub fn is_reliable(&self) -> bool {
        matches!(
            self.reliability,
            ReliabilityLevel::Confirmed | ReliabilityLevel::Likely
        )
    }
    
    /// Generate a formatted citation string
    pub fn formatted_citation(&self) -> String {
        if let Some(citation) = &self.citation {
            return citation.clone();
        }
        
        let authors = if self.authors.is_empty() {
            String::from("Unknown")
        } else {
            self.authors.join(", ")
        };
        
        let date = self
            .publication_date
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| "n.d.".to_string());
        
        let url = self.url.clone().unwrap_or_default();
        
        format!("{} ({}). {}. {}", authors, date, self.name, url)
    }
}

impl fmt::Display for ReliabilityLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReliabilityLevel::Confirmed => write!(f, "Confirmed"),
            ReliabilityLevel::Likely => write!(f, "Likely"),
            ReliabilityLevel::Possible => write!(f, "Possible"),
            ReliabilityLevel::Questionable => write!(f, "Questionable"),
            ReliabilityLevel::Unknown => write!(f, "Unknown"),
        }
    }
}

impl fmt::Display for ClassificationLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClassificationLevel::Unclassified => write!(f, "Unclassified"),
            ClassificationLevel::Restricted => write!(f, "Restricted"),
            ClassificationLevel::Confidential => write!(f, "Confidential"),
            ClassificationLevel::Secret => write!(f, "Secret"),
            ClassificationLevel::TopSecret => write!(f, "Top Secret"),
            ClassificationLevel::Custom(level) => write!(f, "{}", level),
        }
    }
}

impl fmt::Display for SourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SourceType::Government => write!(f, "Government"),
            SourceType::Military => write!(f, "Military"),
            SourceType::Academic => write!(f, "Academic"),
            SourceType::Commercial => write!(f, "Commercial"),
            SourceType::Media => write!(f, "Media"),
            SourceType::Technical => write!(f, "Technical"),
            SourceType::Amateur => write!(f, "Amateur"),
            SourceType::Analysis => write!(f, "Analysis"),
            SourceType::Internal => write!(f, "Internal"),
            SourceType::Custom(type_name) => write!(f, "{}", type_name),
        }
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}, {})",
            self.name, self.source_type, self.reliability
        )?;
        
        if self.is_classified() {
            write!(f, " [{}]", self.classification)?;
        }
        
        if let Some(date) = self.publication_date {
            write!(f, ", published {}", date.format("%Y-%m-%d"))?;
        }
        
        Ok(())
    }
} 