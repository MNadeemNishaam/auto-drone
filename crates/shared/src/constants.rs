pub const ARENA_LENGTH_M: f32 = 37.0;
pub const ARENA_WIDTH_M: f32 = 31.0;
pub const ARENA_CEILING_M: f32 = 5.0;

pub const CEILING_WARN_M: f32 = 4.6;
pub const CEILING_CRITICAL_M: f32 = 4.85;

pub const TELEMETRY_OUT_ADDR: &str = "127.0.0.1:14550";
pub const TELEMETRY_COMMAND_ADDR: &str = "127.0.0.1:14551";
pub const VISION_OUT_ADDR: &str = "127.0.0.1:14552";

pub const MAX_BUFFER_ZONE_INCURSIONS: u8 = 4;
pub const BUFFER_ZONE_WEIGHT: f32 = 0.25;

pub const DEFAULT_SERIAL_PORT: &str = "/dev/ttyS4";
pub const DEFAULT_SERIAL_BAUD: u32 = 921_600;
pub const DEFAULT_MAVLINK_UDP_SITL_ADDR: &str = "127.0.0.1:15550";

pub const MAX_UDP_PACKET: usize = 2048;
