#!/usr/bin/env python3
"""Publish the local DP endpoint through a Cloudflare quick tunnel and point
the RunPod contributor pods at it.

Why this exists.  The contributor pods walk ECC2K-130 and POST their
distinguished points to this endpoint over HTTPS.  The endpoint is local
(127.0.0.1:8090), so it needs a public URL, and a *quick* tunnel is what
provides one: `cloudflared tunnel --url` mints a fresh
`*.trycloudflare.com` hostname every time it starts.  When that process
dies the hostname dies with it, and the pods keep walking while every
delivery fails -- which is exactly what happened on 2026-12-12, when the
pods' runs (40132, 40133) went silent at 21:28 while their walks
continued.

So the hostname has to be re-published *and* pushed into the pods'
environment.  This tool does both:

  publish   start (or reuse) the tunnel, print the hostname
  patch     PATCH the pods' ECC_API_URL and restart them
  sync      publish + patch, the usual entry point
  status    show the tunnel hostname and per-pod delivery state

It uses the RunPod REST v2 API (https://api.runpod.io/v2); v1 was retired
on 2026-11-15 and the repo's older launchers target it.

Environment:
  RUNPOD_API_KEY   RunPod API key (pod access scope)
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request

BASE = "https://api.runpod.io/v2"
UA = "cryptanalysis-ecc2k130-fleet/1.0"
TUNNEL_LOG = "/home/adamburan/runs/ecc2k130-dp-endpoint/tunnel.log"
LOCAL_URL = "http://127.0.0.1:8090"
HOSTNAME_RE = re.compile(r"https://([a-z0-9-]+\.trycloudflare\.com)")


def die(msg: str, code: int = 1) -> None:
    print(msg, file=sys.stderr)
    raise SystemExit(code)


def api(method: str, path: str, body=None):
    key = os.environ.get("RUNPOD_API_KEY")
    if not key:
        die("RUNPOD_API_KEY is not set")
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(
        BASE + path, data=data, method=method,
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
            return exc.code, raw[:400]
    except Exception as exc:  # network
        return -1, str(exc)[:300]


def _bare(host: str) -> str:
    """Accept a bare hostname or a full URL and return the hostname."""
    host = host.strip()
    for scheme in ("https://", "http://"):
        if host.startswith(scheme):
            host = host[len(scheme):]
    return host.rstrip("/").split("/")[0]


def tunnel_hostname() -> str | None:
    """The hostname of the running quick tunnel, from its log."""
    try:
        with open(TUNNEL_LOG, "r", errors="replace") as fh:
            text = fh.read()
    except OSError:
        return None
    found = HOSTNAME_RE.findall(text)
    return found[-1] if found else None


def start_tunnel() -> str:
    """Start the quick tunnel if it is not already serving, and return its
    hostname."""
    existing = tunnel_hostname()
    if existing:
        probe = subprocess.run(
            ["curl", "-s", "-m", "10", "-o", "/dev/null", "-w", "%{http_code}",
             f"https://{existing}/"],
            capture_output=True, text=True)
        if probe.stdout.strip() not in ("000", ""):
            return existing
        print("the recorded tunnel hostname is dead; restarting the tunnel", file=sys.stderr)

    os.makedirs(os.path.dirname(TUNNEL_LOG), exist_ok=True)
    with open(TUNNEL_LOG, "w") as out:
        subprocess.Popen(
            ["cloudflared", "--no-autoupdate", "tunnel", "--url", LOCAL_URL,
             "--metrics", "127.0.0.1:20242"],
            stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
    for _ in range(60):
        time.sleep(1)
        host = tunnel_hostname()
        if host:
            return host
    die("the tunnel did not publish a hostname within 60 s")


def pods_with_walk():
    status, body = api("GET", "/pods")
    if status != 200:
        die(f"cannot list pods: {status} {body}")
    out = []
    for pod in body.get("pods") or []:
        env = pod.get("env") or {}
        if "ECC_API_URL" in env and "ecc2k130" in (pod.get("name") or ""):
            out.append(pod)
    return out


def patch(pods, hostname: str, restart: bool = True) -> int:
    url = f"https://{hostname}"
    failures = 0
    for pod in pods:
        pid = pod.get("id")
        env = dict(pod.get("env") or {})
        if env.get("ECC_API_URL") == url:
            # Already correct.  Never restart a pod for an unchanged env:
            # that would interrupt a live walk for nothing.
            print(f"{pod.get('name')}: already pointed at {url}")
            continue
        env["ECC_API_URL"] = url
        st, resp = api("PATCH", f"/pods/{pid}", {"env": env})
        ok = st in (200, 201)
        note = ""
        if ok and restart:
            # The env only reaches the container on a restart.
            ast, aresp = api("POST", f"/pods/{pid}/action", {"action": "restart"})
            ok = ast in (200, 201)
            note = "  restarted" if ok else f"  RESTART FAILED {str(aresp)[:120]}"
        print(f"{pod.get('name')} ({pid}): ECC_API_URL -> {url}  "
              f"{'ok' if ok else 'FAILED ' + str(resp)[:160]}{note}")
        if not ok:
            failures += 1
    return failures


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("action", choices=["publish", "patch", "sync", "status"])
    ap.add_argument("--hostname", help="use this hostname instead of minting one")
    ap.add_argument("--no-restart", action="store_true",
                    help="patch the env without restarting the pods")
    args = ap.parse_args()

    if args.action == "publish":
        host = _bare(args.hostname) if args.hostname else start_tunnel()
        print(host)
        return 0

    if args.action == "status":
        host = tunnel_hostname()
        print(f"tunnel hostname: {host or 'none'}")
        if host:
            probe = subprocess.run(
                ["curl", "-s", "-m", "10", "-o", "/dev/null", "-w", "%{http_code}",
                 f"https://{host}/"], capture_output=True, text=True)
            print(f"tunnel reachability: HTTP {probe.stdout.strip()}")
        for pod in pods_with_walk():
            env = pod.get("env") or {}
            print(f"pod {pod.get('name')} [{pod.get('status')}] "
                  f"ECC_API_URL={env.get('ECC_API_URL')}")
        return 0

    host = _bare(args.hostname) if args.hostname else start_tunnel()
    print(f"tunnel: https://{host}")
    failures = patch(pods_with_walk(), host, restart=not args.no_restart)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
