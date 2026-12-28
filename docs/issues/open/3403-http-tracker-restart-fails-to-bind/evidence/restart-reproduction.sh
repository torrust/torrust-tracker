#!/usr/bin/env bash
# Disposable reproduction script of this issue: it restarts a real tracker on the same ports after
# different kinds of closed connections and shows whether the second start works.
#
# Usage: restart-reproduction.sh <tracker binary> <run directory> <scenario>...
# Scenarios: server-closes, open-at-shutdown, client-closes, other-listeners, how-long
#
# Each scenario uses its own HTTP tracker port, so one scenario cannot affect the next. The UDP
# tracker (26969), the REST API (21280) and the health check API (21380) keep their ports.
# The script stops only the processes it started, by PID.
set -u

BIN=$(realpath "$1")
RUN=$(realpath "$2")
shift 2
CONFIG_TEMPLATE="$(dirname "$(realpath "$0")")/tracker.toml"
mkdir -p "$RUN/storage"
cd "$RUN" || exit 1

say() { echo "[$(date -u +%T.%3N)] $*"; }

# Starts the tracker and sets PID. Returns 0 when it is ready, 1 when it exited during startup.
start_tracker() { # $1 = HTTP tracker port, $2 = log file
    sed "s/HTTP_TRACKER_PORT/$1/" "$CONFIG_TEMPLATE" > "$RUN/tracker-$1.toml"
    say "start the tracker with the HTTP tracker on port $1, log $2"
    TORRUST_TRACKER_CONFIG_TOML_PATH="$RUN/tracker-$1.toml" "$BIN" > "$RUN/$2" 2>&1 &
    PID=$!
    for _ in $(seq 1 100); do
        if grep -q "signal handlers installed" "$RUN/$2"; then
            say "pid $PID is ready"
            return 0
        fi
        kill -0 "$PID" 2> /dev/null || break
        sleep 0.1
    done
    if kill -0 "$PID" 2> /dev/null; then
        say "pid $PID is not ready after 10 s; stopping it"
        kill -INT "$PID"
    fi
    wait "$PID"
    local exit_code=$?
    say "pid $PID exited during startup with exit code $exit_code"
    return 1
}

stop_tracker() {
    say "send SIGINT to pid $PID"
    kill -INT "$PID"
    wait "$PID"
    local exit_code=$?
    say "pid $PID exited with exit code $exit_code"
}

# Prints the start line of each service and every ERROR record of a tracker log.
show_log() { # $1 = log file
    jq -c 'select(.level == "ERROR" or (.message | test("^Started (HTTP tracker|tracker API|health check API|UDP tracker)$")))
        | del(.timestamp, .kind)' "$RUN/$1"
}

show_sockets() { # $@ = ports
    local pattern
    pattern=$(printf ':%s\\b|' "$@")
    say "ss -tan, ports $*"
    ss -tan | grep -E "${pattern%|}" || echo "(no TCP socket on these ports)"
}

# Fails when there is no answer or the HTTP status is an error.
get() { # $@ = curl arguments
    say "curl $*"
    curl -s -f -o /dev/null -w 'HTTP %{http_code}\n' "$@"
}

# The connections that the scenario needs were not made, so a restart would show nothing about the
# bug. Reports that instead of a restart result, and stops the tracker if it runs.
setup_failed() { # $1 = scenario name
    echo "SETUP FAILED $1: no restart was tried"
    if kill -0 "$PID" 2> /dev/null; then stop_tracker; fi
}

restart_after_3_seconds() { # $1 = HTTP tracker port, $2 = scenario name, $3... = ports to show
    local port=$1 name=$2
    shift 2
    stop_tracker
    show_sockets "$@"
    sleep 3
    if start_tracker "$port" "$name-run2.log"; then
        echo "RESULT $name: the restart worked"
        stop_tracker
    else
        echo "RESULT $name: the restart FAILED"
    fi
    show_log "$name-run2.log"
}

server_closes() {
    local port=27081
    echo "===== server-closes: the tracker closes one connection, restart after 3 s"
    start_tracker $port server-closes-run1.log || { setup_failed server-closes; return; }
    get -H 'Connection: close' "http://127.0.0.1:$port/health_check" || { setup_failed server-closes; return; }
    show_sockets $port
    restart_after_3_seconds $port server-closes $port
}

