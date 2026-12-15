namespace QuadraticGrid

theorem width (a : Nat) (capacity : 455 ≤ (3+a+1)*(3+a+2)/2) : 26 ≤ a := by
  apply Classical.byContradiction
  intro h
  have m := Nat.mul_le_mul (show 3+a+1 ≤ 29 by omega) (show 3+a+2 ≤ 30 by omega)
  omega

theorem degree (d : Nat)
    (capacity : 455 ≤ (2*d+1)*(2*d+2)*(2*d+3)/6) : 6 ≤ d := by
  apply Classical.byContradiction
  intro h
  have m := Nat.mul_le_mul
    (Nat.mul_le_mul (show 2*d+1 ≤ 11 by omega) (show 2*d+2 ≤ 12 by omega))
    (show 2*d+3 ≤ 13 by omega)
  omega

theorem sharp (m k : Nat) (lo : 398 ≤ m) (hi : m ≤ 429)
    (rank : Nat → Nat) (bound : ∀ j, rank j ≤ 30*j)
    (attain : rank k = m) (size : k = (m+29)/30) :
    (k = 14 ∨ k = 15) ∧ (∀ j, rank j = m → k ≤ j) := by
  constructor
  · omega
  · intro j hj
    have h := bound j
    omega

-- Two levels of reduction, first degree then the rejected quadratics.
theorem normalize {P : Type} (deg : P → Nat) (rel : P → P → Prop)
    (trans : ∀ x y z, rel x y → rel y z → rel x z)
    (normal : P → Prop)
    (finish : ∀ x, deg x ≤ 2 → ∃ y, rel x y ∧ normal y)
    (step : ∀ x, 2 < deg x → ∃ y, rel x y ∧ deg y < deg x)
    (x : P) : ∃ y, rel x y ∧ normal y := by
  induction h : deg x using Nat.strongRecOn generalizing x with
  | ind n ih =>
    by_cases small : n ≤ 2
    · exact finish x (by omega)
    · obtain ⟨y, hxy, hy⟩ := step x (by omega)
      obtain ⟨z, hyz, hz⟩ := ih (deg y) (by omega) y rfl
      exact ⟨z, trans x y z hxy hyz, hz⟩

end QuadraticGrid

#print axioms QuadraticGrid.width
#print axioms QuadraticGrid.degree
#print axioms QuadraticGrid.sharp
#print axioms QuadraticGrid.normalize
