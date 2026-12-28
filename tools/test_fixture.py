import json
import time
import unittest
from http.client import HTTPConnection
from threading import Thread
from urllib.parse import quote

from controller_fixture import Fixture, ROUTER


class FixtureTests(unittest.TestCase):
    def setUp(self):
        self.server = Fixture()
        self.addCleanup(self.server.server_close)
        worker = Thread(target=self.server.serve_forever, args=(0.01,), daemon=True)
        worker.start()
        self.addCleanup(worker.join)
        self.addCleanup(self.server.shutdown)

    def request(self, path, status=200, auth=None, body=None):
        headers = {} if auth is None else {"Authorization": "Bearer " + auth}
        client = HTTPConnection(*self.server.server_address, timeout=3)
        try:
            client.request("GET" if body is None else "PUT", path, body, headers)
            response = client.getresponse()
            self.assertEqual(response.status, status)
            if status == 200:
                return json.loads(response.read())
        finally:
            client.close()

    def test_adapter(self):
        self.assertEqual(self.server.server_address[0], "127.0.0.1")
        auth = self.server.router_key
        self.assertRegex(auth, r"^[0-9a-f]{64}$")
        self.request(ROUTER, 403)
        self.request(ROUTER, 403, "invalid")
        self.request(ROUTER + "?targets", 404, auth)
        self.assertEqual(self.request(ROUTER + "?internet", auth=auth), {"internet": "unknown"})
        first = self.request(ROUTER, auth=auth)
        time.sleep(0.03)
        last = self.request(ROUTER, auth=auth)
        self.assertTrue(last["basic"])
        self.assertGreater(last["time"], first["time"])
        self.assertGreater(last["cpu"][0], first["cpu"][0])
        for port in ("eth1", "lan1"):
            for i in (0, 1):
                self.assertGreater(last["interfaces"][port][i], first["interfaces"][port][i])

    def test_controller(self):
        selector = "Мой выбор"
        group = self.request("/proxies")["proxies"][selector]
        self.assertEqual(group["now"], "Баланс")
        target = group["all"][1]
        self.request("/proxies/" + quote(selector), 204, body=json.dumps({"name": target}))
        self.assertEqual(self.request("/proxies")["proxies"][selector]["now"], target)

    def test_partial_v2(self):
        self.server.extended = True
        auth = self.server.router_key
        snapshot = self.request(ROUTER, auth=auth)
        self.assertEqual(snapshot["version"], 2)
        self.assertFalse(snapshot["capabilities"]["tcp"])
        self.assertTrue(snapshot["sites"])
        self.assertEqual(self.request(ROUTER+"?internet",auth=auth)["internet"], "up")
