# SITL Testing Notes

## MAVLink redirect marker

To feed MAVLink simulation into the telemetry daemon without hardware serial, set:

- TELEMETRY_INGEST_MODE=sitl
- TELEMETRY_SITL_ADDR=127.0.0.1:15550

Then route simulator UDP stream to 127.0.0.1:15550:

```bash
./scripts/sitl_redirect.sh 14540
```

This satisfies the required desktop marker path for incoming MAVLink redirection to 127.0.0.1:15550.

## Bring up stack

```bash
cargo run -p telemetry_daemon
cargo run -p core_brain
cargo run -p vision_processor
```

## Optional smoke check

Listen for telemetry packets:

```bash
nc -luk 14550
```

Listen for vision packets:

```bash
nc -luk 14552
```
