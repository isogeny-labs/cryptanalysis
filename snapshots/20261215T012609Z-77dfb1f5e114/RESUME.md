# Resume T-852
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test full selections for both four-support families and the exchange at five.
## Spec
suite/research/multiset_full_interval_20261214/protocol.txt on research/multiset-full-interval-20261214, draft #2920.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T852.
## Next steps
From suite/research/multiset_full_interval_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1449128, /home/adamburan/work/.T852. set -e;cd ../multiset_completion_20261214;x="$w/export82";mkdir "$x";cp "$w/../.T849/answer82" "$x/assignments.txt";cp -r "$w/../.T801/maps" "$x/raw";exp build -- g++ -std=c++17 -O3 ../multiset_scaled_20261214/degree9.cpp -o "$x/degree9";exp compute -- python3 -B ../multiset_balance_20261214/synthesize.py "$x/raw" "$x/assignments.txt" 19;exp compute -- python3 -B -c "from test_completion import audit,Path;d=Path(\"$x\");audit(d/\"raw\",d/\"degree9\")";for i in {0..11};do cp -r "$x/raw" "$x/s$i";exp compute -- python3 -B ../multiset_exchange_20261214/sparse.py "$x/s$i" "$x/assignments.txt" 19 2000 "$i" >"$x/$i.log" 2>&1 & if ((i%4==3));then wait;fi;done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
