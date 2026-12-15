namespace Universal

-- A filtered map and its filtered inverse induce identical thresholds.
theorem threshold (A B : Nat → Prop) (a b : Nat)
    (left : ∀ i, A i ↔ a ≤ i) (right : ∀ i, B i ↔ b ≤ i)
    (forward : ∀ i, A i → B i) (backward : ∀ i, B i → A i) :
    a = b := by
  apply Nat.le_antisymm
  · exact (left b).mp (backward b ((right b).mpr (Nat.le_refl b)))
  · exact (right a).mp (forward a ((left a).mpr (Nat.le_refl a)))

-- The new z is a scalar times the old z plus a plain affine function.
theorem inverse {R : Type} [Add R] [Sub R] [Mul R] (a b : R)
    (undo : ∀ x : R, b * (a * x) = x)
    (cancel : ∀ x y : R, x + y - y = x) (z l : R) :
    b * (a * z + l - l) = z := by rw [cancel, undo]

theorem classes : 13^5 + 13^4 + 13^3 + 13^2 + 13 + 1 = 402234 := by decide
end Universal
#print axioms Universal.threshold
#print axioms Universal.inverse
#print axioms Universal.classes
