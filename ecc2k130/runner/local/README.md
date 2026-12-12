# Local NAS DP endpoint

A local contributor gateway for ECC2K-130 that stores distinguished-point
records on the NAS (`/mnt/nas-data`) and relays them to the
[ecc-challenges.com](https://ecc-challenges.com) contribution gateway.

```text
walker (ec2k-gpu walk) ──dps.bin/state.ck──▶ sync_run.py ──HTTP──▶ serve_local.py
                                                                     │  server.Gateway (public/), unchanged
                                                                     │  SQLite index + staging: local disk
                                                                     ▼
                                              LocalRegistry (file-backed, O_EXCL)
                                                                     │
                                              /mnt/nas-data/ecc2k130-dp-endpoint/
                                                config.json  reservations/  archive/  backup/
                                                                     │
                                              relay_site.py ──HTTPS + API key──▶ ecc-challenges.com /v1
```

Why file-backed: SQLite does not work on this host's CIFS mount at all (every
journal mode fails with "database is locked" under `cache=strict,nounix`), so
the index and staging stay on local disk — backed up to the NAS every five
minutes — while the DP data itself is archived write-once on the NAS before
an upload is acknowledged. Reservations and archive objects are
`O_CREAT|O_EXCL` files, the CIFS-safe stand-in for conditional S3 writes.

## Files

- `local_registry.py` — `LocalRegistry`: the public gateway's registry surface
  (`ready`, `reserve`, `archive_batch`, `fetch_batch`) over a NAS directory.
- `serve_local.py` — runs `server.Gateway` on that registry, with the NAS
  backup thread. Bind localhost by default; pass `--bind 0.0.0.0` to accept
  other machines on a trusted LAN.
