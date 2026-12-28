"""Loopback-only Mihomo controller and basic OpenWrt adapter."""
import json
import sys
import math
import secrets
import time
from datetime import datetime, timezone, timedelta
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from urllib.parse import unquote

ROUTER = "/cgi-bin/pulse-monitor"


class Fixture(HTTPServer):
    def __init__(self, extended=False):
        self.extended = extended
        sample = Path(__file__).resolve().parents[1] / "fixtures/proxies.json"
        self.nodes = json.loads(sample.read_text(encoding="utf-8"))["proxies"]
        mode = self.nodes.pop("Mode")
        auto = self.nodes.pop("Auto")
        auto["type"] = "URLTest"
        mode.update(type="Selector", now="Баланс", all=["Баланс"] + auto["all"])
        self.nodes.update({"Баланс": auto, "Мой выбор": mode})
        self.router_key = secrets.token_hex(32)
        self.started = time.monotonic()
        super().__init__(("127.0.0.1", 0), Handler)

    def snapshot(self):
        # Integrate positive rates so cumulative counters never run backwards.
        t = time.monotonic() - self.started
        down = int(2_000_000 * (t + 4 * math.sin(t / 6)))
        up = int(250_000 * (t + 3 * math.sin(t / 4)))
        result = {
            "version": 1, "basic": True, "time": t,
            "cpu": [int(400 * t), int(300 * t + 400 * math.sin(t / 5))],
            "ram": [262144, 98304], "disk": [98304, 51200],
            "cpu_temp": int(53000 + 2000 * math.sin(t / 15)),
            "interfaces": {"eth1": [down, up, 1000], "lan1": [up, down, 1000]},
        }


        if self.extended:
            now = int(time.time())
            sample = Path(__file__).resolve().parents[1] / "fixtures/snapshot.json"
            extra = json.loads(sample.read_text(encoding="utf-8"))
            result.update(version=2, basic=False, checked=now, internet="up",
                          failopen="normal", backup=now-3000, pc_backup=now-2900,
                          capabilities=dict(site=False, tcp=False, stability=False,
                                            internet=True, failopen=True))
            for field in ("sites", "events", "subscription"):
                result[field] = extra[field]
            for row in result["sites"]:
                row["checked"] = now
            for row in result["events"]:
                row["time"] += now - extra["checked"]
            for field in ("checked", "updated", "expire"):
                result["subscription"][field] += now - extra["checked"]
        return result


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def send_json(self, payload):
        body = json.dumps(payload).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path.partition("?")[0] == ROUTER:
            actual = self.headers.get("Authorization", "").encode()
            expected = ("Bearer " + self.server.router_key).encode()
            if not secrets.compare_digest(actual, expected):
                return self.send_error(403)
            if self.path == ROUTER:
                return self.send_json(self.server.snapshot())
            if self.path == ROUTER + "?internet":
                return self.send_json({"internet": "up" if self.server.extended else "unknown"})
            return self.send_error(404)
        if self.path != "/proxies":
            return self.send_error(404)
        now = datetime.now(timezone.utc).isoformat()
        for node in self.server.nodes.values():
            samples = node.get("history", [])
            if self.server.extended and len(samples) == 1:
                samples[:0] = [samples[0].copy() for _ in range(4)]
            for index, sample in enumerate(reversed(samples)):
                sample["time"] = (datetime.fromisoformat(now) - timedelta(seconds=180 * index)).isoformat()
        self.send_json({"proxies": self.server.nodes})

    def do_PUT(self):
        if not self.path.startswith("/proxies/"):
            return self.send_error(405)
        group = self.server.nodes.get(unquote(self.path.removeprefix("/proxies/")), {})
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if group.get("type") != "Selector" or not 0 < size < 4096:
                return self.send_error(400)
            selection = json.loads(self.rfile.read(size))["name"]
        except (ValueError, KeyError, TypeError):
            return self.send_error(400)
        if selection not in group["all"]:
            return self.send_error(400)
        group["now"] = selection
        print("PUT", flush=True)
        self.send_response(204)
        self.end_headers()


if __name__ == "__main__":
    with Fixture(extended="--extended" in sys.argv) as server:
        print("http://127.0.0.1:" + str(server.server_port), flush=True)
        print("Mihomo: no key. OpenWrt: WAN eth1, LAN lan1, TCP off.")
        print("OpenWrt key:", server.router_key, flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
