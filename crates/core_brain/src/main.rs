mod config;
mod safety;
mod state_machine;

use anyhow::{Context, Result};
use config::CoreConfig;
use safety::SafetyTracker;
use shared::{
    CoreCommand, MissionState, RaceMap, TargetDetected, TelemetryEvent, TelemetryPacket, Waypoint3D,
};
use state_machine::StateMachine;
use std::collections::BTreeMap;
use std::net::UdpSocket;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tracing::{error, info, warn};

const MAX_PACKET: usize = 2048;

enum BrainEvent {
    Telemetry(TelemetryPacket),
    Vision(TargetDetected),
}

struct CoreBrain {
    state_machine: StateMachine,
    safety: Arc<SafetyTracker>,
    expected_letter: char,
    mapping_points: BTreeMap<char, Waypoint3D>,
    race_map: Option<RaceMap>,
    last_telemetry: Option<TelemetryPacket>,
}

impl CoreBrain {
    fn new() -> Self {
        Self {
            state_machine: StateMachine::new(),
            safety: Arc::new(SafetyTracker::new()),
            expected_letter: 'A',
            mapping_points: BTreeMap::new(),
            race_map: None,
            last_telemetry: None,
        }
    }

    fn boot_check(&mut self, cfg: &CoreConfig) {
        if cfg.race_map_path.exists() {
            match RaceMap::load_from_path(&cfg.race_map_path) {
                Ok(map) => {
                    self.expected_letter = 'A';
                    self.race_map = Some(map);
                    self.state_machine.transition(MissionState::HighSpeedRace);
                    info!("BootCheck: race_map.toml found -> HighSpeedRace");
                }
                Err(e) => {
                    warn!("BootCheck: invalid race_map.toml ({}); entering MappingExplore", e);
                    self.state_machine.transition(MissionState::MappingExplore);
                }
            }
        } else {
            self.state_machine.transition(MissionState::MappingExplore);
            info!("BootCheck: race_map.toml absent -> MappingExplore");
        }
    }

    fn handle_telemetry(&mut self, telemetry: TelemetryPacket) {
        self.safety.update_from_telemetry(&telemetry);
        self.last_telemetry = Some(telemetry.clone());

        if SafetyTracker::out_of_arena(&telemetry) {
            warn!("arena limit exceeded; forcing failsafe");
            self.state_machine.transition(MissionState::EmergencyFailsafe);
            return;
        }

        if self.safety.hard_limit_reached() {
            warn!("buffer zone incursion hard limit reached; forcing failsafe");
            self.state_machine.transition(MissionState::EmergencyFailsafe);
        }
    }

    fn handle_vision(&mut self, detection: TargetDetected) {
        match self.state_machine.current() {
            MissionState::MappingExplore => {
                let waypoint = Waypoint3D {
                    letter: detection.letter,
                    x_m: detection.relative_x,
                    y_m: detection.relative_y,
                    z_m: detection.relative_z,
                    confidence: detection.confidence,
                    observed_at_epoch_ms: detection.timestamp_ms,
                };

                self.mapping_points.insert(detection.letter, waypoint);

                if self.mapping_points.len() >= 3 {
                    self.state_machine.transition(MissionState::PathOptimization);
                }
            }
            MissionState::HighSpeedRace => {
                if detection.letter == self.expected_letter {
                    info!(
                        "target {} validated in alphabetical order; touchdown may proceed",
                        detection.letter
                    );
                    self.expected_letter = ((self.expected_letter as u8) + 1) as char;
                } else {
                    warn!(
                        "out-of-order detection: expected {}, got {}",
                        self.expected_letter, detection.letter
                    );
                }
            }
            _ => {}
        }
    }

    fn run_path_optimization(&mut self, cfg: &CoreConfig) {
        let mut waypoints: Vec<Waypoint3D> = self.mapping_points.values().cloned().collect();
        waypoints.sort_by_key(|w| w.letter);

        let map = RaceMap {
            map_version: 1,
            source_run_id: format!("run-{}", now_epoch_ms()),
            generated_at_epoch_ms: now_epoch_ms(),
            waypoints,
        };

        match map.save_to_path(&cfg.race_map_path) {
            Ok(()) => {
                self.race_map = Some(map);
                self.expected_letter = 'A';
                self.state_machine.transition(MissionState::HighSpeedRace);
                info!("PathOptimization complete: race_map saved, entering HighSpeedRace");
            }
            Err(e) => {
                warn!("failed to persist race_map.toml: {}; returning to MappingExplore", e);
                self.state_machine.transition(MissionState::MappingExplore);
            }
        }
    }
}

