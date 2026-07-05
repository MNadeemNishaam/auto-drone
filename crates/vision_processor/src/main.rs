mod config;
mod detector_stub;

use anyhow::{Context, Result};
use config::VisionConfig;
use detector_stub::{detect_targets_stub, Frame};
use std::collections::VecDeque;
use std::net::UdpSocket;
use std::thread;
use std::time::Duration;
use tracing::{error, info, warn};

const FRAME_QUEUE_CAPACITY: usize = 32;

fn init_logging() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init();
}

fn run(cfg: VisionConfig) -> Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:0").context("failed to bind vision UDP publisher")?;

    let mut frame_queue: VecDeque<Frame> = VecDeque::with_capacity(FRAME_QUEUE_CAPACITY);
    let mut frame_id = 0_u64;
    let frame_period_ms = (1000_u64 / u64::from(cfg.mock_fps)).max(1);

    info!(
        "vision_processor started: output={} fps={} queue_capacity={}",
        cfg.output_addr, cfg.mock_fps, FRAME_QUEUE_CAPACITY
    );

    loop {
        frame_id = frame_id.saturating_add(1);

        if frame_queue.len() == FRAME_QUEUE_CAPACITY {
            let _ = frame_queue.pop_front();
            warn!("vision frame queue saturated; dropping oldest frame");
        }

        frame_queue.push_back(Frame { frame_id });

        while let Some(frame) = frame_queue.pop_front() {
            if let Some(detection) = detect_targets_stub(&frame) {
                match serde_json::to_vec(&detection) {
                    Ok(payload) => {
                        if let Err(e) = socket.send_to(&payload, &cfg.output_addr) {
                            warn!("failed to publish detection: {}", e);
                        }
                    }
                    Err(e) => warn!("failed to serialize detection packet: {}", e),
                }
            }
        }

        thread::sleep(Duration::from_millis(frame_period_ms));
    }
}

fn main() {
    init_logging();
    let cfg = VisionConfig::from_env();

    if let Err(e) = run(cfg).context("vision_processor execution failed") {
        error!("{}", e);
    }
}