open_at_shutdown() {
    local port=27082
    echo "===== open-at-shutdown: a keep-alive connection is open when the tracker stops, restart after 3 s"
    start_tracker $port open-at-shutdown-run1.log || { setup_failed open-at-shutdown; return; }
    python3 -c '
import datetime, socket, sys
def now(): return datetime.datetime.now(datetime.timezone.utc).strftime("%H:%M:%S.%f")[:-3]
connection = socket.create_connection(("127.0.0.1", int(sys.argv[1])))
connection.send(b"GET /health_check HTTP/1.1\r\nHost: localhost\r\n\r\n")
print(f"[{now()}] client: got", connection.recv(4096).split(b"\r\n")[0].decode(), flush=True)
while connection.recv(4096): pass
print(f"[{now()}] client: the tracker closed the connection, closing it too", flush=True)
connection.close()
' $port &
    local client=$!
    sleep 1
    # The client still runs only if it got its answer and waits with the connection open.
    kill -0 "$client" 2> /dev/null || { setup_failed open-at-shutdown; return; }
    show_sockets $port
    say "send SIGINT to pid $PID"
    kill -INT "$PID"
    wait "$client"
    wait "$PID"
    say "pid $PID exited with exit code $?"
    show_sockets $port
    sleep 3
    if start_tracker $port open-at-shutdown-run2.log; then
        echo "RESULT open-at-shutdown: the restart worked"
        stop_tracker
    else
        echo "RESULT open-at-shutdown: the restart FAILED"
    fi
    show_log open-at-shutdown-run2.log
}

client_closes() {
    local port=27083
    echo "===== client-closes: only the client closes its connection, restart after 3 s"
    start_tracker $port client-closes-run1.log || { setup_failed client-closes; return; }
    get "http://127.0.0.1:$port/health_check" || { setup_failed client-closes; return; }
    show_sockets $port
    restart_after_3_seconds $port client-closes $port
}

other_listeners() {
    local port=27084
    echo "===== other-listeners: the REST API and the health check API close one connection each,"
    echo "===== and the UDP tracker answers one request, restart after 3 s"
    start_tracker $port other-listeners-run1.log || { setup_failed other-listeners; return; }
    get -H 'Connection: close' http://127.0.0.1:21280/api/health_check || { setup_failed other-listeners; return; }
    get -H 'Connection: close' http://127.0.0.1:21380/health_check || { setup_failed other-listeners; return; }
    say "send one UDP connect request to 127.0.0.1:26969"
    python3 -c '
import socket, struct
udp = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
udp.settimeout(3)
udp.sendto(struct.pack(">QII", 0x41727101980, 0, 12345), ("127.0.0.1", 26969))
action, transaction_id, _ = struct.unpack(">IIQ", udp.recv(64))
print("UDP connect response: action", action, "transaction id", transaction_id)
' || { setup_failed other-listeners; return; }
    show_sockets $port 21280 21380
    restart_after_3_seconds $port other-listeners $port 21280 21380
}

how_long() {
    local port=27085
    echo "===== how-long: the tracker closes one connection, then a start every 5 s until one works"
    start_tracker $port how-long-run1.log || { setup_failed how-long; return; }
    get -H 'Connection: close' "http://127.0.0.1:$port/health_check" || { setup_failed how-long; return; }
    show_sockets $port
    stop_tracker
    local stopped=$SECONDS
    for attempt in $(seq 1 30); do
        sleep 5
        if start_tracker $port "how-long-attempt-$attempt.log"; then
            echo "RESULT how-long: start $attempt worked, $((SECONDS - stopped)) s after the tracker stopped"
            show_sockets $port
            stop_tracker
            return
        fi
        show_log "how-long-attempt-$attempt.log" | jq -r 'select(.level == "ERROR") | .error' | grep -o 'could not bind.*'
    done
    echo "RESULT how-long: no start worked in 150 s"
}

for scenario in "$@"; do
    case "$scenario" in
        server-closes) server_closes ;;
        open-at-shutdown) open_at_shutdown ;;
        client-closes) client_closes ;;
        other-listeners) other_listeners ;;
        how-long) how_long ;;
        *) echo "unknown scenario: $scenario" ;;
    esac
done
