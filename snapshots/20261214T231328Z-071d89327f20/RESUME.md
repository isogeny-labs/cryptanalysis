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
Host wrx90, shell 601945, /home/adamburan/work/.T837. cd "$w/../.T816";for x in single:4:9,14,17,19 more:5:8,15,16,17 more:5:15,16,17,19;do IFS=: read -r script k p <<<"$x";exp compute -- ../.T792/env/bin/python -B "$w/$script.py" ../.T797 "$k" "$p" 1 2 16 32 256 1024 2048 4096 >"$w/$script$p.log" 2>&1 & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
