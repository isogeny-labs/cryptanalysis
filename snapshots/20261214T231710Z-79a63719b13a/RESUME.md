# Resume T-838
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Combine integer bounds on full and seven-large selection counts.
## Spec
suite/research/multiset_joint_counts_20261214/protocol.txt on research/multiset-joint-counts-20261214, draft #2911.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T838.
## Next steps
From suite/research/multiset_joint_counts_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 618938, /home/adamburan/work/.T838. set -e;cd ../../..;sha256sum -c suite/research/multiset_joint_counts_20261214/parent.sha256; (exp compute -- python3 -B ../.T816/seals.py;cd tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer) >"$w/tests.log" 2>&1;tail -6 "$w/tests.log";cd suite/research/multiset_joint_counts_20261214;set -e;root="$w/../.T831/fresh/data/data/data/data/data/data/data/data";bash ../multiset_low_misses_20261214/check.sh "$root" >"$w/parent.log" 2>&1;diff "$w/../.T837/final.log" "$w/parent.log";bash check.sh "$root" >"$w/final.log" 2>&1;cat "$w/first.log" "$w/controls.log" |diff - "$w/final.log";echo MATCH
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
