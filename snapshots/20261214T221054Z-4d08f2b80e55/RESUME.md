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
Host wrx90, shell 3995205, /home/adamburan/work/.T824. cd "$w";exp build -- g++ -O3 -shared -fPIC fprice.cpp -o fprice.so || exit;cd ../.T816;for sign in 1 -1;do exp compute -- ../.T792/env/bin/python -B "$w/full.py" ../.T797 5 $sign 1 2 16 32 256 1024 2048 4096 >"$w/full$sign.log" 2>&1 & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
