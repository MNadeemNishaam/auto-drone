# Auto Drone Companion Stack (Rust)

Competition-aligned companion computer stack for ROBOFEST 2026 autonomous drone missions on Radxa Zero 3W.

## Modules

- telemetry_daemon: MAVLink ingest from /dev/ttyS4 (921600), emits clean telemetry to UDP 127.0.0.1:14550.
- core_brain: mission state machine, race map boot logic, alphabetical target validation, safety and failsafe relay.
- vision_processor: camera processing stub that emits TargetDetected JSON on UDP 127.0.0.1:14552.
- shared: constants, message contracts, and race_map.toml schema/validation.

## Key Safety/Rule Alignment

- Arena dimensions and 5m ceiling thresholds are centralized in shared constants.
- Buffer-zone incursions are counted and Emergency_Failsafe triggers on 4th incursion.
- BootCheck loads race_map.toml for direct HighSpeed_Race, else enters Mapping_Explore.
- Touchdown gating in race mode validates strict alphabetical target progression.

## Build

```bash
cargo build
```

## Run (hardware serial)

```bash
cargo run -p telemetry_daemon
cargo run -p core_brain
cargo run -p vision_processor
```

## Run (SITL)

```bash
export TELEMETRY_INGEST_MODE=sitl
export TELEMETRY_SITL_ADDR=127.0.0.1:15550
./scripts/sitl_redirect.sh 14540
cargo run -p telemetry_daemon
```
