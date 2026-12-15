namespace Qbudget

-- The two thresholds bracket the minimum category at any budget.
theorem frontier (k low high : Nat) (order : low ≤ high) :
    (high ≤ k ∧ low ≤ k) ∨ (low ≤ k ∧ k < high) ∨ (k < low ∧ k < high) := by
  omega

theorem linear (a n k : Nat) (dim : a ≤ n) :
    (n ≤ a+k ↔ n-a ≤ k) ∧ a+(n-a) = n := by omega

-- Moving a direction from the linear equations to the surviving
-- variables increases the scaled quadratic bound by 2*r+4.
def cost (vars r : Nat) := 6*(vars-r)+(r+1)*(r+2)
theorem monotone (vars r s : Nat) (positive : 1 ≤ r) (h : r ≤ s) :
    cost vars r ≤ cost vars s := by
  induction s with
  | zero => omega
  | succ i ih =>
    by_cases hi : r ≤ i
    · apply Nat.le_trans (ih hi)
      unfold cost
      have eq : (i+1+1)*(i+1+2) = (i+1)*(i+2)+2*i+4 := by
        simp only [Nat.mul_add, Nat.add_mul, Nat.one_mul, Nat.mul_one, Nat.mul_two, Nat.two_mul]
        omega
      omega
    · have : r = i+1 := by omega
      rw [this]
      exact Nat.le_refl _

theorem equations (vars r s l q : Nat) (positive : 1 ≤ r) (h : r ≤ s)
    (lines : vars ≤ s+l) (span : (s+1)*(s+2) ≤ 6*q) :
    cost vars r ≤ 6*(l+q) := by
  apply Nat.le_trans (monotone vars r s positive h)
  unfold cost
  omega

end Qbudget
#print axioms Qbudget.frontier
#print axioms Qbudget.linear
#print axioms Qbudget.monotone
#print axioms Qbudget.equations
