"""Answers every announce with one fixed bencoded reply. Usage: fake_tracker.py PORT REPLY"""
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer
port, reply = int(sys.argv[1]), sys.argv[2].encode()
class H(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200); self.send_header("Content-Length", str(len(reply))); self.end_headers(); self.wfile.write(reply)
    def log_message(self, *a): pass
HTTPServer(("127.0.0.1", port), H).serve_forever()
