"""Tests for the local NAS DP endpoint: registry semantics, the gateway
running on it end to end, the walker sync client, and the site relay's
journal/retry contract.

Run from the repository root:
    python3 -m unittest ecc2k130/runner/local/test_local.py -v
"""

from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import sys
import tempfile
import threading
import time
import unittest
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = Path(__file__).resolve().parent
PUBLIC = HERE.parent / "public"
for p in (str(PUBLIC), str(HERE)):
    if p not in sys.path:
        sys.path.insert(0, p)

from local_registry import LocalRegistry, RegistryError  # noqa: E402
from server import Gateway  # noqa: E402

JOIN_TOKEN = "test-join-token-0123456789abcdef"
RUN_START = 40130


def dp_record(run_id: int, index: int) -> bytes:
    """A structurally valid DP32 record: seed in the run's namespace, and an
    orbit key with an even Hamming weight at most 32 (the canonical key has
    even weight — an odd-weight x is rejected by the gateway)."""
    seed = (run_id << 48) | (index << 16) | 0
    x = 0b11 << (2 * index)  # two bits set: even weight, well under 2^131
    return struct.pack("<Q", seed) + x.to_bytes(24, "little")


def checkpoint_blob(run_id: int, threads: int = 256, batch: int = 16) -> bytes:
    field_words = ((threads + 255) // 256) * batch * 1088
    head = struct.pack("<8s6IQ", b"ECC2K130", 0x100, 131, threads, batch, 1,
                       run_id, 12345)
    head += struct.pack("<iIQ", 32, field_words, 4294967296)
    head += b"\x00" * (104 - len(head))
    payload = bytes(2 * field_words * 4 + threads * batch * 20)
    return head + payload


class TempCase(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="ecc2k130-local-test-"))
        self.nas = self.tmp / "nas"
        self.state = self.tmp / "state"

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)


class TestLocalRegistry(TempCase):
    def test_reserve_is_exclusive_and_idempotent(self):
        reg = LocalRegistry(self.nas, "test-stream-1")
        self.assertTrue(reg.reserve(RUN_START))
        self.assertFalse(reg.reserve(RUN_START))  # already reserved
        self.assertTrue(reg.reserve(RUN_START + 1))
        self.assertTrue((self.nas / "reservations" / f"run-{RUN_START:05d}.json").exists())

    def test_archive_is_write_once_and_digest_verified(self):
        reg = LocalRegistry(self.nas, "test-stream-1")
        data = dp_record(RUN_START, 0) * 4
        digest = hashlib.sha256(data).hexdigest()
        key = reg.archive_batch(RUN_START, 0, data)
        self.assertIn(digest, key)
        # Same bytes again: idempotent success.
        self.assertEqual(reg.archive_batch(RUN_START, 0, data), key)
        # A tampered file under the same identity: refused, not overwritten.
        path = self.nas / "archive" / "runs" / f"{RUN_START:05d}" / "batches" / \
            f"0000000000000000-{digest}.bin"
        os.chmod(path, 0o600)  # the archive is read-only; simulate an editor
        path.write_bytes(b"tampered")
        with self.assertRaises(RegistryError):
            reg.archive_batch(RUN_START, 0, data)
        self.assertEqual(path.read_bytes(), b"tampered")
        path.write_bytes(data)
        os.chmod(path, 0o400)
        self.assertEqual(reg.fetch_batch(RUN_START, 0, digest, len(data)), data)
        with self.assertRaises(RegistryError):
            reg.fetch_batch(RUN_START, 0, digest, len(data) - 1)

    def test_ready_requires_config(self):
        reg = LocalRegistry(self.nas, "test-stream-1")
        reg.ready()
        (self.nas / "config.json").write_text('{"version": 1, "state": "paused"}')
        with self.assertRaises(RegistryError):
            reg.ready()


