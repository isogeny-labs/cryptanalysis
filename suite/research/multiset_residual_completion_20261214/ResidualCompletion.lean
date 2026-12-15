namespace ResidualCompletion

-- Six ticks per heavy site, at most three per omitted membership.
theorem heavy (paid : Nat) (budget : 58 * 6 ≤ paid + 9) :
    56 * 6 < paid := by
  omega

-- After one row skips all three frequent small fibers, every other
-- row serves all three. The row also needs the unique fiber-9 slot.
theorem forced (special frequent other miss3 miss6 miss7 : Nat)
    (rows : special + frequent + other = 14)
    (one : special = 1)
    (misses : special + miss3 = 1 ∧ special + miss6 = 1 ∧ special + miss7 = 1)
    (coverage : other ≤ miss3 + miss6 + miss7) : frequent = 13 := by
  omega

-- The weight bound for disjoint rows is strictly below twelve units.
theorem capacity (n total scale : Nat)
    (paid : n * scale ≤ total) (small : total < 12 * scale) :
    n ≤ 11 := by
  apply Nat.le_of_not_gt
  intro h
  have bound := Nat.mul_le_mul_right scale (show 12 ≤ n by omega)
  omega

#print axioms heavy
#print axioms forced
#print axioms capacity
end ResidualCompletion
