#!/usr/bin/env bash
# Disposable manual-verification script for issue #3326.
# Starts one tracker binary, records the key exchange group that `openssl s_client` negotiates with
# its HTTPS tracker for several client offers, sends one HTTPS announce, and stops the tracker.
#
# Usage: probe-tls-handshake.sh <tracker-binary> <config.toml> <ca-cert.pem> <https-port> <health-port>
# cspell:ignore ltnp
set -u

bin=$1
cfg=$2
cert=$3
https_port=$4
health_port=$5

stamp() { echo "$(date -u +%T.%3N), uptime $(cut -d' ' -f1 /proc/uptime) s"; }

echo "== $(basename "$bin") started $(stamp)"
"$bin" --config-toml-path "$cfg" 2>"$bin.log" &
pid=$!

# Stop and reap the tracker on every exit, also when a signal cancels the script. Bash runs a trap
# only after the current foreground command ends, so every network command below has a time limit:
# a cancellation waits for that limit at most.
cleanup() {
    kill "$pid" 2>/dev/null
    wait "$pid" 2>/dev/null
    echo "== stopped $(stamp)"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

echo "   pid $pid runs $(basename "$(readlink "/proc/$pid/exe")")"

ready=false
for _ in $(seq 1 50); do
    # When the tracker is gone, an answer on the port would come from another process.
    kill -0 "$pid" 2>/dev/null || break
    if curl -s --fail --max-time 2 -o /dev/null "http://127.0.0.1:$health_port/health_check" &&
        kill -0 "$pid" 2>/dev/null; then
        ready=true
        break
    fi
    sleep 0.2
done
if [ "$ready" != true ]; then
    echo "error: the tracker did not become ready; see $bin.log" >&2
    exit 1
fi
# The health check does not prove which process answered, so compare the listener with the tracker.
listener=$(ss -ltnpH "sport = :$https_port" | grep -o 'pid=[0-9]*')
echo "   listener on $https_port: $listener"
if [ "$listener" != "pid=$pid" ]; then
    echo "error: the tracker (pid $pid) is not the listener on port $https_port" >&2
    exit 1
fi

probe() { # label, groups (empty: the OpenSSL defaults), TLS version flag (default: -tls1_3)
    local label=$1 groups=$2 version=${3:--tls1_3}
    local args=(-connect "127.0.0.1:$https_port" -CAfile "$cert" "$version")
    if [ -n "$groups" ]; then
        args+=(-groups "$groups")
    fi
    echo "-- $label ($(stamp)): openssl s_client ${args[*]}"
    local output status errors reason
    errors=$(mktemp)
    output=$(timeout 10 openssl s_client "${args[@]}" -msg </dev/null 2>"$errors")
    status=$?
    if [ "$status" -ne 0 ] || ! grep -q '^>>>.*ClientHello' <<<"$output"; then
        reason="openssl exit code $status"
        if [ "$status" -eq 124 ]; then
            reason="the 10 s time limit ran out"
        elif [ "$status" -eq 127 ]; then
            reason="openssl or timeout was not found"
        fi
        echo "error: probe '$label' failed ($reason)" >&2
        tail -n 5 "$errors" >&2
        rm -f "$errors"
        exit 1
    fi
    rm -f "$errors"
    echo "$output" | grep -E 'Negotiated TLS1.3 group|Temp Key|^New, |^Verify return code' | sort -u
    # A second ClientHello means that the server answered the first with a HelloRetryRequest.
    echo "ClientHello messages sent: $(echo "$output" | grep -c '^>>>.*ClientHello')"
}

probe "P1 classical first, hybrid offered" "X25519:X25519MLKEM768"
probe "P2 classical only" "X25519"
probe "P3 OpenSSL defaults" ""
probe "P5 no hybrid, secp384r1 last" "X25519:P-256:P-384"
probe "P6 no hybrid, secp384r1 last, TLS 1.2" "X25519:P-256:P-384" -tls1_2
probe "P7 no hybrid, no secp384r1" "X25519:P-256"

echo "-- P4 announce ($(stamp)): curl --cacert <ca-cert> https://127.0.0.1:$https_port/announce?..."
curl -sS --fail-with-body --max-time 10 --cacert "$cert" -w '\nhttp_code=%{http_code}\n' \
    "https://127.0.0.1:$https_port/announce?info_hash=%9c%38%42%22%13%e3%0b%ff%21%2b%30%c3%60%d2%6f%9a%02%13%64%22&peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&event=started&compact=1" | cat -v
status=${PIPESTATUS[0]}
if [ "$status" -ne 0 ]; then
    echo "error: the announce failed (curl exit code $status)" >&2
    exit 1
fi
