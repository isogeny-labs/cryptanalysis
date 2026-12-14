# Resume T-824
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Classify the omitted triples and check quota certificates.
## Spec
suite/research/multiset_omissions_20261214/protocol.txt on research/multiset-omissions-20261214, draft #2905.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T824.
## Next steps
From suite/research/multiset_omissions_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3833004, /home/adamburan/work/.T824. cd "$w";for a in 1 2;do (exp compute -- ../.T792/env/bin/python -B scip.py 0 $a 1 12 >"scip$a.log" 2>&1;if test -s mixed$a-1-0;then exp compute -- ../.T792/env/bin/python -B fill.py $a 1 0 >"fill$a.log" 2>&1;fi)& done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
