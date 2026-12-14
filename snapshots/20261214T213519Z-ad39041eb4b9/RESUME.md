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
Host wrx90, shell 3709918, /home/adamburan/work/.T821. cd ../../..;sha256sum -c suite/research/multiset_seven_high_20261214/parent.sha256 >"$w/bound.log" && exp compute -- bash suite/research/multiset_seven_high_20261214/check.sh "$w/fresh/data/data/data/data" >"$w/verified35.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
