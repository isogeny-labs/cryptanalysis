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
Host wrx90, shell 3791293, /home/adamburan/work/.T824. exp compute -- python3 -B -c "import omissions as a;m=list(map(int,open(\"$w/../.T816/p/masks\").read().split()));a.classify(m,(1,5,12),13);a.classify(m,(4,8,11),12)" >"$w/local.log" 2>&1;cd "$w/../.T821";exp compute -- python3 -B checkquota.py >checked3.log 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
