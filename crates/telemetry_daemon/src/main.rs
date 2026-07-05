mod config;

use anyhow::{Context, Result};
use config::TelemetryConfig;
use mavlink::common::{
    MavMessage, COMMAND_LONG_DATA, LOCAL_POSITION_NED_DATA, MAV_CMD_COMPONENT_ARM_DISARM,
    MAV_CMD_NAV_LAND,
};
use mavlink::{connect, MavConnection, MavHeader};
use shared::{
    CeilingRisk, CoreCommand, LocalPositionNed, TelemetryEvent, TelemetryPacket, ARENA_LENGTH_M,
    ARENA_WIDTH_M, CEILING_CRITICAL_M, CEILING_WARN_M, MAX_UDP_PACKET,
};
use std::net::UdpSocket;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;
use tracing::{error, info, warn};

fn init_logging() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init();
}

fn spawn_command_listener(addr: String) -> Receiver<CoreCommand> {
    let (tx, rx) = mpsc::channel::<CoreCommand>();
    thread::spawn(move || {
        let socket = match UdpSocket::bind(&addr) {
            Ok(s) => s,
            Err(e) => {
                error!("failed to bind command listener {}: {}", addr, e);
                return;
            }
        };

        if let Err(e) = socket.set_read_timeout(Some(Duration::from_millis(200))) {
            warn!("failed to set command listener timeout: {}", e);
        }

        let mut buf = [0_u8; MAX_UDP_PACKET];

        loop {
            match socket.recv_from(&mut buf) {
                Ok((size, _)) => {
                    match serde_json::from_slice::<CoreCommand>(&buf[..size]) {
                        Ok(cmd) => {
                            if tx.send(cmd).is_err() {
                                warn!("command channel closed; stopping listener");
                                return;
                            }
                        }
                        Err(e) => warn!("invalid command packet ignored: {}", e),
                    }
                }
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => warn!("command listener receive error: {}", e),
            }
        }
    });

    rx
}

fn connect_mavlink(
    cfg: &TelemetryConfig,
) -> Result<Box<dyn MavConnection<MavMessage> + std::marker::Send + std::marker::Sync>> {
    connect::<MavMessage>(&cfg.connection_string())
        .with_context(|| format!("unable to connect MAVLink via {}", cfg.connection_string()))
}

fn classify_ceiling_risk(local_z_m: f32) -> CeilingRisk {
    let height_m = -local_z_m;
    if height_m >= CEILING_CRITICAL_M {
        CeilingRisk::Critical
    } else if height_m >= CEILING_WARN_M {
        CeilingRisk::Warning
    } else {
        CeilingRisk::Normal
    }
}

fn in_buffer_zone(x_m: f32, y_m: f32) -> bool {
    let margin = 1.0_f32;
    x_m < margin || x_m > (ARENA_LENGTH_M - margin) || y_m < margin || y_m > (ARENA_WIDTH_M - margin)
}

fn emit_telemetry(socket: &UdpSocket, out_addr: &str, packet: TelemetryPacket) {
    let event = TelemetryEvent::Position(packet);
    match serde_json::to_vec(&event) {
        Ok(payload) => {
            if let Err(e) = socket.send_to(&payload, out_addr) {
                warn!("failed to publish telemetry UDP packet: {}", e);
            }
        }
        Err(e) => warn!("telemetry serialization failed: {}", e),
    }
}

fn send_land_command(
    conn: &mut dyn MavConnection<MavMessage>,
    reason: &str,
) -> Result<()> {
    let header = MavHeader {
        system_id: 253,
        component_id: 191,
        sequence: 0,
    };

    let disarm = MavMessage::COMMAND_LONG(COMMAND_LONG_DATA {
        target_system: 1,
        target_component: 1,
        command: MAV_CMD_COMPONENT_ARM_DISARM,
        confirmation: 0,
        param1: 0.0,
        param2: 0.0,
        param3: 0.0,
        param4: 0.0,
        param5: 0.0,
        param6: 0.0,
        param7: 0.0,
    });

    let land = MavMessage::COMMAND_LONG(COMMAND_LONG_DATA {
        target_system: 1,
        target_component: 1,
        command: MAV_CMD_NAV_LAND,
        confirmation: 0,
        param1: 0.0,
        param2: 0.0,
        param3: 0.0,
        param4: 0.0,
        param5: 0.0,
        param6: 0.0,
        param7: 0.0,
    });

    conn.send(&header, &land)
        .context("failed to send NAV_LAND command")?;
    conn.send(&header, &disarm)
        .context("failed to send ARM_DISARM command")?;

    info!("failsafe landing commands relayed: {}", reason);
    Ok(())
}

fn process_command(
    conn: &mut dyn MavConnection<MavMessage>,
    command: CoreCommand,
) -> Result<()> {
    match command {
        CoreCommand::LandNow { reason } => send_land_command(conn, &reason),
        CoreCommand::HoldPosition { reason } => {
            info!("hold position requested by core_brain: {}", reason);
            Ok(())
        }
    }
}

fn parse_local_position(message: MavMessage) -> Option<LOCAL_POSITION_NED_DATA> {
    match message {
        MavMessage::LOCAL_POSITION_NED(data) => Some(data),
        _ => None,
    }
}

fn run_loop(cfg: TelemetryConfig) -> Result<()> {
    let mut mav_conn = connect_mavlink(&cfg)?;
    let publisher = UdpSocket::bind("127.0.0.1:0").context("failed to bind telemetry UDP publisher")?;
    let command_rx = spawn_command_listener(cfg.command_in_addr.clone());

    info!(
        "telemetry_daemon started: source={} out={} cmd_in={}",
        cfg.connection_string(),
        cfg.telemetry_out_addr,
        cfg.command_in_addr
    );

    loop {
        while let Ok(command) = command_rx.try_recv() {
            if let Err(e) = process_command(&mut *mav_conn, command) {
                warn!("failed to relay command to FC: {}", e);
            }
        }

        match mav_conn.recv() {
            Ok((_header, message)) => {
                if let Some(local) = parse_local_position(message) {
                    let pos = LocalPositionNed {
                        x_m: local.x,
                        y_m: local.y,
                        z_m: local.z,
                        vx_mps: local.vx,
                        vy_mps: local.vy,
                        vz_mps: local.vz,
                        timestamp_ms: local.time_boot_ms,
                    };

                    let ceiling_risk = classify_ceiling_risk(pos.z_m);
                    if ceiling_risk != CeilingRisk::Normal {
                        warn!(
                            "ceiling risk {:?}: relative height {:.2}m (z={:.2})",
                            ceiling_risk,
                            -pos.z_m,
                            pos.z_m
                        );
                    }

                    let packet = TelemetryPacket {
                        local_position: pos,
                        ceiling_risk,
                        in_buffer_zone: in_buffer_zone(pos.x_m, pos.y_m),
                    };

                    emit_telemetry(&publisher, &cfg.telemetry_out_addr, packet);
                }
            }
            Err(e) => {
                warn!("MAVLink receive error: {}", e);
                thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

fn main() {
    init_logging();
    let cfg = TelemetryConfig::from_env();
    if let Err(e) = run_loop(cfg) {
        error!("telemetry_daemon stopped with error: {}", e);
    }
}
