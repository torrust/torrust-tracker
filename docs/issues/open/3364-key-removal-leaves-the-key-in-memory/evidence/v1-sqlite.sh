#!/usr/bin/env bash
# Issue-local reproduction, not a maintained test.
# usage: v1-sqlite.sh <tracker binary> <config template> <run dir>
set -u
BIN=$1; RUN=$3; rm -rf "$RUN/db" "$RUN"/unlock*; mkdir -p "$RUN/db"
sed "s#RUN_DIR#$RUN/db#" "$2" > "$RUN/effective.toml"
DB="$RUN/db/sqlite3.db"; API=http://127.0.0.1:11212/api/v1; T='token=MyAccessToken'
IH='%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0'
Q="info_hash=$IH&peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&event=started&compact=1"
step(){ echo; echo "[$(date -u +%T.%3N)] $*"; }
ann(){ curl -s -m 10 "http://127.0.0.1:17070/announce/$1?$Q" | tr -c '[:print:]' '.'; echo; }
TORRUST_TRACKER_CONFIG_TOML_PATH="$RUN/effective.toml" "$BIN" > "$RUN/tracker.log" 2>&1 & P=$!
L=
trap '[ -n "$L" ] && kill "$L" 2>/dev/null; kill "$P" 2>/dev/null; wait 2>/dev/null; rm -f "$RUN"/unlock*' EXIT
for _ in $(seq 60); do curl -s -m1 -o /dev/null http://127.0.0.1:11313/health_check && break; sleep .25; done
mk(){ curl -s -X POST -H 'Content-Type: application/json' -d '{"key":null,"seconds_valid":7200}' "$API/keys?$T" | python3 -c 'import json,sys;print(json.load(sys.stdin)["key"])'; }
del(){ curl -s -m 60 -w '\nHTTP %{http_code} in %{time_total}s\n' -X DELETE "$API/key/$1?$T"; }

echo "##### control: normal removal"
K=$(mk); step "announce with a new key"; ann "$K"; step "DELETE the key"; del "$K"; step "announce again"; ann "$K"

echo; echo "##### case A: the row is gone from the database"
K=$(mk); step "announce with a new key"; ann "$K"
step "delete the row outside the tracker"; sqlite3 "$DB" "DELETE FROM keys WHERE key='$K'; SELECT 'rows left for the key: '||count(*) FROM keys WHERE key='$K';"
step "DELETE the key"; del "$K"; step "announce again"; ann "$K"; step "DELETE the key again"; del "$K"; step "announce again"; ann "$K"
step "reload the keys"; curl -s "$API/keys/reload?$T"; echo; step "announce after the reload"; ann "$K"

echo; echo "##### case B: the database cannot be written"
K=$(mk); step "announce with a new key"; ann "$K"
step "take a write lock on the database"
python3 -I - "$DB" "$RUN/unlock" <<'P' &
import os,sqlite3,sys,time
c=sqlite3.connect(sys.argv[1],isolation_level=None); c.execute("BEGIN IMMEDIATE"); open(sys.argv[2]+".held","w").close()
while not os.path.exists(sys.argv[2]): time.sleep(.05)
c.execute("ROLLBACK")
P
L=$!; for _ in $(seq 100); do [ -e "$RUN/unlock.held" ] && break; sleep .05; done
[ -e "$RUN/unlock.held" ] || { echo "the write lock was not taken"; exit 1; }; echo "lock held"
step "DELETE the key"; del "$K"; step "release the lock"; touch "$RUN/unlock"; wait "$L"; L=; rm -f "$RUN"/unlock*
step "announce again"; ann "$K"
step "row still in the database"; sqlite3 "$DB" "SELECT count(*) FROM keys WHERE key='$K';"
