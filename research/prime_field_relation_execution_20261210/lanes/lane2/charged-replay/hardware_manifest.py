#!/usr/bin/env python3
"""Record the execution environment; reporting glue only, no mathematical computation."""
import json
import os
import platform
import shutil
import subprocess
from pathlib import Path


def run(command):
    try:
        return subprocess.run(
            command, check=False, text=True, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, timeout=10,
        ).stdout.strip()
    except Exception as exc:
        return f"unavailable: {type(exc).__name__}: {exc}"


def read(path):
    try:
        return Path(path).read_text().strip()
    except OSError:
        return "unknown"


def main():
    cpuinfo = read("/proc/cpuinfo")
    model = next((line.split(":", 1)[1].strip() for line in cpuinfo.splitlines() if line.startswith("model name")), "unknown")
    vendor = next((line.split(":", 1)[1].strip() for line in cpuinfo.splitlines() if line.startswith("vendor_id")), "unknown")
    manifest = {
        "schema": "prime-field-lane2-charged-replay-hardware/v1",
        "timing_role": "L0 exploratory only; no isolation tier or speedup claim",
        "cpu": {
            "vendor": vendor,
            "reported_model": model,
            "microarchitecture": "unknown unless independently identified by lscpu output",
            "architecture": platform.machine(),
            "exposed_logical_cpus": os.cpu_count(),
            "allowed_affinity": run(["taskset", "-pc", str(os.getpid())]),
            "lscpu": run(["lscpu"]),
            "memory_technology": "unknown",
            "memory_speed_and_channels": "unknown",
        },
        "os": {
            "platform": platform.platform(),
            "kernel": platform.release(),
            "virtualization": run(["systemd-detect-virt"]),
        },
        "cgroup": {
            "self": read("/proc/self/cgroup"),
            "cpu_max": read("/sys/fs/cgroup/cpu.max"),
            "memory_max": read("/sys/fs/cgroup/memory.max"),
            "cpuset_effective": read("/sys/fs/cgroup/cpuset.cpus.effective"),
            "mems_effective": read("/sys/fs/cgroup/cpuset.mems.effective"),
            "cpu_stat": read("/sys/fs/cgroup/cpu.stat"),
        },
        "memory": read("/proc/meminfo")[:12000],
        "numa": run(["numactl", "--show"]) if shutil.which("numactl") else "numactl unavailable; no NUMA locality claim",
        "toolchain": {
            "rustc": run(["rustc", "--version", "--verbose"]),
            "cargo": run(["cargo", "--version"]),
            "python": platform.python_version(),
        },
        "worker": {
            "experiment_threads": 1,
            "selected_affinity": "CPU 0 for the measured panel; placement only, not reservation",
            "paid_cloud": False,
            "cpu_reservation": "none",
            "co_runners": "not controlled; wall timing remains L0 exploratory",
        },
    }
    output = Path(__file__).parent / "hardware.json"
    output.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    print(f"wrote {output}")


if __name__ == "__main__":
    main()
