namespace Nested

-- Coefficients of the linear auxiliary terms of a combination of
-- triangular equations. The diagonal is one and later rows may contribute.
theorem independent {F : Type} [Add F] [OfNat F 0] (zero : ∀ x : F, x + 0 = x)
    (k : Nat) (a tail : Nat → F)
    (vanishes : ∀ i, i < k → a i + tail i = 0)
    (triangular : ∀ i, i < k → (∀ j, i < j → j < k → a j = 0) → tail i = 0) :
    ∀ i, i < k → a i = 0 := by
  suffices h : ∀ d i, k ≤ i + d → i < k → a i = 0 from
    fun i hi => h k i (by omega) hi
  intro d
  induction d with
  | zero => intro i h hi; omega
  | succ d ih =>
    intro i h hi
    have ht := triangular i hi (fun j hj hjk => ih j (by omega) hjk)
    have hz := vanishes i hi
    rw [ht, zero] at hz
    exact hz

def columns (k : Nat) := (k + 4) * (k + 5) / 2

theorem lower (k rank nullity : Nat)
    (dimension : rank + nullity = columns k)
    (equations : k ≤ nullity) (fullRank : 54 ≤ rank) : 7 ≤ k := by
  apply Classical.byContradiction
  intro h
  have cases : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 ∨ k = 5 ∨ k = 6 := by omega
  rcases cases with h|h|h|h|h|h|h <;> subst k <;> simp [columns] at dimension <;> omega

end Nested
#print axioms Nested.independent
#print axioms Nested.lower
