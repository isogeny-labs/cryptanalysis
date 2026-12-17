"""Offline byte provenance. No experiment code is imported or executed."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
REVISIONS = {
    2784: "d5de22230d14588dc707794180a1a4e50c306e05",
    2927: "9a2538b30f5f4aa13beccc2b2d97e970620734de",
    2929: "61d8543018cf4a46bccd717962c5988b108d8343",
    2932: "f67c9496acf4dd5e5b9b9a2838b4ede196b1e41f",
}
EXP = "experiments/nist-333-transfer-20261120"
SCOPE = ("research", "suite/examples", "suite/src/cryptanalysis/quartic_order.rs",
         "suite/src/cryptanalysis/quartic_order", EXP)
PIN = "3267874b8ecdd026fb03a971873370d95c949e3bbc0cd2114d2b77f15439c3a9"


def git(*args):
    env = dict(os.environ, GIT_NO_LAZY_FETCH="1", GIT_NO_REPLACE_OBJECTS="1",
               GIT_ALLOW_PROTOCOL="")
    return subprocess.check_output(["git", *args], cwd=ROOT, env=env)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inventory(rev):
    # ls-tree uses literal directory prefixes.
    tree = git("ls-tree", "-rz", rev, *SCOPE)
    files = {}
    for row in tree.split(b"\0")[:-1]:
        meta, path = row.decode().split("\t", 1)
        if path.startswith("research/") and not path.startswith(
                ("research/p224_", "research/quartic_rank_20261213/tape.bin")):
            continue
        if path.startswith("suite/examples/") and not path.startswith("suite/examples/p224_"):
            continue
        mode, kind, oid = meta.split()
        if mode not in ("100644", "100755") or kind != "blob":
            raise ValueError(f"unexpected mode for {path}")
        files[path] = (mode, oid)
    return files


def check_inputs(files, blobs):
    hashes = {path: digest(blobs[oid]) for path, (_, oid) in files.items()}
    artifacts = EXP + "/artifacts/"
    receipt = artifacts + "p224_tian_sign_obstruction.json"
    pins = json.loads(blobs[files[receipt][1]])["input_sha256"]
    if len(pins) != 36:
        raise ValueError("unexpected receipt size")
    for name, sha in pins.items():
        path = (EXP + "/" if name.endswith(".md") else artifacts) + name
        if hashes.get(path) != sha:
            raise ValueError(f"receipt mismatch {path}")
    for path, (_, oid) in files.items():
        if path.endswith(".rs"):
            for pin in re.findall(rb'"([a-f0-9]{64})"', blobs[oid]):
                if pin.decode() not in hashes.values():
                    raise ValueError(f"unmatched SHA-256 literal in {path}")


def build():
    blobs = {}
    rows = ["PRs\tmode\tblob\tsha256\tpath"]
    groups = {}
    for pr, rev in REVISIONS.items():
        if git("rev-parse", "--verify", rev + "^{commit}").decode().strip() != rev:
            raise ValueError(f"wrong revision for {pr}")
        rows.append(f"#{pr}\tcommit\t{rev}")
        files = inventory(rev)
        for path, (mode, oid) in files.items():
            if oid not in blobs:
                data = git("cat-file", "blob", oid)
                header = f"blob {len(data)}\0".encode()
                if hashlib.sha1(header + data).hexdigest() != oid:
                    raise ValueError(f"corrupt blob {oid}")
                blobs[oid] = data
            groups.setdefault((path, mode, oid), []).append(str(pr))
        check_inputs(files, blobs)
    for (path, mode, oid), prs in sorted(groups.items()):
        rows.append(f"{','.join(prs)}\t{mode}\t{oid}\t{digest(blobs[oid])}\t{path}")
    return ("\n".join(rows) + "\n").encode()


def compare(expected, actual):
    if expected != actual:
        diff = set(expected.splitlines()) ^ set(actual.splitlines())
        raise ValueError(f"inventory differs near {min(diff, default=b'order or duplicates')!r}")


def check_files(root, manifest, pr):
    for line in manifest.decode().splitlines()[1:]:
        if line.startswith("#"):
            continue
        prs, mode, _, sha, path = line.split("\t")
        if str(pr) not in prs.split(","):
            continue
        file = root / path
        if (file.resolve() != file or not file.is_file()
                or bool(file.stat().st_mode & 0o111) != (mode == "100755")
                or digest(file.read_bytes()) != sha):
            raise ValueError(f"missing or changed file {file}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--emit", action="store_true")
    parser.add_argument("--files", type=Path, help="also check an unpacked snapshot")
    parser.add_argument("--pr", type=int, choices=REVISIONS, default=2932)
    args = parser.parse_args()
    actual = build()
    if args.emit:
        sys.stdout.buffer.write(actual)
        return
    stored = (HERE / "inventory.tsv").read_bytes()
    compare(stored, actual)
    if digest(stored) != PIN:
        raise ValueError("inventory digest mismatch")
    if args.files:
        check_files(args.files.resolve(), stored, args.pr)
    print(f"4 Git snapshots match, {len(stored.splitlines()) - 5} file versions. Provenance only.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, subprocess.CalledProcessError, ValueError) as exc:
        sys.exit(str(exc))
