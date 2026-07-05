use shared::{
    DEFAULT_MAVLINK_UDP_SITL_ADDR, DEFAULT_SERIAL_BAUD, DEFAULT_SERIAL_PORT, TELEMETRY_COMMAND_ADDR,
    TELEMETRY_OUT_ADDR,
};

#[derive(Debug, Clone)]
pub enum IngestMode {
    Serial,
    SitlUdp,
}

#[derive(Debug, Clone)]
pub struct TelemetryConfig {
    pub ingest_mode: IngestMode,
    pub serial_port: String,
    pub serial_baud: u32,
    pub sitl_addr: String,
    pub telemetry_out_addr: String,
    pub command_in_addr: String,
}

impl TelemetryConfig {
    pub fn from_env() -> Self {
        let mode = std::env::var("TELEMETRY_INGEST_MODE").unwrap_or_else(|_| "serial".to_string());
        let ingest_mode = if mode.eq_ignore_ascii_case("sitl") {
            IngestMode::SitlUdp
        } else {
            IngestMode::Serial
        };

        let serial_port =
            std::env::var("TELEMETRY_SERIAL_PORT").unwrap_or_else(|_| DEFAULT_SERIAL_PORT.to_string());

        let serial_baud = std::env::var("TELEMETRY_SERIAL_BAUD")
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(DEFAULT_SERIAL_BAUD);

        let sitl_addr =
            std::env::var("TELEMETRY_SITL_ADDR").unwrap_or_else(|_| DEFAULT_MAVLINK_UDP_SITL_ADDR.to_string());

        let telemetry_out_addr = std::env::var("TELEMETRY_OUT_ADDR")
            .unwrap_or_else(|_| TELEMETRY_OUT_ADDR.to_string());

        let command_in_addr = std::env::var("TELEMETRY_COMMAND_IN_ADDR")
            .unwrap_or_else(|_| TELEMETRY_COMMAND_ADDR.to_string());

        Self {
            ingest_mode,
            serial_port,
            serial_baud,
            sitl_addr,
            telemetry_out_addr,
            command_in_addr,
        }
    }

    pub fn connection_string(&self) -> String {
        match self.ingest_mode {
            IngestMode::Serial => format!("serial:{}:{}", self.serial_port, self.serial_baud),
            IngestMode::SitlUdp => format!("udpin:{}", self.sitl_addr),
        }
    }
}
