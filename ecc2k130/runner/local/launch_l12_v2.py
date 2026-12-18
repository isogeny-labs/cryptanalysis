#!/usr/bin/env python3
"""Launch a single RunPod v2 verification pod for the ECC2K-130 elliptic-net
L[1/2] CUDA suite (ecdlp-net131, ecdlp-phase, ecdlp-gate) — NOT Pollard rho.

Uses RunPod REST v2 (https://api.runpod.io/v2).  Defaults to COMMUNITY
NVIDIA GeForce RTX 5090 ($0.69/hr, CUDA 13.4) with automatic fallback to
SECURE RTX PRO 4500 Blackwell ($0.72/hr, CUDA 13.2) or SECURE RTX 5090
($1.39/hr, CUDA 13.2).

Safety rails (protecting prepaid balance):
  - Launches exactly 1 pod by default.
  - Sets `restarts.terminateOnExit = true` and `restarts.policy = "NEVER"`
    so the pod terminates itself automatically as soon as verification and
    benchmarking finish.
  - Supports `--wait` to poll until completion, capture logs, and confirm
    the pod is terminated (issuing DELETE on exit as a belt-and-suspenders
    guarantee).

Required env:
  RUNPOD_API_KEY   RunPod v2 API bearer token
  DIST_URL         Public HTTPS base URL serving the binaries (e.g. from
                   /var/tmp/opencode/serve_dist.sh)
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.request
import uuid

BASE = "https://api.runpod.io/v2"
UA = "cryptanalysis-ecc2k130-l12/1.0"
DEFAULT_IMAGE = "runpod/base:1.0.2-ubuntu2404"

# (cloud, gpu_id, cuda_versions, price_hint)
CANDIDATES = [
    ("COMMUNITY", "NVIDIA GeForce RTX 5090", ["13.4"], "$0.69/hr"),
    ("SECURE", "NVIDIA RTX PRO 4500 Blackwell", ["13.2"], "$0.72/hr"),
    ("SECURE", "NVIDIA GeForce RTX 5090", ["13.2"], "$1.39/hr"),
]


def call(method: str, path: str, body=None):
    key = os.environ.get("RUNPOD_API_KEY")
    if not key:
        raise SystemExit("RUNPOD_API_KEY is not set")
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(
        BASE + path,
        data=data,
        method=method,
        headers={
            "Authorization": "Bearer " + key,
            "User-Agent": UA,
            **({"Content-Type": "application/json"} if data is not None else {}),
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=60) as resp:
            raw = resp.read()
            return resp.status, (json.loads(raw) if raw else {})
    except urllib.error.HTTPError as exc:
        raw = exc.read().decode(errors="replace")
        try:
            return exc.code, json.loads(raw)
        except ValueError:
            return exc.code, {"message": raw[:500]}


def build_startup_script(dist_url: str, bins: list[str], extra_cmds: str) -> str:
    dist_url = dist_url.rstrip("/")
    dl_lines = "\n".join(
        f'curl -fsSL "{dist_url}/{b}" -o "/tmp/l12/{b}" && chmod +x "/tmp/l12/{b}"'
        for b in bins
    )
    return f"""set -euo pipefail
mkdir -p /tmp/l12
echo "=== RUNPOD ELLIPTIC-NET L1/2 VERIFICATION START $(date -u +%Y-%m-%dT%H:%M:%SZ) ==="
nvidia-smi --query-gpu=name,driver_version,memory.total,compute_cap --format=csv
echo "=== Downloading binaries from {dist_url} ==="
{dl_lines}
ls -lh /tmp/l12
{extra_cmds}
echo "=== RUNPOD ELLIPTIC-NET L1/2 VERIFICATION COMPLETE $(date -u +%Y-%m-%dT%H:%M:%SZ) ==="
"""


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--dist-url", default=os.environ.get("DIST_URL", ""),
                    help="Public HTTPS URL serving the CUDA binaries")
    ap.add_argument("--bins", default="ecdlp-net131,ecdlp-gate,ecdlp-test,ecdlp-bench",
                    help="Comma-separated binary names to fetch from DIST_URL")
    ap.add_argument("--image", default=DEFAULT_IMAGE)
    ap.add_argument("--max-minutes", type=int, default=15,
                    help="Hard timeout before deleting the pod in --wait mode")
    ap.add_argument("--wait", action="store_true",
                    help="Wait for pod to finish, dump logs, and ensure pod is deleted")
    ap.add_argument("--dry-run", action="store_true",
                    help="Print the pod payload without calling RunPod")
    ap.add_argument("--receipt", default="",
                    help="Path to write JSON receipt")
    args = ap.parse_args()

    if not args.dist_url:
        raise SystemExit("Provide --dist-url or set DIST_URL")

    bins = [b.strip() for b in args.bins.split(",") if b.strip()]
    extra_cmds = """
