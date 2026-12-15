namespace FullCounts

-- The signed adjustment is one million on each full selection.
theorem interval (lower upper count : Int)
    (positive : 0 ≤ lower + 1000000 * count)
    (negative : 0 ≤ upper - 1000000 * count) :
    -(lower / 1000000) ≤ count ∧ count ≤ upper / 1000000 := by
  omega

-- Opposite adjustments cancel even when the two low rewards differ.
theorem cancel (lo hi bonus count : Int)
    (positive : 0 ≤ lo + bonus * count)
    (negative : 0 ≤ hi - bonus * count) :
    0 ≤ lo + hi := by
  omega

-- If the prices on either side cross the adjacent integer thresholds,
-- the number of full selections is determined.
theorem nine (lo hi count : Int)
    (positive : 0 ≤ lo + 1000000 * count)
    (negative : 0 ≤ hi - 1000000 * count)
    (a : lo < -8000000) (b : hi < 10000000) : count = 9 := by
  omega

#print axioms interval
#print axioms cancel
#print axioms nine
end FullCounts
