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
Host wrx90, shell 3708850, /home/adamburan/work/.T821. cd "$w";for a in 12 15;do (for i in "$a" "$((a+1))" "$((a+2))";do exp compute -- ../.T792/env/bin/python -B reduce38.py $i >"rd$i.log" 2>&1;done) & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
