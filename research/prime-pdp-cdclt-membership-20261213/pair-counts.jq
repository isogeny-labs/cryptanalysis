# Post hoc check on the 60 exact misses, independent of the schedule ranking.
[.[].rows[] | select(.class == "exact-unsat")] as $misses
| ($misses | length) == 60 and all($misses[];
    ((.B-1)*(.B-2)/2) as $fixed
    | ((.B/2) | floor) as $half
    | (.theory_clauses | type) == "number"
      and (if .schedule == "all-pairs" then .theory_clauses >= $half*(.B-$half-1)
           elif .schedule == "12-0" then .theory_clauses == $fixed
           else .theory_clauses >= $fixed end))