- `sync_run.py` — mirrors a running walker's corpus to the endpoint through
  the public client code path; adopts a pre-existing run ID and aborts on a
  mismatch (record seeds are bound to the walker's `--run-id`).
- `cross_run_collision_scan.py` — incremental cross-run collision scan of
  the NAS archive (see below); detects one orbit-minimum point reached from
  two different seeds, verifies every batch's SHA-256 against its write-once
  name, and exits 2 on a new collision.
- `relay_site.py` — forwards the NAS archive's accepted batches to the
  site's v1 API under the contributor API key, journaling each pending POST
  for byte-identical retry (the `worker/legacy_relay.py` contract).
- `test_local.py` — registry semantics, gateway end-to-end, sync adoption,
  relay ordering/retry/refusal/resume against a mock site.

## Running

```sh
export ECC_PUBLIC_JOIN_TOKEN=$(cat ~/runs/ecc2k130-dp-endpoint/join-token)
python3 ecc2k130/runner/local/serve_local.py \
  --state ~/runs/ecc2k130-dp-endpoint/state \
  --nas-root /mnt/nas-data/ecc2k130-dp-endpoint \
  --bind 127.0.0.1 --port 8090 \
  --run-id-start 40130 --run-id-end 40229
```

The run-ID range is pinned in the index on first start; changing it later
needs a state migration, not just a flag change. 40130–40229 sits in the
campaign's recommended independent-contributor band (10000–49999); audit the
range against the shared seed registry before relaying anywhere.

Mirroring an already-running walker:

```sh
export ECC_JOIN_TOKEN=$ECC_PUBLIC_JOIN_TOKEN \
       ECC_API_URL=http://127.0.0.1:8090 \
       ECC_STATE_DIR=/home/adamburan/runs/ecc2k130-rho-local-20261210 \
       ECC_EXPECT_RUN_ID=40130 ECC_UPLOAD_SECONDS=60
python3 ecc2k130/runner/local/sync_run.py
```

## Persistence (systemd, this host)

The endpoint and the sync run as **system** units installed from
`deploy/` (`sudo install -m 0644 deploy/*.service /etc/systemd/system/ &&
sudo systemctl daemon-reload && sudo systemctl enable --now
ecc2k130-dp-endpoint ecc2k130-dp-sync`), so they survive reboots, restart on
failure, and do not depend on the systemd user manager.

System units are deliberate. The user slice carries a +200 OOM adjustment by
policy, and on 2026-12-10 a build-heavy memory episode (swap full) made the
OOM killer eat exactly that way: the endpoint, the sync, and the user manager
itself all died, and logind did not respawn the manager. At adj 0 the
services now sit below the machine's real memory consumers in kill priority,
and the rho walker's process was additionally pinned with
`oom_score_adj=-800` (reapply after any walker restart).

The endpoint unit refuses to start unless `/mnt/nas-data` is mounted
(`ExecStartPre=mountpoint -q`), so the registry can never initialize on the
empty mount-point directory. Tokens live in mode-0600 `EnvironmentFile`s
(`~/runs/ecc2k130-dp-endpoint/{endpoint,sync}.env`), never in the units or
the tree. The units run the code from the task worktree
(`~/work/ecc2k130-nas-dp-endpoint`); keep that checkout, or repoint the
`WorkingDirectory`/`ExecStart` paths after updating it from `main`.

```sh
systemctl status ecc2k130-dp-endpoint.service ecc2k130-dp-sync.service
journalctl -u ecc2k130-dp-endpoint.service -f   # control needs sudo
```

## Cross-run collision scan

The endpoint stores records; it does not compare them. `cross_run_collision_scan.py`
is the comparison: it scans every run in the NAS archive — the local walker and
every contributor pod alike — against one incremental SQLite index on local
disk (`~/runs/ecc2k130-collision-scan/index.sqlite3`), because SQLite does not
work on the CIFS mount. A record whose orbit-minimum x is already indexed under
a different seed is a collision (exit 2, recorded in the `collisions` table);
the same seed at a new offset is a crash re-report (`rereports`); the same
record re-read after a crash is skipped, so replays never inflate either count.
Each batch's SHA-256 is verified against its write-once name before indexing;
a bad batch leaves its run's cursor unmoved instead of silently dropping
records. The index only reads new batches past each run's stored cursor, so a
pass costs seconds in steady state; the first pass over a multi-million-record
corpus is minutes of NAS I/O.

It runs as a system service on a 30-minute timer, installed from `deploy/`:

```sh
sudo install -m 0644 deploy/ecc2k130-collision-scan.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now ecc2k130-collision-scan.timer
```

Status lines append to `~/runs/ecc2k130-collision-scan/scan_log.txt` in the
per-run scanner's vocabulary. `python3 cross_run_collision_scan.py --self-test`
checks detection, idempotence, re-report classification and the digest gate
against a planted corpus. A collision is a replay task, not a solved scalar:
resolution is a seed re-walk and coefficient recovery from the campaign's
`crypto` source, exactly as for the RDS pool. The scan lags live files by the
endpoint's ~60 s upload interval; the NAS archive is the durable record it
scans.


## ecc-challenges integration

The site assigns run IDs at registration and validates every record's seed
against them, so a walker that already committed to a run ID (40130) needs
operator enrollment of that ID on the site before the relay can upload it —
the same step `worker/legacy_relay.py` requires. Create the API key at
ecc-challenges.com (saved to `~/.config/ecc-challenges/api-key`, mode 0600),
enroll the run, then:

```sh
python3 ecc2k130/runner/local/relay_site.py \
  --nas-root /mnt/nas-data/ecc2k130-dp-endpoint \
  --run-id 40130 \
  --local-state ~/runs/ecc2k130-dp-endpoint/state
```

For a fresh run instead, `--register-new` prints the site-assigned ID; start
the walker with `--run-id` set to it and register it with the local endpoint
under the same ID.

## Boundaries

Structural checks only — record length, run namespace, DP32 cutoff, canonical
orbit key — no proof that a submitted point came from its claimed seed; that
is the site's seed-replay audit, not this service's. The relay is dormant
until an API key exists and the site is reachable. `pending_batches` in
`/health` counts batches awaiting the RDS ingester, which this deployment
does not run: the NAS archive is the durable record here.

## Tests

```sh
python3 -m unittest ecc2k130/runner/local/test_local.py -v
```
