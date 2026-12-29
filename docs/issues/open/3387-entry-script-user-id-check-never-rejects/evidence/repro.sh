#!/bin/bash
# usage: repro.sh <case-name> <docker run extra args...>
IMG=torrust-tracker-3125:before
name="uidbug-$1"; shift
out=ev/$name
mkdir -p ev || exit 1
docker rm -fv "$name" >/dev/null 2>&1
echo "\$ docker run -d --name $name $* $IMG" > "$out".txt
docker run -d --name "$name" "$@" "$IMG" >/dev/null
sleep 6
{
echo "--- state"; docker inspect "$name" --format 'status={{.State.Status}} exit_code={{.State.ExitCode}}'
echo "--- stdout (first 12 lines)"; docker logs "$name" 2>/dev/null | head -12 | cut -c1-220
echo "--- stderr (first 40 lines)"; docker logs "$name" 2>&1 >/dev/null | grep -v -E "^\+ (clean|to_lc|echo|tr|cmp_lc) " | head -14 | cut -c1-220
if [ "$(docker inspect "$name" --format '{{.State.Running}}')" = true ]; then
echo "--- /proc/1/status"; docker exec "$name" /busybox/grep -E '^(Name|Uid|Gid|Groups):' /proc/1/status
echo "--- ps"; docker exec "$name" /busybox/ps -o pid,user,group,comm
echo "--- /etc/passwd torrust"; docker exec "$name" /busybox/grep torrust /etc/passwd
echo "--- ownership"; docker exec "$name" /busybox/ls -ldn /var/lib/torrust /etc/torrust/tracker/tracker.toml
fi
} >> "$out".txt 2>&1
docker rm -fv "$name" >/dev/null 2>&1
cat "$out".txt
