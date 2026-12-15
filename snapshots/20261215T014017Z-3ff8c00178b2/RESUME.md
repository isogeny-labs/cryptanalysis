# Resume T-852
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test full selections for both four-support families and the exchange at five.
## Spec
suite/research/multiset_full_interval_20261214/protocol.txt on research/multiset-full-interval-20261214, draft #2920.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T852.
## Next steps
From suite/research/multiset_full_interval_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1540712, /home/adamburan/work/.T852. cd "$w/../.T816";for p in 14,16,17,19:15:7 15,16,17,19:15:6 8,15,16,17:15:6 8,9,14,17:15:6 9,14,17,19:15:11 8,15,16,17:15:11 15,16,17,19:15:11 14,16,17,19:15:9 8,9,14,17:15:10 9,14,17,19:15:7 8,9,15,17:15:6 9,15,17,19:15:6 8,9,15,17:15:11 9,15,17,19:15:11;do exp compute -- ../.T792/env/bin/python -Bu "$w/spare.py" E ../.T797 4 "$p" 1 2 16 32 256 1024 2048 4096 >"$w/E$p.log" 2>&1 || tail -2 "$w/E$p.log";done
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
