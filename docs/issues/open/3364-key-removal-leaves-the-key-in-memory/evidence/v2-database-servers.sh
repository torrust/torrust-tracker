#!/usr/bin/env bash
# Issue-local reproduction, not a maintained test. Needs Docker and the two images.
# usage: v2-database-servers.sh <postgresql|mysql> <tracker binary> <config template> <run dir>
set -u
D=$1; BIN=$2; RUN=$4/$D; mkdir -p "$RUN"; C=tracker-key-removal-$D-$$
if [ "$D" = postgresql ]; then DBP=15432; O=200; IMG=postgres:16; IP=5432; U=postgres; ENVS=(-e POSTGRES_PASSWORD=test -e POSTGRES_DB=tracker)
else DBP=13306; O=100; IMG=mysql:8.0; IP=3306; U=root; ENVS=(-e MYSQL_ROOT_PASSWORD=test -e MYSQL_DATABASE=tracker); fi
H=$((17070+O)); A=$((11212+O)); K8=$((11313+O))
sql(){ if [ "$D" = postgresql ]; then docker exec "$C" psql -h 127.0.0.1 -U postgres -d tracker -tAc "$1"; else docker exec -e MYSQL_PWD=test "$C" mysql -h127.0.0.1 -uroot tracker -N -e "$1"; fi; }
step(){ echo; echo "[$(date -u +%T.%3N)] $*"; }
P=; trap '[ -n "$P" ] && kill $P 2>/dev/null; docker rm -f -v "$C" >/dev/null 2>&1; wait 2>/dev/null' EXIT
docker run -d --rm --pull never --name "$C" -p 127.0.0.1:$DBP:$IP "${ENVS[@]}" $IMG >/dev/null || exit 1
for _ in $(seq 120); do sql 'SELECT 1' >/dev/null 2>&1 && break; sleep .5; done
python3 -I - "$3" "$RUN/effective.toml" "$D" "$DBP" "$U" "$H" "$A" "$K8" <<'PY'
import re,sys
src,dst,d,p,u,h,a,k=sys.argv[1:]
t=open(src).read()
t=re.sub(r'driver = "sqlite3"\npath = .*',f'driver = "{d}"\nhost = "127.0.0.1"\nport = {p}\nuser = "{u}"\npassword = "test"\ndatabase = "tracker"',t)
t=t.replace("17070",h).replace("11212",a).replace("11313",k); open(dst,"w").write(t)
PY
TORRUST_TRACKER_CONFIG_TOML_PATH="$RUN/effective.toml" "$BIN" > "$RUN/tracker.log" 2>&1 & P=$!
for _ in $(seq 60); do curl -s -m1 -o /dev/null http://127.0.0.1:$K8/health_check && break; sleep .25; done
API=http://127.0.0.1:$A/api/v1; T='token=MyAccessToken'
Q='info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&event=started&compact=1'
ann(){ curl -s -m 10 "http://127.0.0.1:$H/announce/$1?$Q" | tr -c '[:print:]' '.'; echo; }
del(){ curl -s -m 30 -w '\nHTTP %{http_code} in %{time_total}s\n' -X DELETE "$API/key/$1?$T"; }
KEY=$(curl -s -X POST -H 'Content-Type: application/json' -d '{"key":null,"seconds_valid":7200}' "$API/keys?$T" | python3 -c 'import json,sys;print(json.load(sys.stdin)["key"])')
echo "##### $D ($IMG)"
step "announce with a new key"; ann "$KEY"
step "another session locks the row of the key for 8 s"
if [ "$D" = postgresql ]; then sql "BEGIN; SELECT 1 FROM keys WHERE key='$KEY' FOR UPDATE; SELECT pg_sleep(8); COMMIT;" >/dev/null & else sql "BEGIN; SELECT 1 FROM \`keys\` WHERE \`key\`='$KEY' FOR UPDATE; SELECT SLEEP(8); COMMIT;" >/dev/null & fi
L=$!
# Another session asks for the same row without waiting: only a lock error proves that the lock is held.
if [ "$D" = postgresql ]; then PROBE="SELECT 1 FROM keys WHERE key='$KEY' FOR UPDATE NOWAIT"; else PROBE="SELECT 1 FROM \`keys\` WHERE \`key\`='$KEY' FOR UPDATE NOWAIT"; fi
HELD=; for _ in $(seq 20); do HELD=$(sql "$PROBE" 2>&1 | grep -oE 'could not obtain lock on row|NOWAIT is set') && break; sleep .1; done
[ -n "$HELD" ] || { echo "the row lock was not taken"; exit 1; }; echo "lock held: $HELD"
step "DELETE the key"; del "$KEY"
step "wait for the lock to end"; wait "$L" || { echo "the lock session failed"; exit 1; }; sleep 1; echo "lock released"
step "rows left for the key"; if [ "$D" = postgresql ]; then sql "SELECT count(*) FROM keys WHERE key='$KEY'"; else sql "SELECT count(*) FROM \`keys\` WHERE \`key\`='$KEY'"; fi
step "announce again"; ann "$KEY"
step "DELETE the key again"; del "$KEY"
step "announce again"; ann "$KEY"
