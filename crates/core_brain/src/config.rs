use shared::{TELEMETRY_COMMAND_ADDR, TELEMETRY_OUT_ADDR, VISION_OUT_ADDR};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct CoreConfig {
    pub telemetry_in_addr: String,
    pub vision_in_addr: String,
    pub telemetry_command_addr: String,
    pub race_map_path: PathBuf,
}

impl CoreConfig {
    pub fn from_env() -> Self {
        let telemetry_in_addr =
            std::env::var("CORE_TELEMETRY_IN_ADDR").unwrap_or_else(|_| TELEMETRY_OUT_ADDR.to_string());
        let vision_in_addr =
            std::env::var("CORE_VISION_IN_ADDR").unwrap_or_else(|_| VISION_OUT_ADDR.to_string());
        let telemetry_command_addr = std::env::var("CORE_TELEMETRY_COMMAND_ADDR")
            .unwrap_or_else(|_| TELEMETRY_COMMAND_ADDR.to_string());
        let race_map_path = std::env::var("CORE_RACE_MAP_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("config/race_map.toml"));

        Self {
            telemetry_in_addr,
            vision_in_addr,
            telemetry_command_addr,
            race_map_path,
        }
    }
}
