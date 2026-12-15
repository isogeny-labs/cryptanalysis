namespace Site199

-- At either child the endpoint substitution increases the available budget.
theorem upper (x q a r : Int) (h : x ≤ q) (s : 0 ≤ a)
    (feasible : 0 ≤ r + a * x) : 0 ≤ r + a * q := by
  have h' := Int.mul_le_mul_of_nonneg_left h s
  omega

theorem lower (x q a r : Int) (h : ¬ x ≤ q) (s : a ≤ 0)
    (feasible : 0 ≤ r + a * x) : 0 ≤ r + a * (q + 1) := by
  have h' := Int.mul_le_mul_of_nonneg_left (show q + 1 ≤ x by omega)
    (show 0 ≤ -a by omega)
  simp only [Int.neg_mul] at h'
  omega

-- Membership in both candidate supports forces the site exactly once.
theorem forced (nine sixteen other : Nat)
    (required : nine + sixteen = 1) (capacity : nine + sixteen + other ≤ 1) :
    nine + sixteen + other = 1 ∧ other = 0 := by
  omega

#print axioms upper
#print axioms lower
#print axioms forced
end Site199
