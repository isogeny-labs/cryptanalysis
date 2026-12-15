namespace Support14

-- Each of the r other lows consumes at least two of eighteen misses.
theorem minimumCount (k n r h : Nat) (size : k + n + r = 20)
    (misses : n + 2 * r + h ≤ 18) : 22 ≤ 2 * k + n := by
  omega

-- Excluding equality leaves fewer lows that can miss at least two fibers.
theorem support14 (k n r h : Nat) (size : k + n + r = 20)
    (misses : n + 2 * r + h ≤ 18) (exception : 2 * k + n ≠ 22)
    (nonempty : 1 ≤ r) :
    23 ≤ 2 * k + n ∧ r + 3 ≤ k ∧
    (k = 4 → n = 15 ∧ r = 1) ∧ (k = 5 → 13 ≤ n ∧ n ≤ 14) := by
  omega

-- At the minimum count all highs serve all large fibers. Every low
-- outside the common and seven-large groups then misses exactly two.
theorem endpoint (k n r h extra : Nat) (size : k + n + r = 20)
    (misses : n + 2 * r + h + extra = 18) (eq : 2 * k + n = 22) :
    h = 0 ∧ extra = 0 := by
  omega

#print axioms minimumCount
#print axioms support14
#print axioms endpoint
end Support14
