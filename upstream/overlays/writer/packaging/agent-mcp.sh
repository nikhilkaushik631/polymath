#!/bin/sh
# Local macOS packaging adapter. All document operations stay in the Rust CLI.
set -eu
repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
name="Iris Writer"
port=17981
cli="$repo/target/release/iris-writer-cli"
gui="$repo/dist/$name.app/Contents/MacOS/$name"
mode=${1:-live}
case "$mode" in
    headless|live|launch) ;;
    *) printf 'Usage: %s [live|headless|launch]\n' "$0" >&2; exit 2 ;;
esac
if [ ! -x "$cli" ]; then
    printf '%s CLI is missing. Build it first: CARGO_BUILD_JOBS=1 cargo build --locked --release -p iris-writer-cli\n' "$name" >&2
    exit 1
fi
if [ "$mode" = headless ]; then
    exec "$cli" mcp
fi
if [ "$(uname -s)" != Darwin ]; then
    printf 'Live auto-launch is currently packaged for macOS. Use headless, or start the native app with --control %s and connect its CLI manually.\n' "$port" >&2
    exit 1
fi
if [ ! -x "$gui" ]; then gui="$repo/target/release/iris-writer"; fi
if [ ! -x "$gui" ]; then
    printf '%s app is missing. Build it first: CARGO_BUILD_JOBS=1 cargo build --locked --release -p iris-writer\n' "$name" >&2
    exit 1
fi
# Serialize simultaneous client startups. Release before handing stdio to MCP.
umask 077
runtime="$repo/target/agent-runtime"
mkdir -p "$runtime"
lock="$runtime/start.lock"
attempt=0
until mkdir "$lock" 2>/dev/null; do
    attempt=$((attempt + 1))
    if [ "$attempt" -ge 100 ]; then
        printf 'Another %s agent window is starting. Retry shortly; if a launcher crashed, remove the empty lock directory %s.\n' "$name" "$lock" >&2
        exit 1
    fi
    sleep 0.1
done
trap 'rmdir "$lock" 2>/dev/null || true' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
listener() {
    /usr/sbin/lsof -nP -a -iTCP:"$port" -sTCP:LISTEN -t 2>/dev/null || true
}
check_listener() {
    # Do not send document commands or credentials to another app using this port.
    case "$1" in ''|*[!0-9]*) return 1 ;; esac
    /usr/sbin/lsof -a -p "$1" -d txt -Fn 2>/dev/null |
        /usr/bin/grep -F -x -q -e "n$gui" -e "n$repo/target/release/iris-writer"
}
pid=$(listener)
if [ -z "$pid" ]; then
    # Leave the window alive when the agent exits, preserving unsaved work.
    nohup "$gui" --control "$port" </dev/null >>"$runtime/app.log" 2>&1 &
    attempt=0
    while [ -z "$pid" ]; do
        attempt=$((attempt + 1))
        if [ "$attempt" -ge 100 ]; then
            printf '%s did not open its local control port. See %s/app.log.\n' "$name" "$runtime" >&2
            exit 1
        fi
        sleep 0.1
        pid=$(listener)
    done
fi
if ! check_listener "$pid"; then
    printf 'Port %s belongs to another process. Close that listener or use a manually configured port; no agent was connected.\n' "$port" >&2
    exit 1
fi
rmdir "$lock"
trap - EXIT INT TERM
if [ "$mode" = launch ]; then
    printf '%s is ready for agents on 127.0.0.1:%s. The window stays open until you close it.\n' "$name" "$port" >&2
    exit 0
fi
# stdout must contain only JSON-RPC; never print launch messages here.
exec "$cli" mcp --connect "127.0.0.1:$port"
