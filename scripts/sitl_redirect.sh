#!/usr/bin/env bash
set -euo pipefail

# Redirect incoming MAVLink stream for desktop SITL testing to 127.0.0.1:15550.
# Example usage (if SITL emits to 14540):
#   ./scripts/sitl_redirect.sh 14540

SRC_PORT="${1:-14540}"
DST_ADDR="127.0.0.1"
DST_PORT="15550"

echo "Relaying UDP ${SRC_PORT} -> ${DST_ADDR}:${DST_PORT}"
exec socat -u "UDP-RECV:${SRC_PORT},reuseaddr,fork" "UDP-SENDTO:${DST_ADDR}:${DST_PORT}"
