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
Host wrx90, shell 3739837, /home/adamburan/work/.T821. cd "$w";for i in 1 2;do (exp compute -- ../.T792/env/bin/python -B free.py $i >"free$i.log" 2>&1 && if [ -s free$i ];then exp compute -- ../.T792/env/bin/python -B freefill.py $i >"freefill$i.log" 2>&1;fi) & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
