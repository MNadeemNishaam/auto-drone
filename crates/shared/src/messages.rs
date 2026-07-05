use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct LocalPositionNed {
    pub x_m: f32,
    pub y_m: f32,
    pub z_m: f32,
    pub vx_mps: f32,
    pub vy_mps: f32,
    pub vz_mps: f32,
    pub timestamp_ms: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CeilingRisk {
    Normal,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryPacket {
    pub local_position: LocalPositionNed,
    pub ceiling_risk: CeilingRisk,
    pub in_buffer_zone: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetDetected {
    pub letter: char,
    pub relative_x: f32,
    pub relative_y: f32,
    pub relative_z: f32,
    pub confidence: f32,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MissionState {
    BootCheck,
    MappingExplore,
    PathOptimization,
    HighSpeedRace,
    EmergencyFailsafe,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CoreCommand {
    LandNow { reason: String },
    HoldPosition { reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TelemetryEvent {
    Position(TelemetryPacket),
    Command(CoreCommand),
}
