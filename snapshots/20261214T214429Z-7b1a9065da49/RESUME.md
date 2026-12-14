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
Host wrx90, shell 3747704, /home/adamburan/work/.T821. cd "$w";exp build -- g++ -O3 -march=native -shared -fPIC tri.cpp -o tri.so && cd ../.T816;for i in 20 21;do exp compute -- ../.T792/env/bin/python "$w/triple.py" ../.T797 5 $i 1 2 16 32 256 1024 2048 4096 >"$w/triple5-$i" 2>&1 & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
