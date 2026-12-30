import socket, struct, sys, time
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(3)
addr = ("127.0.0.1", 26969)
def rx():
    try:
        d,_ = s.recvfrom(2048); return d
    except Exception as e: return b""
def show(name, d):
    if len(d) >= 8:
        act, tx = struct.unpack(">ii", d[:8]); print(name, "action", act, "tx", tx, d[8:].decode("latin1") if act == 3 else f"({len(d)} bytes)")
    else: print(name, "no reply", d)
def announce(conn, tx, ih, event=0, port=6881):
    # cspell:disable-next-line (a struct format string; this comment was added after the run)
    return struct.pack(">qii", conn, 1, tx) + ih + b"-qB4650-012345678901" + struct.pack(">qqqiiiih", 0, 0, 0, event, 0, 0, -1, port)
# 1 invalid action
s.sendto(struct.pack(">qii", 0x41727101980, 9, 1001), addr); show("invalid_action", rx())
# 2 announce with zero connection id
s.sendto(announce(0, 1002, b"\x11"*20), addr); show("zero_conn_id", rx())
# 3 connect then announce a torrent that is not whitelisted
s.sendto(struct.pack(">qii", 0x41727101980, 0, 1003), addr); d = rx(); conn = struct.unpack(">q", d[8:16])[0]; print("connect ok", len(d))
s.sendto(announce(conn, 1004, b"\x22"*20), addr); show("not_whitelisted", rx())
# 4 invalid announce event (9) with a valid connection id
s.sendto(announce(conn, 1005, b"\x33"*20, event=9), addr); show("invalid_event", rx())
