use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RaceMapError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("toml parse error: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("toml encode error: {0}")]
    Encode(#[from] toml::ser::Error),
    #[error("invalid map: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaceMap {
    pub map_version: u8,
    pub source_run_id: String,
    pub generated_at_epoch_ms: u64,
    pub waypoints: Vec<Waypoint3D>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Waypoint3D {
    pub letter: char,
    pub x_m: f32,
    pub y_m: f32,
    pub z_m: f32,
    pub confidence: f32,
    pub observed_at_epoch_ms: u64,
}

impl RaceMap {
    pub fn load_from_path(path: &Path) -> Result<Self, RaceMapError> {
        let raw = fs::read_to_string(path)?;
        let map: RaceMap = toml::from_str(&raw)?;
        map.validate()?;
        Ok(map)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), RaceMapError> {
        self.validate()?;
        let raw = toml::to_string_pretty(self)?;
        fs::write(path, raw)?;
        Ok(())
    }

    pub fn validate(&self) -> Result<(), RaceMapError> {
        if self.waypoints.is_empty() {
            return Err(RaceMapError::Invalid("waypoints cannot be empty".to_string()));
        }

        let mut seen = BTreeSet::new();
        let mut expected = 'A';

        for waypoint in &self.waypoints {
            if !waypoint.letter.is_ascii_uppercase() {
                return Err(RaceMapError::Invalid(format!(
                    "waypoint letter {} is not uppercase",
                    waypoint.letter
                )));
            }

            if waypoint.letter != expected {
                return Err(RaceMapError::Invalid(format!(
                    "expected letter {}, got {}",
                    expected, waypoint.letter
                )));
            }

            if !seen.insert(waypoint.letter) {
                return Err(RaceMapError::Invalid(format!(
                    "duplicate letter {}",
                    waypoint.letter
                )));
            }

            if !(0.0..=1.0).contains(&waypoint.confidence) {
                return Err(RaceMapError::Invalid(format!(
                    "invalid confidence {} for {}",
                    waypoint.confidence, waypoint.letter
                )));
            }

            expected = ((expected as u8) + 1) as char;
        }

        Ok(())
    }
}
