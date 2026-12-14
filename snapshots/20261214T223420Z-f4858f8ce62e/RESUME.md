# Resume T-831
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check site 199 and continue the packing searches.
## Spec
suite/research/multiset_site_199_20261214/protocol.txt on research/multiset-site-199-20261214, draft #2908.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T831.
## Next steps
From suite/research/multiset_site_199_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 308395, /home/adamburan/work/.T831. cd "$w/../.T816";for sign in -1 1;do exp compute -- ../.T792/env/bin/python -B ../.T831/joint.py ../.T797 5 "$sign" 1 2 16 32 256 1024 2048 4096 >"$w/joint$sign.log" 2>&1 & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
