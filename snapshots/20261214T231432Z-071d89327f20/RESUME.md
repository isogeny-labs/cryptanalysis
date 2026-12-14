# Resume T-837
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test the remaining two packs by branching on full selections.
## Spec
suite/research/multiset_low_misses_20261214/protocol.txt on research/multiset-low-misses-20261214, draft #2910.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T837.
## Next steps
From suite/research/multiset_low_misses_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 607669, /home/adamburan/work/.T837. set -e;cd "$w/../.T824";f=mode12-1-0-119-12;exp compute -- ../.T792/env/bin/python -B anchorscip.py 1 1 0 12 "$f" 19,17 >"solve-$f-1.log" 2>&1;if test -s "mixed1-0-1-$f";then exp compute -- ../.T792/env/bin/python -B facefill.py 1 0 1 "$f" >"fill-$f-1.log" 2>&1;fi
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
