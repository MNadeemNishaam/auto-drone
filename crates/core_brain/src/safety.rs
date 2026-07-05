use shared::{
    TelemetryPacket, ARENA_CEILING_M, ARENA_LENGTH_M, ARENA_WIDTH_M, MAX_BUFFER_ZONE_INCURSIONS,
};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[derive(Debug)]
pub struct SafetyTracker {
    incursions: AtomicU8,
    was_in_buffer_zone: AtomicBool,
}

impl SafetyTracker {
    pub fn new() -> Self {
        Self {
            incursions: AtomicU8::new(0),
            was_in_buffer_zone: AtomicBool::new(false),
        }
    }

    pub fn incursions(&self) -> u8 {
        self.incursions.load(Ordering::Relaxed)
    }

    pub fn update_from_telemetry(&self, packet: &TelemetryPacket) {
        let currently_in = packet.in_buffer_zone;
        let previously_in = self.was_in_buffer_zone.swap(currently_in, Ordering::Relaxed);

        if currently_in && !previously_in {
            self.incursions.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn hard_limit_reached(&self) -> bool {
        self.incursions() >= MAX_BUFFER_ZONE_INCURSIONS
    }

    pub fn out_of_arena(packet: &TelemetryPacket) -> bool {
        packet.local_position.x_m < 0.0
            || packet.local_position.x_m > ARENA_LENGTH_M
            || packet.local_position.y_m < 0.0
            || packet.local_position.y_m > ARENA_WIDTH_M
            || (-packet.local_position.z_m) > ARENA_CEILING_M
    }
}