class GatewayCase(TempCase):
    """The real gateway, on the real registry, over loopback HTTP."""

    server: Gateway
    base: str

    def setUp(self):
        super().setUp()
        self.registry = LocalRegistry(self.nas, "test-stream-1")
        self.server = Gateway(("127.0.0.1", 0), self.state, RUN_START,
                              RUN_START + 9, JOIN_TOKEN, self.registry)
        self.base = "http://127.0.0.1:%d" % self.server.server_address[1]
        threading.Thread(target=self.server.serve_forever, kwargs={"poll_interval": 0.05},
                         daemon=True).start()
        time.sleep(0.2)

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        super().tearDown()

    def request(self, method: str, path: str, data: bytes | None = None,
                headers: dict | None = None):
        req = urllib.request.Request(self.base + path, data=data, method=method,
                                     headers=headers or {})
        try:
            with urllib.request.urlopen(req, timeout=10) as response:
                return response.status, json.loads(response.read() or b"null")
        except urllib.error.HTTPError as exc:
            return exc.code, json.loads(exc.read() or b"null")

    def test_config_and_health(self):
        status, body = self.request("GET", "/v1/config")
        self.assertEqual(status, 200)
        self.assertEqual(body["campaign"], "ecc2k-130")
        self.assertEqual(body["record_bytes"], 32)
        status, body = self.request("GET", "/health")
        self.assertEqual(status, 200)
        self.assertTrue(body["ok"])

    def test_register_assigns_the_start_id_and_uploads_archive_to_nas(self):
        status, body = self.request("POST", "/v1/register", b"",
                                    {"X-Join-Token": JOIN_TOKEN})
        self.assertEqual(status, 201)
        self.assertEqual(body["run_id"], RUN_START)
        token = body["token"]
        run = RUN_START

        records = b"".join(dp_record(run, i) for i in range(3))
        status, body = self.request(
            "POST", f"/v1/runs/{run}/dps?offset=0", records,
            {"Authorization": "Bearer " + token})
        self.assertEqual(status, 201)
        self.assertEqual(body["records"], 3)
        self.assertEqual(body["cursor"], len(records))

        digest = hashlib.sha256(records).hexdigest()
        archived = self.nas / "archive" / "runs" / f"{run:05d}" / "batches" / f"0000000000000000-{digest}.bin"
        self.assertEqual(archived.read_bytes(), records)

        # Exact retry is a duplicate ack, not a new batch.
        status, body = self.request(
            "POST", f"/v1/runs/{run}/dps?offset=0", records,
            {"Authorization": "Bearer " + token})
        self.assertEqual(status, 200)
        self.assertTrue(body["duplicate"])

        # A record from another run's namespace is rejected.
        bad = dp_record(run + 1, 0)
        status, body = self.request(
            "POST", f"/v1/runs/{run}/dps?offset={len(records)}", bad,
            {"Authorization": "Bearer " + token})
        self.assertEqual(status, 400)

    def test_retry_after_lost_ack_accepts_a_grown_batch(self):
        """The 2026-12-13 stall: the gateway accepted a batch, its
        acknowledgement timed out, and the client's retry at the same offset
        carried the acknowledged bytes plus everything written since. That
        longer body was a permanent 409, so no later batch could land."""
        status, body = self.request("POST", "/v1/register", b"",
                                    {"X-Join-Token": JOIN_TOKEN})
        self.assertEqual(status, 201)
        run, token = body["run_id"], body["token"]
        auth = {"Authorization": "Bearer " + token}

        first = b"".join(dp_record(run, i) for i in range(3))
        status, body = self.request("POST", f"/v1/runs/{run}/dps?offset=0",
                                    first, auth)
        self.assertEqual(status, 201)
        self.assertEqual(body["cursor"], len(first))

        grown = first + dp_record(run, 3)
        status, body = self.request("POST", f"/v1/runs/{run}/dps?offset=0",
                                    grown, auth)
        self.assertEqual(status, 201)
        self.assertEqual(body["records"], 1)
        self.assertEqual(body["cursor"], len(grown))
        suffix = dp_record(run, 3)
        digest = hashlib.sha256(suffix).hexdigest()
        archived = (self.nas / "archive" / "runs" / f"{run:05d}" / "batches"
                    / f"{len(first):016d}-{digest}.bin")
        self.assertEqual(archived.read_bytes(), suffix)

        # Repeating the grown body is now an exact duplicate.
        status, body = self.request("POST", f"/v1/runs/{run}/dps?offset=0",
                                    grown, auth)
        self.assertEqual(status, 200)
        self.assertTrue(body["duplicate"])
        self.assertEqual(body["cursor"], len(grown))

        # The next record lands at the server cursor.
        status, body = self.request("POST", f"/v1/runs/{run}/dps?offset={len(grown)}",
                                    dp_record(run, 4), auth)
        self.assertEqual(status, 201)
        self.assertEqual(body["cursor"], len(grown) + 32)

        # A body that does not extend the acknowledged bytes is still refused.
        conflict = dp_record(run, 9) + dp_record(run, 10)
        status, body = self.request("POST", f"/v1/runs/{run}/dps?offset=0",
                                    conflict, auth)
        self.assertEqual(status, 409)

    def test_checkpoint_round_trip(self):
        status, body = self.request("POST", "/v1/register", b"",
                                    {"X-Join-Token": JOIN_TOKEN})
        run, token = body["run_id"], body["token"]
        blob = checkpoint_blob(run)
        status, body = self.request(
            "POST", f"/v1/runs/{run}/checkpoint?offset=0", blob,
            {"Authorization": "Bearer " + token})
        self.assertEqual(status, 201)
        self.assertEqual(body["iterations"], 12345)
        req = urllib.request.Request(self.base + f"/v1/runs/{run}/checkpoint",
                                     headers={"Authorization": "Bearer " + token})
        with urllib.request.urlopen(req, timeout=10) as response:
            self.assertEqual(response.read(), blob)


