use shared::TargetDetected;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct Frame {
    pub frame_id: u64,
}

pub fn detect_targets_stub(frame: &Frame) -> Option<TargetDetected> {
    let cycle = frame.frame_id % 30;

    let letter = match cycle {
        0..=9 => 'A',
        10..=19 => 'B',
        _ => 'C',
    };

    Some(TargetDetected {
        letter,
        relative_x: 2.0 + (frame.frame_id as f32 * 0.01),
        relative_y: 1.0 + (frame.frame_id as f32 * 0.01),
        relative_z: 0.6,
        confidence: 0.85,
        timestamp_ms: now_epoch_ms(),
    })
}

fn now_epoch_ms() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_millis() as u64,
        Err(_) => 0,
    }
}
