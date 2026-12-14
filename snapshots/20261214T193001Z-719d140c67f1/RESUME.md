# Resume T-808
## Goal
Improve 37–39 after #2891.
## Lead / hypothesis
Pin the restrictive high covers jointly with nineteen low rows, then fill residual memberships.
## Spec
suite/research/multiset_nineteen_20261214/protocol.txt on research/multiset-nineteen-20261214, draft #2894.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T808.
## Next steps
From suite/research/multiset_nineteen_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 2949518, /home/adamburan/work/.T808. exp compute -- python3 -B "$w/export.py" >"$w/export.log" && exp compute -- "$HOME/work/.T792/env/bin/python" -B "$w/compact.py"
## Stop and success conditions
Require all 57 rows to pass dual checks, 19 at cap nine and 38 at cap ten, before export.