class TestSyncClient(TempCase):
    def test_register_first_adopts_existing_walk_data(self):
        from client import API, upload_dps
        from sync_run import register_first

        registry = LocalRegistry(self.nas, "test-stream-1")
        server = Gateway(("127.0.0.1", 0), self.state, RUN_START, RUN_START + 9,
                         JOIN_TOKEN, registry)
        base = "http://127.0.0.1:%d" % server.server_address[1]
        threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.05},
                         daemon=True).start()
        try:
            walker = self.tmp / "walk"
            walker.mkdir()
            records = b"".join(dp_record(RUN_START, i) for i in range(5))
            (walker / "dps.bin").write_bytes(records)
            api = API(base, JOIN_TOKEN)
            state = register_first(api, walker)
            self.assertEqual(state["run_id"], RUN_START)
            state["token"] = api.token = state["token"]
            # The client's own reconciliation accepts the pre-existing corpus.
            from client import ensure_identity
            state = ensure_identity(api, walker)
            uploaded = upload_dps(api, walker, state)
            self.assertEqual(uploaded, len(records))
            self.assertEqual(state["remote_cursor"], len(records))
        finally:
            server.shutdown()
            server.server_close()

    def test_run_id_mismatch_aborts(self):
        from client import API
        from sync_run import register_first

        registry = LocalRegistry(self.nas, "test-stream-1")
        server = Gateway(("127.0.0.1", 0), self.state, RUN_START, RUN_START + 9,
                         JOIN_TOKEN, registry)
        base = "http://127.0.0.1:%d" % server.server_address[1]
        threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.05},
                         daemon=True).start()
        try:
            api = API(base, JOIN_TOKEN)
            os.environ["ECC_EXPECT_RUN_ID"] = "9999"
            try:
                with self.assertRaises(RuntimeError):
                    register_first(api, self.tmp)
            finally:
                del os.environ["ECC_EXPECT_RUN_ID"]
        finally:
            server.shutdown()
            server.server_close()

    def test_establish_identity_retries_until_endpoint_is_up(self):
        import urllib.error

        import sync_run
        from client import API

        registry = LocalRegistry(self.nas, "test-stream-1")
        server = Gateway(("127.0.0.1", 0), self.state, RUN_START, RUN_START + 9,
                         JOIN_TOKEN, registry)
        base = "http://127.0.0.1:%d" % server.server_address[1]
        threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.05},
                         daemon=True).start()
        walker = self.tmp / "walk2"
        walker.mkdir()
        api = API(base, JOIN_TOKEN)
        real_register = sync_run.register_first
        attempts = {"n": 0}

        def flaky_register(a, r):
            attempts["n"] += 1
            if attempts["n"] <= 2:
                raise urllib.error.URLError("connection refused")
            return real_register(a, r)

        sync_run.register_first = flaky_register
        try:
            state = sync_run.establish_identity(api, walker, retry_sleep=0)
            self.assertEqual(state["run_id"], RUN_START)
            self.assertEqual(attempts["n"], 3)
        finally:
            sync_run.register_first = real_register
            server.shutdown()
            server.server_close()


class MockSite(BaseHTTPRequestHandler):
    """Minimal ecc-challenges.com v1 stand-in for the relay tests."""

    runs: dict = {}
    uploaded: list = []
    fail_first_dps = False
    dps_attempts = 0

    def log_message(self, fmt, *args):
        pass

    def do_GET(self):
        if self.path.startswith("/v1/runs/"):
            run_id = int(self.path.split("/")[3].split("?")[0])
            run = self.runs.get(run_id)
            if run is None:
                return self._send(404, {"error": "run or key is unavailable"})
            return self._send(200, {"run_id": run_id, "cursor": run["cursor"],
                                    "dp_weight": 32})
        return self._send(404, {"error": "unknown endpoint"})

    def do_POST(self):
        length = int(self.headers.get("Content-Length", 0))
        data = self.rfile.read(length)
        if self.path == "/v1/heartbeat":
            return self._send(204, None)
        parts = self.path.split("?")[0].split("/")
        if len(parts) >= 5 and parts[2] == "runs" and parts[4] == "dps":
            run_id = int(parts[3])
            offset = int(self.path.split("offset=")[1])
            type(self).dps_attempts += 1
            if type(self).fail_first_dps and type(self).dps_attempts == 1:
                self.send_response(503)
                self.send_header("Retry-After", "0")
                self.send_header("Content-Type", "application/json")
                body = json.dumps({"error": "verification backlog is full"}).encode()
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)
                return
            self.uploaded.append((run_id, offset, data))
            run = self.runs[run_id]
            run["cursor"] = offset + len(data)
            return self._send(201, {"ok": True, "cursor": run["cursor"]})
        return self._send(404, {"error": "unknown endpoint"})

    def _send(self, status, obj):
        body = b"" if obj is None else json.dumps(obj).encode()
        self.send_response(status)
        if body:
            self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if body:
            self.wfile.write(body)


