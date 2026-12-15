#!/usr/bin/env python3
"""Read-only dashboard for the active rho worker and DP gateway."""
import json
import os
import csv
from collections import deque
from contextlib import closing
from datetime import datetime
from pathlib import Path
import re
import sqlite3
import subprocess
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.request import urlopen

HERE = Path(__file__).resolve().parent
RUN = Path(os.environ.get('RHO_RUN_DIR', str(Path.home() / 'runs/ecc2k130-rho-local-20261210'))).expanduser().resolve()
DB = Path(os.environ.get('RHO_GATEWAY_DB', str(Path.home() / 'runs/ecc2k130-dp-endpoint/state/gateway.sqlite3'))).expanduser().resolve()
RUN_ID = int(os.environ.get('RHO_RUN_ID', '40130'))
GATEWAY_URL = os.environ.get('RHO_GATEWAY_URL', 'http://127.0.0.1:8090').rstrip('/')
RECORD_BYTES = 32
LINE = re.compile(r'([\d.]+)\s+s\s+([\d.]+)\s+M it/s\s+(\d+) iterations\s+(\d+) dp\s+(\d+) restarts\s+(\d+) dropped')
SCAN = re.compile(r'^(\d{4}-\d\d-\d\d \d\d:\d\d:\d\d [+-]\d{4})\s+records=(\d+) distinct_x=(\d+) collisions=(\d+) rereports=(\d+) tail_bytes=(\d+) walk=(\w+) -> (\w+)')
GPU_HISTORY = deque(maxlen=2160)  # six hours of 10-second samples
GPU_LOCK = threading.Lock()


def gpu_sample():
    """Match the worker's reported GPU by name; refuse ambiguous matches."""
    try:
        with (RUN / 'walk.log').open() as f:
            first = f.readline()
        match = re.match(r'device: (.*?), \d+ SMs', first)
        if not match:
            return None
        rows = list(csv.reader(subprocess.check_output(
            ['nvidia-smi', '--query-gpu=index,name,temperature.gpu,power.draw,utilization.gpu',
             '--format=csv,noheader,nounits'], text=True, timeout=3).splitlines()))
        matches = [row for row in rows if len(row) == 5 and row[1].strip() == match.group(1)]
        if len(matches) != 1:
            return None
        row = matches[0]
        return {'time': int(time.time()), 'index': int(row[0]), 'name': row[1].strip(),
                'temperature_c': float(row[2]), 'power_w': float(row[3]), 'utilization_pct': float(row[4])}
    except (OSError, ValueError, subprocess.SubprocessError):
        return None


def collect_gpu():
    while True:
        sample = gpu_sample()
        if sample:
            with GPU_LOCK:
                GPU_HISTORY.append(sample)
        time.sleep(10)


def collision_scan():
    try:
        path = RUN / 'scan_log.txt'
        with path.open('rb') as f:
            f.seek(max(0, path.stat().st_size - 16384))
            lines = f.read().decode('utf-8', errors='replace').splitlines()
        for line in reversed(lines):
            match = SCAN.match(line)
            if match:
                stamp, records, distinct, collisions, rereports, tail, walk, result = match.groups()
                return {'time': int(datetime.strptime(stamp, '%Y-%m-%d %H:%M:%S %z').timestamp()),
                        'records': int(records), 'distinct': int(distinct), 'collisions': int(collisions),
                        'rereports': int(rereports), 'tail_bytes': int(tail), 'walk': walk, 'result': result}
    except (OSError, ValueError):
        pass
    return None


def worker():
    result = {'running': False}
    for p in Path('/proc').iterdir():
        if not p.name.isdigit():
            continue
        try:
            args = (p / 'cmdline').read_bytes().split(b'\0')
            if len(args) > 1 and args[0].endswith(b'/ec2k-gpu') and args[1] == b'walk' and (p / 'cwd').resolve() == RUN:
                result.update(running=True, pid=int(p.name))
                break
        except (OSError, PermissionError):
            continue
    try:
        log = RUN / 'walk.log'
        stat = log.stat()
        with log.open('rb') as f:
            f.seek(max(0, stat.st_size - 524288))
            lines = f.read().decode('utf-8', errors='replace').splitlines()
        samples = [m.groups() for line in lines if (m := LINE.search(line))]
        if samples:
            seconds, rate, iterations, points, restarts, dropped = samples[-1]
            elapsed = float(seconds)
            result.update(elapsed_seconds=elapsed, million_iterations_per_second=float(rate),
                          iterations=int(iterations), points_reported=int(points),
                          restarts=int(restarts), dropped=int(dropped), log_updated_at=stat.st_mtime)
            # Sample every minute and derive short-window speeds from iteration deltas.
            points = []
            previous = None
            for sample in samples:
                sec, _, its, *_ = sample
                sec, its = float(sec), int(its)
                if previous is None or sec - previous[0] >= 60:
                    if previous is not None and sec > previous[0] and its >= previous[1]:
                        points.append({'time': int(stat.st_mtime - (elapsed - sec)),
                                       'giga_iterations_per_second': (its - previous[1]) / (sec - previous[0]) / 1e9})
                    previous = (sec, its)
            result['throughput_history'] = points[-90:]
            if points and time.time() - stat.st_mtime < 120:
                result['recent_giga_iterations_per_second'] = points[-1]['giga_iterations_per_second']
    except OSError:
        pass
    try:
        stat = (RUN / 'dps.bin').stat()
        result.update(local_bytes=stat.st_size, local_points=stat.st_size // RECORD_BYTES,
                      local_file_remainder=stat.st_size % RECORD_BYTES)
    except OSError:
        pass
    try:
        result['local_checkpoint_modified_at'] = (RUN / 'state.ck').stat().st_mtime
    except OSError:
        pass
    return result


