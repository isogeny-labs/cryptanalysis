# Resume T-821
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check underpriced high and low extensions by projection.
## Spec
suite/research/multiset_seven_high_20261214/protocol.txt on research/multiset-seven-high-20261214, draft #2902.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T821.
## Next steps
From suite/research/multiset_seven_high_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3702481, /home/adamburan/work/.T821. cd ../multiset_forced_20261214;exp compute -- python3 -B "$w/../.T818/checkstronger.py" stronger4-32.json 16 4096 1024 1 2048 2 >"$w/verified32.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
