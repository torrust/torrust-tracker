#!/usr/bin/env bash
# Disposable manual-verification script for issue #3326.
# Starts one tracker binary, records the key exchange group that `openssl s_client` negotiates with
# its HTTPS tracker for three client offers, sends one HTTPS announce, and stops the tracker.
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
echo "   pid $pid runs $(basename "$(readlink "/proc/$pid/exe")")"

for _ in $(seq 1 50); do
    curl -s -o /dev/null "http://127.0.0.1:$health_port/health_check" && break
    sleep 0.2
done
echo "   listener on $https_port: $(ss -ltnpH "sport = :$https_port" | grep -o 'pid=[0-9]*')"

probe() { # label, groups (empty: the OpenSSL defaults)
    local label=$1 groups=$2
    local args=(-connect "127.0.0.1:$https_port" -CAfile "$cert" -tls1_3)
    if [ -n "$groups" ]; then
        args+=(-groups "$groups")
    fi
    echo "-- $label ($(stamp)): openssl s_client ${args[*]}"
    openssl s_client "${args[@]}" </dev/null 2>/dev/null |
        grep -E 'Negotiated TLS1.3 group|Temp Key|^New, |^Verify return code' | sort -u
}

probe "P1 classical first, hybrid offered" "X25519:X25519MLKEM768"
probe "P2 classical only" "X25519"
probe "P3 OpenSSL defaults" ""

echo "-- P4 announce ($(stamp)): curl --cacert <ca-cert> https://127.0.0.1:$https_port/announce?..."
curl -s --cacert "$cert" -w '\nhttp_code=%{http_code}\n' \
    "https://127.0.0.1:$https_port/announce?info_hash=%9c%38%42%22%13%e3%0b%ff%21%2b%30%c3%60%d2%6f%9a%02%13%64%22&peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&event=started&compact=1" | cat -v

kill "$pid"
wait "$pid" 2>/dev/null
echo "== stopped $(stamp)"
