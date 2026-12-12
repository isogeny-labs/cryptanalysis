#!/usr/bin/env python3
"""Cross-run collision scan for the local ECC2K-130 DP endpoint corpus.

Scans every run archived by the local NAS DP endpoint
(serve_local.py + LocalRegistry) and detects Pollard-rho collisions: one
orbit-minimum point x reached from two different walk seeds. Records are
32 bytes: u64 little-endian seed, then the orbit-minimum x as three u64
limbs (131-bit value, top limb's unused bytes zero) - the layout of
dp_collision_scan.py, extended across runs.

Design notes
------------
* Source of truth is the write-once NAS archive
  (archive/runs/<id>/batches/<offset:016d>-<sha256>.bin). The endpoint
  archives each batch (atomic write-then-rename, O_EXCL reservation names)
  before acknowledging it, so the archive is a superset of every accepted
  record, and every run - local walker and remote contributors alike -
  lands there. The local walker's corpus reaches it through sync_run.py
  within ~60 s, so the scan lags live files by at most that much.
* The index is an incremental SQLite database on local disk (the NAS mount
  rejects SQLite entirely). Each pass indexes only batches beyond the
  stored per-run cursor, so cost is proportional to new records, and the
  scan survives restarts.
* x is the PRIMARY KEY of the dp table: a second record for an existing x
  is either a re-report (same seed: a crash replay) or a collision
  (different seed). Both are recorded; new collisions make the scan exit 2.
* Every batch's sha256 is verified against its file name before indexing.
  A bad batch does not advance its run's cursor: it stays unindexed and
  visible until repaired (write-once archives make this near-impossible,
  but a corrupted CIFS object must never silently drop records).
* Exit codes: 0 clean, 2 new collisions found, 3 hard error (NAS not
  mounted, digest mismatch, malformed record, unreadable corpus).

Usage
-----
  python3 cross_run_collision_scan.py                 # one scan pass
  python3 cross_run_collision_scan.py --self-test     # planted-corpus checks

Scheduled by ecc2k130-collision-scan.timer (30 min). Status lines append
to <state-dir>/scan_log.txt in the same vocabulary as the per-run scanner.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import re
import sqlite3
import struct
import sys
import time
from pathlib import Path

DEFAULT_NAS_ROOT = "/mnt/nas-data/ecc2k130-dp-endpoint/archive/runs"
DEFAULT_STATE_DIR = str(Path.home() / "runs/ecc2k130-collision-scan")
MOUNT_POINT = "/mnt/nas-data"
RECORD_BYTES = 32
BATCH_NAME_RE = re.compile(r"^(\d{16})-([0-9a-f]{64})\.bin$")
MAX_I64 = 2**63 - 1


def to_i64(u: int) -> int:
    """Store a u64 seed as SQLite's signed 64-bit INTEGER."""
    return u - 2**64 if u > MAX_I64 else u


def to_u64(s: int) -> int:
    return s + 2**64 if s < 0 else s

SCHEMA = """
CREATE TABLE IF NOT EXISTS dp(
    x BLOB PRIMARY KEY,
    run_id INTEGER NOT NULL,
    seed INTEGER NOT NULL,
    offset INTEGER NOT NULL,
    created_epoch INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS collisions(
    id INTEGER PRIMARY KEY,
    x BLOB NOT NULL,
    first_run INTEGER NOT NULL, first_seed INTEGER NOT NULL,
    first_offset INTEGER NOT NULL,
    second_run INTEGER NOT NULL, second_seed INTEGER NOT NULL,
    second_offset INTEGER NOT NULL,
    found_epoch INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS rereports(
    id INTEGER PRIMARY KEY,
    run_id INTEGER NOT NULL,
    seed INTEGER NOT NULL,
    x BLOB NOT NULL,
    offset INTEGER NOT NULL,
    found_epoch INTEGER NOT NULL,
    UNIQUE(run_id, seed, x)
);
CREATE TABLE IF NOT EXISTS progress(
    run_id INTEGER PRIMARY KEY,
    last_offset INTEGER NOT NULL,
    updated_epoch INTEGER NOT NULL
);
"""


def log(state_dir: Path, message: str) -> None:
    line = time.strftime("%Y-%m-%d %H:%M:%S %z") + "  " + message
    sys.stderr.write(line + "\n")
    sys.stderr.flush()
    with open(state_dir / "scan_log.txt", "a") as fh:
        fh.write(line + "\n")


def open_index(state_dir: Path) -> sqlite3.Connection:
    db = sqlite3.connect(state_dir / "index.sqlite3")
    db.executescript(SCHEMA)
    db.commit()
    return db


def parse_batch(data: bytes) -> list[tuple[int, bytes]]:
    """(seed, x) for every record; raises ValueError on a partial record."""
    if len(data) % RECORD_BYTES:
        raise ValueError(f"batch size {len(data)} is not a multiple of 32")
    out = []
    for i in range(0, len(data), RECORD_BYTES):
        rec = data[i:i + RECORD_BYTES]
        seed = struct.unpack_from("<Q", rec, 0)[0]
        out.append((seed, rec[8:]))
    return out