fn now_epoch_ms() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(dur) => dur.as_millis() as u64,
        Err(_) => 0,
    }
}

fn spawn_telemetry_listener(addr: String, tx: mpsc::Sender<BrainEvent>) {
    thread::spawn(move || {
        let socket = match UdpSocket::bind(&addr) {
            Ok(s) => s,
            Err(e) => {
                error!("failed to bind telemetry listener {}: {}", addr, e);
                return;
            }
        };

        if let Err(e) = socket.set_read_timeout(Some(Duration::from_millis(200))) {
            warn!("failed to configure telemetry listener timeout: {}", e);
        }

        let mut buf = [0_u8; MAX_PACKET];

        loop {
            match socket.recv_from(&mut buf) {
                Ok((size, _)) => match serde_json::from_slice::<TelemetryEvent>(&buf[..size]) {
                    Ok(TelemetryEvent::Position(packet)) => {
                        if tx.send(BrainEvent::Telemetry(packet)).is_err() {
                            return;
                        }
                    }
                    Ok(TelemetryEvent::Command(_)) => {}
                    Err(e) => warn!("invalid telemetry packet ignored: {}", e),
                },
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => warn!("telemetry listener receive error: {}", e),
            }
        }
    });
}

fn spawn_vision_listener(addr: String, tx: mpsc::Sender<BrainEvent>) {
    thread::spawn(move || {
        let socket = match UdpSocket::bind(&addr) {
            Ok(s) => s,
            Err(e) => {
                error!("failed to bind vision listener {}: {}", addr, e);
                return;
            }
        };

        if let Err(e) = socket.set_read_timeout(Some(Duration::from_millis(200))) {
            warn!("failed to configure vision listener timeout: {}", e);
        }

        let mut buf = [0_u8; MAX_PACKET];

        loop {
            match socket.recv_from(&mut buf) {
                Ok((size, _)) => match serde_json::from_slice::<TargetDetected>(&buf[..size]) {
                    Ok(packet) => {
                        if tx.send(BrainEvent::Vision(packet)).is_err() {
                            return;
                        }
                    }
                    Err(e) => warn!("invalid vision packet ignored: {}", e),
                },
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => warn!("vision listener receive error: {}", e),
            }
        }
    });
}

fn send_failsafe_land(command_addr: &str, reason: &str) {
    let socket = match UdpSocket::bind("127.0.0.1:0") {
        Ok(s) => s,
        Err(e) => {
            error!("failed to bind command sender socket: {}", e);
            return;
        }
    };

    let command = CoreCommand::LandNow {
        reason: reason.to_string(),
    };

    match serde_json::to_vec(&command) {
        Ok(payload) => {
            if let Err(e) = socket.send_to(&payload, command_addr) {
                error!("failed to send failsafe command to telemetry_daemon: {}", e);
            }
        }
        Err(e) => error!("failed to serialize failsafe command: {}", e),
    }
}

fn run(cfg: CoreConfig) -> Result<()> {
    let (tx, rx): (mpsc::Sender<BrainEvent>, Receiver<BrainEvent>) = mpsc::channel();

    spawn_telemetry_listener(cfg.telemetry_in_addr.clone(), tx.clone());
    spawn_vision_listener(cfg.vision_in_addr.clone(), tx);

    let mut brain = CoreBrain::new();
    brain.boot_check(&cfg);

    loop {
        if brain.state_machine.current() == MissionState::EmergencyFailsafe {
            send_failsafe_land(
                &cfg.telemetry_command_addr,
                "buffer-zone limit or arena safety breach",
            );
            info!("EmergencyFailsafe executed: land-now issued");
            thread::sleep(Duration::from_secs(1));
            continue;
        }

        if brain.state_machine.current() == MissionState::PathOptimization {
            brain.run_path_optimization(&cfg);
            continue;
        }

        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(BrainEvent::Telemetry(packet)) => brain.handle_telemetry(packet),
            Ok(BrainEvent::Vision(packet)) => brain.handle_vision(packet),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(anyhow::anyhow!("core_brain event pipeline disconnected"));
            }
        }
    }
}

fn init_logging() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init();
}

fn main() {
    init_logging();
    let cfg = CoreConfig::from_env();

    if let Err(e) = run(cfg).context("core_brain execution failed") {
        error!("{}", e);
    }
}
