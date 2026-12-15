namespace AffineGrid

theorem width (a : Nat) (capacity : 455 ≤ 30+a) : 425 ≤ a := by omega

theorem degree (d : Nat)
    (capacity : 455 ≤ (d+1)*(d+2)*(d+3)/6) : 12 ≤ d := by
  apply Classical.byContradiction
  intro h
  have m := Nat.mul_le_mul
    (Nat.mul_le_mul (show d+1 ≤ 12 by omega) (show d+2 ≤ 13 by omega))
    (show d+3 ≤ 14 by omega)
  omega

-- Injective multiplication into functions on one site forces degree ≥ 12.
theorem singleton (d : Nat)
    (bound : d ≤ 12 → (13-d)*(14-d)*(15-d)/6 ≤ 1) : 12 ≤ d := by
  apply Classical.byContradiction
  intro h
  have b := bound (by omega)
  have m := Nat.mul_le_mul
    (Nat.mul_le_mul (show 2 ≤ 13-d by omega) (show 3 ≤ 14-d by omega))
    (show 4 ≤ 15-d by omega)
  omega

-- A function is determined by frame values and residuals off the frame.
theorem recover {S K C : Type} (frame : S → Prop) (eval : C → S → K)
    (add sub : K → K → K) (cancel : ∀ a b, add b (sub a b) = a)
    (y : S → K) (c : C) (fit : ∀ p, frame p → eval c p = y p)
    (p : S) [Decidable (frame p)] :
    (if frame p then eval c p else add (eval c p) (sub (y p) (eval c p))) = y p := by
  split
  · exact fit p (by assumption)
  · exact cancel _ _

end AffineGrid

#print axioms AffineGrid.width
#print axioms AffineGrid.degree
#print axioms AffineGrid.singleton
#print axioms AffineGrid.recover