def scan_run(db: sqlite3.Connection, nas_root: Path, run_id: int,
             stats: dict) -> bool:
    """Index one run's new batches. Returns False on a hard error."""
    batches_dir = nas_root / str(run_id) / "batches"
    if not batches_dir.is_dir():
        return True
    row = db.execute("SELECT last_offset FROM progress WHERE run_id=?",
                     (run_id,)).fetchone()
    last_offset = row[0] if row else -1
    now = int(time.time())
    for entry in sorted(os.listdir(batches_dir)):
        match = BATCH_NAME_RE.match(entry)
        if not match:
            log(stats["state_dir"], f"run {run_id}: skipping odd file {entry}")
            continue
        offset = int(match.group(1))
        digest = match.group(2)
        # Batches are contiguous: the next one starts exactly at the stored
        # cursor, so only strictly-behind batches are already indexed.
        if offset < last_offset:
            continue
        path = batches_dir / entry
        try:
            data = path.read_bytes()
        except OSError as exc:
            log(stats["state_dir"], f"run {run_id}: batch {entry} unreadable: {exc}")
            return False
        if hashlib.sha256(data).hexdigest() != digest:
            log(stats["state_dir"],
                f"run {run_id}: batch {entry} sha256 mismatch; cursor NOT advanced")
            return False
        if offset % RECORD_BYTES:
            log(stats["state_dir"], f"run {run_id}: batch {entry} offset not 32-aligned")
            return False
        try:
            records = parse_batch(data)
        except ValueError as exc:
            log(stats["state_dir"], f"run {run_id}: batch {entry}: {exc}")
            return False
        stats["new_records"] += len(records)
        _index_records(db, run_id, offset, records, stats)
        last_offset = offset + len(data)
        # Commit the cursor with each batch so a crash mid-run replays at
        # most one batch, and same-offset replays are skipped, not re-reported.
        db.execute("INSERT INTO progress(run_id,last_offset,updated_epoch) VALUES (?,?,?) "
                   "ON CONFLICT(run_id) DO UPDATE SET last_offset=excluded.last_offset, "
                   "updated_epoch=excluded.updated_epoch",
                   (run_id, last_offset, int(time.time())))
        db.commit()
    db.execute("INSERT INTO progress(run_id,last_offset,updated_epoch) VALUES (?,?,?) "
               "ON CONFLICT(run_id) DO UPDATE SET last_offset=excluded.last_offset, "
               "updated_epoch=excluded.updated_epoch", (run_id, last_offset, now))
    db.commit()
    return True


def _index_records(db: sqlite3.Connection, run_id: int, base_offset: int,
                   records: list[tuple[int, bytes]], stats: dict) -> None:
    """Classify records against the index: new / re-report / collision."""
    now = int(time.time())
    known: dict[bytes, tuple[int, int, int]] = {}
    new_rows: list[tuple] = []
    for start in range(0, len(records), 512):
        chunk = records[start:start + 512]
        xs = [rec[1] for rec in chunk]
        sql = ("SELECT x, run_id, seed, offset FROM dp WHERE x IN ("
               + ",".join("?" * len(xs)) + ")")
        for x, erun, eseed, eoffset in db.execute(sql, xs):
            known[x] = (erun, eseed, eoffset)
        for i, (seed, x) in enumerate(chunk):
            offset = base_offset + (start + i) * RECORD_BYTES
            seed = to_i64(seed)
            prior = known.get(x)
            if prior is None:
                new_rows.append((x, run_id, seed, offset, now))
                known[x] = (run_id, seed, offset)
                stats["distinct_x"] += 1
            elif prior[1] == seed and prior[2] == offset:
                # Same record re-read after a crash: our own replay, not new.
                stats["reprocessed"] += 1
            elif prior[1] == seed:
                db.execute("INSERT OR IGNORE INTO rereports(run_id,seed,x,offset,found_epoch) "
                           "VALUES (?,?,?,?,?)", (run_id, seed, x, offset, now))
                stats["rereports"] += 1
            else:
                db.execute("INSERT INTO collisions(x,first_run,first_seed,first_offset,"
                           "second_run,second_seed,second_offset,found_epoch) "
                           "VALUES (?,?,?,?,?,?,?,?)",
                           (x, prior[0], prior[1], prior[2], run_id, seed, offset, now))
                stats["collisions"] += 1
                stats["collision_examples"].append(
                    f"x={x.hex()} seeds {to_u64(prior[1])}(run {prior[0]}) vs "
                    f"{to_u64(seed)}(run {run_id})")
    db.executemany("INSERT INTO dp(x,run_id,seed,offset,created_epoch) VALUES (?,?,?,?,?)",
                   new_rows)
    db.commit()


