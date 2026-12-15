namespace Cascade

def cap (a b : Nat) : Nat → Nat
  | 0 => b
  | k+1 => cap a b k + (a+k)

theorem upper (L R : Nat → Nat)
    (linear : ∀ i, L (i+1) ≤ L i + 1)
    (quadratic : ∀ i, R (i+1) ≤ R i + L i) :
    ∀ k, L k ≤ L 0 + k ∧ R k ≤ cap (L 0) (R 0) k := by
  intro k
  induction k with
  | zero => simp [cap]
  | succ k ih =>
    constructor
    · have := linear k
      omega
    · rw [cap]
      exact Nat.le_trans (quadratic k) (Nat.add_le_add ih.2 ih.1)

theorem minimum (L R : Nat → Nat) (n h4 chosen actual : Nat)
    (linear : ∀ i, L (i+1) ≤ L i + 1)
    (quadratic : ∀ i, R (i+1) ≤ R i + L i)
    (substitution : R 1 ≤ h4)
    (excluded : ∀ i, i < chosen → cap (L 0) (R 0) i < n ∨ (i = 1 ∧ h4 < n))
    (full : n ≤ R actual) : chosen ≤ actual := by
  apply Nat.le_of_not_gt
  intro lt
  rcases excluded actual lt with h | ⟨h, defect⟩
  · exact Nat.not_lt_of_le (Nat.le_trans full (upper L R linear quadratic actual).2) h
  · subst actual
    exact Nat.not_lt_of_le (Nat.le_trans full substitution) defect

end Cascade
#print axioms Cascade.upper
#print axioms Cascade.minimum
