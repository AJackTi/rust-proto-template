#!/usr/bin/env bash
# End-to-end smoke test: starts examples/server on an ephemeral port and runs
# examples/client against it. The client verifies every RPC shape, gRPC health
# checking and server reflection.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

if ! command -v python3 >/dev/null 2>&1; then
    echo "python3 is required to pick a free port" >&2
    exit 1
fi

if [[ -z "${PORT:-}" ]]; then
    PORT="$(python3 -c 'import socket
s = socket.socket()
s.bind(("127.0.0.1", 0))
print(s.getsockname()[1])
s.close()')"
fi

cargo build --examples

BIND_ADDR="127.0.0.1:${PORT}" ./target/debug/examples/server &
SERVER_PID=$!
trap 'kill "${SERVER_PID}" 2>/dev/null || true' EXIT

SERVER_URL="http://127.0.0.1:${PORT}" ./target/debug/examples/client
