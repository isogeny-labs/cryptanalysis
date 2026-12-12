import contextlib
import io
import json
from pathlib import Path
import sqlite3
import tempfile
import time
import unittest
from unittest.mock import patch

import server


class DashboardTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.run = self.root / 'run'
        self.run.mkdir()
        self.dbpath = self.root / 'gateway.sqlite3'
        self.now = int(time.time())
        self.patches = [patch.object(server, 'RUN', self.run), patch.object(server, 'DB', self.dbpath),
                        patch.object(server, 'RUN_ID', 42)]
        for p in self.patches:
            p.start()
            self.addCleanup(p.stop)
        with sqlite3.connect(self.dbpath) as db:
            db.executescript('''CREATE TABLE runs(id INTEGER, token_sha256 TEXT, created_at INTEGER, last_seen INTEGER, cursor INTEGER, checkpoint_at INTEGER, checkpoint_path TEXT);
                                CREATE TABLE batches(id INTEGER, run_id INTEGER, size INTEGER, created_at INTEGER);''')
            db.execute('INSERT INTO runs VALUES (?,?,?,?,?,?,?)', (42, 'secret-hash', self.now-4000, self.now-20, 64, 32, None))
            db.executemany('INSERT INTO batches VALUES (?,?,?,?)', [(1, 42, 32, self.now-3700), (2, 42, 32, self.now-20)])
        (self.run / 'dps.bin').write_bytes(bytes(96))
        (self.run / 'walk.log').write_text('device: test GPU, 2 SMs\n 1.0 s 1000.0 M it/s 1000000000 iterations 1 dp 0 restarts 0 dropped\n 61.0 s 1000.0 M it/s 61000000000 iterations 3 dp 0 restarts 0 dropped\n')
        (self.run / 'scan_log.txt').write_text('2026-12-11 16:33:32 -0800  records=2 distinct_x=2 collisions=0 rereports=0 tail_bytes=0 walk=alive -> ok\n')

    def test_snapshot_uses_received_bytes_and_keeps_tokens_private(self):
        response = io.BytesIO(b'{"ok":true,"campaign":"example","assigned_runs":1}')
        with patch.object(server, 'urlopen', return_value=contextlib.closing(response)):
            d = server.snapshot()
        self.assertTrue(d['gateway']['reachable'])
        self.assertEqual(d['run_id'], 42)
        self.assertEqual(d['summary']['points'], 2)
        self.assertEqual(d['summary']['points_hour'], 1)
        self.assertEqual(d['runs'][0]['received_points'], 2)
        self.assertEqual(d['runs'][0]['checkpoint_points'], 1)
        self.assertEqual(d['worker']['local_points'], 3)
        self.assertAlmostEqual(d['worker']['recent_giga_iterations_per_second'], 1.0)
        self.assertEqual(d['collision_scan']['records'], 2)
        self.assertNotIn('secret-hash', json.dumps(d))

    def test_gpu_selection_uses_unique_worker_name(self):
        one = '0, test GPU, 55, 123.0, 98\n1, other GPU, 70, 200.0, 50\n'
        with patch.object(server.subprocess, 'check_output', return_value=one):
            self.assertEqual(server.gpu_sample()['index'], 0)
        with patch.object(server.subprocess, 'check_output', return_value=one + '2, test GPU, 55, 123, 98\n'):
            self.assertIsNone(server.gpu_sample())

    def test_missing_sources_are_reported(self):
        self.dbpath.unlink()
        (self.run / 'scan_log.txt').unlink()
        with patch.object(server, 'urlopen', side_effect=OSError('offline')):
            d = server.snapshot()
        self.assertFalse(d['gateway']['reachable'])
        self.assertIsNone(d['collision_scan'])
        self.assertEqual(len(d['errors']), 2)


if __name__ == '__main__':
    unittest.main()
