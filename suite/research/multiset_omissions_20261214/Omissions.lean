namespace Omissions

-- Scores are in sixths. Each deficient row loses at least two.
theorem deficit (loss low : Nat) (cap : loss ≤ 9)
    (rows : 2 * low + 6 ≤ loss) : low ≤ 1 := by
  omega

-- Subtract the counts of full doubles on each edge. Pair counts cancel.
theorem cycle (a b c u v w x y z : Int)
    (ab : a = u - v + x) (bc : b = v - w + y)
    (ca : c = w - u + z) : a + b + c = x + y + z := by
  omega

-- A negative signed adjustment converts a residual into an upper bound.
theorem quota (charge price count limit : Int) (neg : price < 0)
    (budget : 0 ≤ charge + price * count)
    (gap : charge + price * limit < 0) : count < limit := by
  by_cases h : count < limit
  · exact h
  have hle : limit ≤ count := by omega
  have hmul := Int.mul_le_mul_of_nonpos_left (Int.le_of_lt neg) hle
  omega

#print axioms deficit
#print axioms cycle
#print axioms quota
end Omissions