def snapshot():
    now = int(time.time())
    data = {'timestamp': now, 'run_id': RUN_ID, 'worker': worker(), 'gateway': {'reachable': False},
            'collision_scan': collision_scan(), 'errors': []}
    with GPU_LOCK:
        data['gpu_history'] = list(GPU_HISTORY)
    data['gpu'] = data['gpu_history'][-1] if data['gpu_history'] else None
    try:
        with urlopen(GATEWAY_URL + '/health', timeout=2) as response:
            health = json.load(response)
        data['gateway'] = {'reachable': bool(health.get('ok')), 'campaign': health.get('campaign'),
                           'assigned_runs': health.get('assigned_runs')}
    except Exception:
        data['errors'].append('Gateway health endpoint is unavailable.')
    try:
        with closing(sqlite3.connect(DB.as_uri() + '?mode=ro', uri=True, timeout=2)) as db:
            db.row_factory = sqlite3.Row
            runs = [dict(row) for row in db.execute('SELECT id, created_at, last_seen, cursor, checkpoint_at FROM runs ORDER BY id')]
            summary = dict(db.execute('SELECT COUNT(*) AS batches, COALESCE(SUM(size),0) AS bytes, MIN(created_at) AS first_batch_at, MAX(created_at) AS last_batch_at FROM batches').fetchone())
            midnight = int(datetime.now().astimezone().replace(hour=0, minute=0, second=0, microsecond=0).timestamp())
            for key, since in [('hour', now - 3600), ('day', now - 86400), ('today', midnight)]:
                summary['points_' + key] = db.execute('SELECT COALESCE(SUM(size),0) FROM batches WHERE created_at >= ?', (since,)).fetchone()[0] // RECORD_BYTES
            recent = [dict(row) for row in db.execute('SELECT run_id, size, created_at FROM batches ORDER BY id DESC LIMIT 8')]
            histogram = [dict(row) for row in db.execute('SELECT (created_at / 900) * 900 AS time, SUM(size) AS bytes FROM batches WHERE created_at >= ? GROUP BY time ORDER BY time', (now - 12 * 3600,))]
            checkpoints = [dict(row) for row in db.execute('SELECT id, checkpoint_at, checkpoint_path FROM runs WHERE checkpoint_path IS NOT NULL')]
        for row in runs:
            row['received_points'] = row['cursor'] // RECORD_BYTES
            row['checkpoint_points'] = row['checkpoint_at'] // RECORD_BYTES if row['checkpoint_at'] is not None else None
        for row in checkpoints:
            try:
                # Database paths are gateway-owned; do not expose or serve file contents.
                path = (DB.parent / row['checkpoint_path']).resolve()
                if path.is_relative_to((DB.parent / 'checkpoints').resolve()):
                    row['modified_at'] = path.stat().st_mtime
            except OSError:
                pass
            row.pop('checkpoint_path', None)
        summary['points'] = summary['bytes'] // RECORD_BYTES
        data.update(runs=runs, summary=summary, recent=recent, histogram=histogram, checkpoints=checkpoints)
    except (sqlite3.Error, OSError) as exc:
        data['errors'].append('Gateway index unavailable: ' + type(exc).__name__)
    return data


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        path = self.path.split('?', 1)[0]
        if path == '/api/status':
            content = json.dumps(snapshot(), allow_nan=False).encode()
            mime = 'application/json; charset=utf-8'
        elif path == '/':
            content = (HERE / 'index.html').read_bytes()
            mime = 'text/html; charset=utf-8'
        else:
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header('Content-Type', mime)
        self.send_header('Content-Length', str(len(content)))
        self.send_header('Cache-Control', 'no-store')
        self.send_header('X-Content-Type-Options', 'nosniff')
        self.end_headers()
        self.wfile.write(content)

    def log_message(self, fmt, *args):
        pass


if __name__ == '__main__':
    port = int(os.environ.get('RHO_DASHBOARD_PORT', '8790'))
    host = os.environ.get('RHO_DASHBOARD_HOST', '127.0.0.1')
    server = ThreadingHTTPServer((host, port), Handler)
    threading.Thread(target=collect_gpu, daemon=True).start()
    print(f'Rho dashboard listening on {host}:{port}', flush=True)
    server.serve_forever()
