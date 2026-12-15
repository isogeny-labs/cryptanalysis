# Rho Monitor

A read-only dashboard for the local ECC2K-130 worker and DP gateway. Start it
with Python 3.9 or newer:

```sh
RHO_RUN_DIR="$HOME/runs/ecc2k130-rho-local-20261210" \
RHO_GATEWAY_DB="$HOME/runs/ecc2k130-dp-endpoint/state/gateway.sqlite3" \
RHO_RUN_ID=40130 python3 server.py
```

Open <http://127.0.0.1:8790>. The page refreshes every 10 seconds. It reads
the SQLite index in read-only mode, the gateway health endpoint, worker logs,
and file metadata. It does not control the worker or gateway, write to the
index, or serve point files or credentials. It uses `nvidia-smi` when available;
the rest of the page remains available without it.

| Variable | Default | Meaning |
| --- | --- | --- |
| `RHO_RUN_DIR` | `$HOME/runs/ecc2k130-rho-local-20261210` | Worker directory containing `walk.log` and `dps.bin` |
| `RHO_GATEWAY_DB` | `$HOME/runs/ecc2k130-dp-endpoint/state/gateway.sqlite3` | Gateway SQLite index |
| `RHO_RUN_ID` | `40130` | Run to compare with the local worker |
| `RHO_GATEWAY_URL` | `http://127.0.0.1:8090` | Gateway health endpoint base URL |
| `RHO_DASHBOARD_HOST` | `127.0.0.1` | Dashboard listener address |
| `RHO_DASHBOARD_PORT` | `8790` | Dashboard listener port |

The dashboard has **no authentication**. Exposing it with
`RHO_DASHBOARD_HOST=0.0.0.0` makes the displayed operational data available
to anyone who can reach the port; use appropriate network controls.

The received total is derived from accepted batch sizes (32 bytes per record).
Upload lag compares the local file length with the selected run's gateway
cursor. The arrival chart and one-hour and 24-hour counts use batch acceptance
times and can include delayed uploads. The next-million estimate extrapolates
the last hour of accepted records; it is not an estimate of time to solve.

Worker speed comes from its log. GPU readings are sampled every 10 seconds and
kept in memory for up to six hours, restarting with the dashboard. GPU
efficiency uses total device power, which can include other work. GPU selection
uses the device name recorded by the worker and is omitted if missing or
ambiguous.

The collision result is the last entry in the local `scan_log.txt`, with its
scan time and coverage. The dashboard does not run scans. The gateway
checkpoint count is the cursor associated with the last uploaded checkpoint,
not proof of a collision check. The local gateway archives batches to the NAS;
it does not run the separate collision ingester. Neither record counts nor
rates represent a percentage of progress toward a solution.

Run the standalone checks with `python3 -m unittest -v test_dashboard.py`.
