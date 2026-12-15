namespace SevenLimit

-- K common lows, n seven-large lows, r remaining lows.
theorem misses (K n r h : Nat) (rows : K + n + r = 20)
    (budget : n + 2 * r + h ≤ 18) :
    22 ≤ n + 2 * K ∧ n + K ≤ 20 := by
  omega

theorem endpoint (K n r : Nat) (rows : K + n + r = 20)
    (excluded : n < 20 - K) : 1 ≤ r := by
  omega

-- If every low serves at least seven large fibers, the only surviving
-- pack size is four. The highs must then account for exactly two misses.
theorem remainder (K n h : Nat) (sizes : K = 4 ∨ K = 5)
    (allLow : K + n = 20) (budget : n + h = 18)
    (cut : K = 5 → n < 15) :
    K = 4 ∧ n = 16 ∧ h = 2 := by
  omega

#print axioms misses
#print axioms endpoint
#print axioms remainder
end SevenLimit
