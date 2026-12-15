namespace LowMisses

-- An integer count is covered by the two children of a split.
theorem split (n q : Int) : n ≤ q ∨ q + 1 ≤ n := by
  omega

-- Every entry outside the common lows has enough charge. For any
-- adjustments respecting the path, the leaf bound cannot be negative.
theorem budget (base actual bound : Int)
    (charged : 16 * 10000000 ≤ base + actual)
    (path : actual ≤ bound) : 0 ≤ base - 16 * 10000000 + bound := by
  omega

-- r lows miss at least two large selections. Each consumes one extra
-- miss, leaving at most K - 2 - r for the degree-ten entries.
theorem remaining (K n r h : Nat) (size : K = 4 ∨ K = 5)
    (rows : K + n + r = 20) (misses : n + 2 * r + h ≤ 18)
    (excluded : n < 20 - K) :
    1 ≤ r ∧ r + h ≤ K - 2 ∧ h ≤ 2 ∧
    (K = 4 → 14 ≤ n ∧ n ≤ 15 ∧ h ≤ 1) ∧
    (K = 5 → 12 ≤ n ∧ n ≤ 14) := by
  omega

#print axioms split
#print axioms budget
#print axioms remaining
end LowMisses
