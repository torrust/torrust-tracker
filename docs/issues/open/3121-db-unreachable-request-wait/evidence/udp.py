#!/usr/bin/env python3
# cspell:ignore QQQII urandom
"""Minimal BEP 15 client: connect, then announce or scrape. Prints timings and the reply."""
import socket, struct, sys, time, os
host, port, action, ih_hex = sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4]
event = int(sys.argv[5]) if len(sys.argv) > 5 else 0
wait = float(sys.argv[6]) if len(sys.argv) > 6 else 120
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(wait)
t0 = time.time()
tid = 0x1234
s.sendto(struct.pack(">QII", 0x41727101980, 0, tid), (host, port))
d, _ = s.recvfrom(2048); a, t, cid = struct.unpack(">IIQ", d[:16])
t1 = time.time(); print(f"connect: {t1-t0:.3f}s action={a}")
ih = bytes.fromhex(ih_hex)
if action == "announce":
    pkt = struct.pack(">QII20s20sQQQIIIiH", cid, 1, tid, ih, b"-qB0000-" + os.urandom(12), 0, 0, 0, event, 0, 0, -1, 51413)
else:
    pkt = struct.pack(">QII20s", cid, 2, tid, ih)
s.sendto(pkt, (host, port))
try:
    d, _ = s.recvfrom(4096)
    a = struct.unpack(">I", d[:4])[0]
    t2 = time.time()
    print(f"{action}: {t2-t1:.3f}s action={a} " + (("error=" + d[8:].decode(errors='replace')) if a == 3 else f"ok len={len(d)}"))
except socket.timeout:
    print(f"{action}: NO REPLY after {time.time()-t1:.3f}s")
