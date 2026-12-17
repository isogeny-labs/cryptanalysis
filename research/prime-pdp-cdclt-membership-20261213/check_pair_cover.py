"""Replay the standalone counting proof with the repository's Lean release."""

import os
from pathlib import Path
import subprocess
import tempfile


def main():
    here = Path(__file__).resolve().parent
    version = subprocess.check_output(["lean", "--version"], cwd=here, text=True)
    if "version 4.34.1," not in version:
        raise RuntimeError(f"unexpected Lean version {version}")
    print(version.strip(), flush=True)
    with tempfile.TemporaryDirectory() as out:
        subprocess.run(
            ["lean", "-DwarningAsError=true", "-o", str(Path(out) / "PairCover.olean"),
             "PairCover.lean"], cwd=here, check=True,
        )
        subprocess.run(
            ["leanchecker", "--fresh", "--verbose", "PairCover"], cwd=here,
            env={**os.environ, "LEAN_PATH": out}, check=True,
        )
    print("Pair-cover counting lemmas verified")


if __name__ == "__main__":
    main()
