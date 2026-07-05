#!/usr/bin/env bash
set -euo pipefail

# Example local run command set. Start each module in its own terminal if preferred.

cargo run -p telemetry_daemon &
T_PID=$!

cargo run -p core_brain &
C_PID=$!

cargo run -p vision_processor &
V_PID=$!

cleanup() {
  kill "$T_PID" "$C_PID" "$V_PID" 2>/dev/null || true
}

trap cleanup EXIT INT TERM
wait