class TestRelay(TempCase):
    def setUp(self):
        super().setUp()
        MockSite.runs = {}
        MockSite.uploaded = []
        MockSite.fail_first_dps = False
        MockSite.dps_attempts = 0
        self.site = ThreadingHTTPServer(("127.0.0.1", 0), MockSite)
        threading.Thread(target=self.site.serve_forever, daemon=True).start()
        self.url = "http://127.0.0.1:%d" % self.site.server_address[1]
        # A NAS archive with two batches for the run, plus a receipt-mismatched decoy.
        self.run = RUN_START
        batches = self.nas / "archive" / "runs" / f"{self.run:05d}" / "batches"
        batches.mkdir(parents=True)
        self.batch0 = dp_record(self.run, 0) * 8
        self.batch1 = dp_record(self.run, 8) * 8
        d0 = hashlib.sha256(self.batch0).hexdigest()
        d1 = hashlib.sha256(self.batch1).hexdigest()
        (batches / f"0000000000000000-{d0}.bin").write_bytes(self.batch0)
        # batch1 follows batch0: 8 records x 32 bytes = 256, decimal zero-
        # padded to 16 digits, the gateway's batch-key convention.
        (batches / f"{len(self.batch0):016d}-{d1}.bin").write_bytes(self.batch1)

    def tearDown(self):
        self.site.shutdown()
        self.site.server_close()
        super().tearDown()

    def _site_obj(self):
        from relay_site import Site
        return Site(self.url, "test-key")

    def test_relays_archived_batches_in_offset_order(self):
        from relay_site import relay
        MockSite.runs = {self.run: {"cursor": 0}}
        relay(self._site_obj(), self.nas, self.run, None, once=True)
        self.assertEqual(
            [(run, off, data) for run, off, data in MockSite.uploaded],
            [(self.run, 0, self.batch0), (self.run, len(self.batch0), self.batch1)])
        state = json.loads((self.nas / "relay" / f"{self.run:05d}" /
                            "relay-state.json").read_text())
        self.assertEqual(state["cursor"], len(self.batch0) + len(self.batch1))

    def test_retries_the_same_bytes_after_a_503(self):
        from relay_site import relay
        MockSite.runs = {self.run: {"cursor": 0}}
        MockSite.fail_first_dps = True
        relay(self._site_obj(), self.nas, self.run, None, once=True)
        # One 503 on batch0, then batch0 and batch1 both accepted: the retry
        # replayed the exact journaled bytes, it did not skip or rewrite them.
        self.assertEqual(MockSite.dps_attempts, 3)
        self.assertEqual(
            [(run, off, data) for run, off, data in MockSite.uploaded],
            [(self.run, 0, self.batch0), (self.run, len(self.batch0), self.batch1)])

    def test_refuses_to_relay_when_site_run_missing(self):
        from relay_site import relay
        MockSite.runs = {}
        with self.assertRaises(SystemExit):
            relay(self._site_obj(), self.nas, self.run, None, once=True)

    def test_corrupt_archive_is_not_sent(self):
        from relay_site import relay
        MockSite.runs = {self.run: {"cursor": 0}}
        batches = self.nas / "archive" / "runs" / f"{self.run:05d}" / "batches"
        d0 = hashlib.sha256(self.batch0).hexdigest()
        # Tamper with the bytes under a valid-looking name.
        (batches / f"0000000000000000-{d0}.bin").write_bytes(self.batch0 + b"\x00")
        with self.assertRaises(RuntimeError):
            relay(self._site_obj(), self.nas, self.run, None, once=True)
        self.assertEqual(MockSite.uploaded, [])

    def test_resumes_from_journalled_cursor(self):
        from relay_site import relay
        MockSite.runs = {self.run: {"cursor": 0}}
        relay(self._site_obj(), self.nas, self.run, None, once=True)
        first = len(MockSite.uploaded)
        MockSite.uploaded = []
        MockSite.dps_attempts = 0
        # Second pass: everything already archived is below the cursor.
        relay(self._site_obj(), self.nas, self.run, None, once=True)
        self.assertEqual(len(MockSite.uploaded), 0)
        self.assertEqual(MockSite.dps_attempts, 0)


if __name__ == "__main__":
    unittest.main()
