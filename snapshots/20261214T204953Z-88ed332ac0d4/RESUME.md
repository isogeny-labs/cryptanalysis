# Resume T-816
## Goal
Improve 37–39 after #2897.
## Lead / hypothesis
Test signed row prices after individual exclusions.
## Spec
suite/research/multiset_joint_20261214/protocol.txt on research/multiset-joint-20261214, draft #2897.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T816.
## Next steps
From suite/research/multiset_joint_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3504656, /home/adamburan/work/.T816. cd ../multiset_forced_20261214;exp compute -- python3 -B "$w/more6.py" six4-14.json >"$w/ok14" & p=$!;cd "$w";exp compute -- ../.T792/env/bin/python strong.py ../.T797 4 16 >case4-16 2>&1;wait "$p"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