def run_scan(nas_root: Path, state_dir: Path) -> int:
    if not os.path.ismount(MOUNT_POINT):
        log(state_dir, f"{MOUNT_POINT} is not mounted; refusing to scan")
        return 3
    if not nas_root.is_dir():
        log(state_dir, f"archive root {nas_root} missing")
        return 3
    db = open_index(state_dir)
    stats = {"state_dir": state_dir, "new_records": 0, "distinct_x": 0,
             "collisions": 0, "rereports": 0, "reprocessed": 0,
             "collision_examples": []}
    runs = []
    for entry in sorted(os.listdir(nas_root)):
        if entry.isdigit():
            runs.append(int(entry))
    ok = True
    for run_id in runs:
        if not scan_run(db, nas_root, run_id, stats):
            ok = False
    total = db.execute("SELECT COUNT(*) FROM dp").fetchone()[0]
    total_collisions = db.execute("SELECT COUNT(*) FROM collisions").fetchone()[0]
    verdict = "collision" if stats["collisions"] else ("error" if not ok else "ok")
    log(state_dir,
        f"runs={len(runs)} new_records={stats['new_records']} total_distinct={total} "
        f"collisions_new={stats['collisions']} collisions_total={total_collisions} "
        f"rereports={stats['rereports']} reprocessed={stats['reprocessed']} -> {verdict}")
    for example in stats["collision_examples"][:5]:
        log(state_dir, "collision: " + example)
    if not ok:
        return 3
    return 2 if stats["collisions"] else 0


def self_test(state_dir: Path) -> int:
    """Plant a corpus in a temp dir and verify detection, idempotence, integrity."""
    import shutil
    import tempfile
    tmp = Path(tempfile.mkdtemp(prefix="ecc-scan-selftest-"))
    nas = tmp / "archive/runs"
    state = tmp / "state"
    state.mkdir()

    def make_record(seed: int, x_bytes: bytes) -> bytes:
        return struct.pack("<Q", seed) + x_bytes

    def write_batch(run: int, offset: int, records: list[bytes]) -> None:
        data = b"".join(records)
        digest = hashlib.sha256(data).hexdigest()
        d = nas / str(run) / "batches"
        d.mkdir(parents=True, exist_ok=True)
        (d / f"{offset:016d}-{digest}.bin").write_bytes(data)

    x1 = bytes(range(24))          # collision target: two seeds, same x
    x2 = bytes(range(100, 124))    # unique point, run 1 only
    x3 = bytes(range(200, 224))    # unique point, run 3 only
    try:
        # Pass 1: one planted cross-run collision -> exit 2
        write_batch(1, 0, [make_record(11, x1), make_record(22, x2)])
        write_batch(2, 0, [make_record(33, x1)])
        write_batch(3, 0, [make_record(44, x3)])
        rc = run_scan(nas, state)
        assert rc == 2, f"planted collision not detected (rc={rc})"
        db = sqlite3.connect(state / "index.sqlite3")
        coll = db.execute("SELECT first_run, first_seed, second_run, second_seed "
                          "FROM collisions").fetchall()
        assert coll == [(1, 11, 2, 33)], f"unexpected collision rows: {coll}"
        assert db.execute("SELECT COUNT(*) FROM dp").fetchone()[0] == 3
        db.close()

        # Pass 2: same corpus again -> no new work, exit 0
        rc = run_scan(nas, state)
        assert rc == 0, f"re-scan re-reported collisions (rc={rc})"

        # Re-report: identical (seed,x) at a new offset in run 1
        write_batch(1, RECORD_BYTES * 2, [make_record(11, x1)])
        rc = run_scan(nas, state)
        assert rc == 0, f"re-report treated as collision (rc={rc})"
        db = sqlite3.connect(state / "index.sqlite3")
        assert db.execute("SELECT COUNT(*) FROM rereports").fetchone()[0] == 1
        db.close()

        # Digest mismatch on a not-yet-indexed batch: cursor must not advance.
        # (A batch already behind the cursor is skipped without re-verification;
        # the gate protects records that have never made it into the index.)
        good = b"".join([make_record(55, x1)])
        fake = hashlib.sha256(good).hexdigest()
        fake = ("0" if fake[0] != "0" else "1") + fake[1:]  # one wrong character
        d1 = nas / "1/batches"
        (d1 / f"{RECORD_BYTES * 3:016d}-{fake}.bin").write_bytes(good)
        rc = run_scan(nas, state)
        assert rc == 3, f"digest mismatch not flagged (rc={rc})"
        db = sqlite3.connect(state / "index.sqlite3")
        cur = db.execute("SELECT last_offset FROM progress WHERE run_id=1").fetchone()[0]
        assert cur == RECORD_BYTES * 3, f"cursor advanced past bad batch: {cur}"
        db.close()
        print("self-test: OK (collision detection, idempotence, re-report, digest gate)")
        return 0
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--nas-root", default=DEFAULT_NAS_ROOT)
    parser.add_argument("--state-dir", default=DEFAULT_STATE_DIR)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    state_dir = Path(args.state_dir)
    state_dir.mkdir(parents=True, exist_ok=True)
    if args.self_test:
        return self_test(state_dir)
    return run_scan(Path(args.nas_root), state_dir)


if __name__ == "__main__":
    raise SystemExit(main())