echo "=== 1. ecdlp-gate (ECC2K-130 CM split + ecdb anchor) ==="
/tmp/l12/ecdlp-gate 0
echo "=== 2. ecdlp-test (Section 6.4 auxiliary-prime phase sum verification) ==="
/tmp/l12/ecdlp-test 0
echo "=== 3. ecdlp-bench (Section 6.4 phase sum throughput, a=3 L=256) ==="
/tmp/l12/ecdlp-bench 0 3 256 10 256
echo "=== 4. ecdlp-net131 (GF(2^131) rank-2 elliptic net + Omega verify & bench) ==="
/tmp/l12/ecdlp-net131 --verify --device 0
/tmp/l12/ecdlp-net131 --bench --seconds 2.0 --device 0
/tmp/l12/ecdlp-net131 --probe-range 0x20000000000000000123456789abc0000:1000000 --target-k 0x20000000000000000123456789abcdef1 --device 0
/tmp/l12/ecdlp-net131 --probe-range 0:100000000 --device 0
""".strip()

    script = build_startup_script(args.dist_url, bins, extra_cmds)
    name = f"ecc2k130-l12-verify-{time.strftime('%m%d%H%M')}-{uuid.uuid4().hex[:6]}"

    if args.dry_run:
        print(json.dumps({
            "name": name,
            "image": args.image,
            "candidates": CANDIDATES,
            "bins": bins,
            "script": script,
        }, indent=2))
        return 0

    created = None
    chosen = None
    for cloud, gpu_id, cuda_vers, price in CANDIDATES:
        body = {
            "name": name,
            "image": args.image,
            "cloud": cloud,
            "gpu": {
                "id": gpu_id,
                "count": 1,
                "allowedCudaVersions": cuda_vers,
            },
            "disk": 20,
            "entrypoint": ["bash", "-c"],
            "cmd": [script],
            "restarts": {
                "policy": "NEVER",
                "terminateOnExit": True,
            },
        }
        print(f"Trying {cloud} {gpu_id} ({price}, cuda={cuda_vers})...", flush=True)
        code, resp = call("POST", "/pods", body)
        if code < 400 and isinstance(resp, dict) and resp.get("id"):
            created = resp
            chosen = (cloud, gpu_id, cuda_vers, price)
            print(f"Created pod {resp['id']} ({name}) on {cloud} {gpu_id} @ {price}", flush=True)
            break
        print(f"  rejected HTTP {code}: {str(resp)[:260]}", flush=True)

    if created is None:
        print("No Blackwell candidate available right now.", file=sys.stderr)
        return 2

    pid = created["id"]
    receipt = {
        "launched_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "pod_id": pid,
        "name": name,
        "chosen": chosen,
        "dist_url": args.dist_url,
        "bins": bins,
        "create_response": created,
    }

    if args.wait:
        deadline = time.time() + args.max_minutes * 60
        last_status = None
        logs_text = ""
        try:
            while time.time() < deadline:
                st, pod = call("GET", f"/pods/{pid}")
                if st == 404:
                    print("Pod already terminated (404).", flush=True)
                    last_status = "TERMINATED"
                    break
                cur = pod.get("status") if isinstance(pod, dict) else None
                if cur != last_status:
                    print(f"[{time.strftime('%H:%M:%S')}] pod {pid} status={cur}", flush=True)
                    last_status = cur
                lst, lresp = call("GET", f"/pods/{pid}/logs")
                if lst == 200:
                    cur_logs = lresp if isinstance(lresp, str) else json.dumps(lresp)
                    if len(cur_logs) > len(logs_text):
                        print(cur_logs[len(logs_text):], end="", flush=True)
                        logs_text = cur_logs
                if cur in ("EXITED", "TERMINATED", "FAILED") or "VERIFICATION COMPLETE" in logs_text:
                    break
                time.sleep(10)
        finally:
            # Always clean up the verification pod so it cannot keep billing.
            dc, dresp = call("DELETE", f"/pods/{pid}")
            print(f"\nCleanup DELETE /pods/{pid} -> HTTP {dc}", flush=True)
            receipt["final_status"] = last_status
            receipt["delete_http"] = dc
            receipt["logs"] = logs_text

    if args.receipt:
        os.makedirs(os.path.dirname(os.path.abspath(args.receipt)), exist_ok=True)
        with open(args.receipt, "w") as fh:
            json.dump(receipt, fh, indent=2)
            fh.write("\n")
        print(f"Wrote receipt: {args.receipt}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
