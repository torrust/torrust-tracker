#!/usr/bin/env bash
# Issue-local reproduction, not a maintained test.
# usage: unshare -rn v1-stuck-service.sh <tracker binary> <config template> <run dir> [port]   (own network namespace)
# port: the service to make silent. 17070, the HTTP tracker, when not given; 11212 is the REST API.
set -u
BIN=$1; RUN=$3; PORT=${4:-17070}; rm -rf "$RUN/db"; mkdir -p "$RUN/db"; ip link set lo up
sed "s#RUN_DIR#$RUN/db#" "$2" > "$RUN/effective.toml"
step(){ echo; echo "[$(date -u +%T.%3N)] $*"; }
hc(){ curl -s -m "$1" -w '\ncurl exit %{exitcode}, HTTP %{http_code}, %{time_total}s\n' http://127.0.0.1:11313/health_check; }
TORRUST_TRACKER_CONFIG_TOML_PATH="$RUN/effective.toml" "$BIN" > "$RUN/tracker.log" 2>&1 & P=$!
trap 'kill $P $N 2>/dev/null; nft delete table ip stuck 2>/dev/null; wait 2>/dev/null' EXIT; N=
for _ in $(seq 60); do curl -s -m1 -o /dev/null http://127.0.0.1:11313/health_check && break; sleep .25; done
step "control: every service answers"; hc 10
step "start a listener that accepts and never answers on 127.0.0.1:19999"
python3 -I -c '
import socket,time
s=socket.create_server(("127.0.0.1",19999)); keep=[]
while True: keep.append(s.accept())' & N=$!
sleep .5
step "send new connections for port $PORT to that listener"
nft -f - <<NFT || exit 1
table ip stuck { chain out { type nat hook output priority -100; tcp dport $PORT redirect to :19999; }; }
NFT
B=$(wc -l < "$RUN/tracker.log")
step "health check, client gives up after 30 s"; hc 30
step "tracker log lines written since the redirect"; tail -n +$((B+1)) "$RUN/tracker.log" | sed 's/\x1b\[[0-9;]*m//g'; echo "(end)"
conns(){ ss -tnpH state established | grep "pid=$P," | grep -c -E ":($PORT|19999)\s"; }
step "tracker connections to the stuck service still open"; conns
step "poll six times, each client gives up after 2 s"
for i in 1 2 3 4 5 6; do curl -s -m 2 -o /dev/null http://127.0.0.1:11313/health_check; echo "poll $i: curl exit $?"; done
step "tracker connections to the stuck service still open"; conns
sleep 10; step "the same, 10 s later"; conns
step "control: a refused connection instead"
nft flush table ip stuck; nft add rule ip stuck out tcp dport "$PORT" redirect to :19998
B=$(wc -l < "$RUN/tracker.log"); hc 10; tail -n +$((B+1)) "$RUN/tracker.log" | sed 's/\x1b\[[0-9;]*m//g'
