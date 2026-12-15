namespace Extension

-- The selected rows have high, middle and low pivots. Only the last
-- two types can contribute at the target degree.
theorem capacity (n gap h m l gain hi both : Nat)
    (pivots : h + m + l ≤ n)
    (upper : gap ≤ m + min (3*l) gain)
    (first : hi ≤ h) (second : both ≤ h + m) :
    gap ≤ n - hi + min (2 * (n - both)) (gain - (gain + 2) / 3) := by
  omega

-- A projected rank r bounds the number selected in every independent
-- class. Aggregate the class inequalities, allowing z zero rows.
def cap (r : Nat) (sizes : List Nat) : Nat :=
  (sizes.map (fun s => min s r)).sum

theorem packing (r z n : Nat) (classes : List (Nat × Nat))
    (localBound : ∀ p ∈ classes, p.1 ≤ p.2 ∧ p.1 ≤ r)
    (cover : n ≤ z + (classes.map Prod.fst).sum) :
    n ≤ z + cap r (classes.map Prod.snd) := by
  have h : (classes.map Prod.fst).sum ≤ cap r (classes.map Prod.snd) := by
    clear cover
    induction classes with
    | nil => exact Nat.le_refl _
    | cons p ps ih =>
      have hp := localBound p (by simp)
      have tail := ih (fun q hq => localBound q (by simp [hq]))
      simp only [cap, List.map_cons, List.sum_cons] at tail ⊢
      exact Nat.add_le_add (by omega) tail
  exact Nat.le_trans cover (Nat.add_le_add_left h z)

end Extension
#print axioms Extension.capacity
#print axioms Extension.packing
