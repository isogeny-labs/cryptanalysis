namespace Macaulay

-- Successively adjoining rows can raise rank by at most one per row.
theorem complement (W r c : Nat) (ranks : Nat → Nat)
    (base : ranks 0 = r)
    (step : ∀ j, ranks (j+1) ≤ ranks j + 1)
    (full : ranks c = W) : W - r ≤ c := by
  have bound : ∀ i, ranks i ≤ r + i := by
    intro i
    induction i with
    | zero => simp [base]
    | succ i ih =>
      have := step i
      omega
  have := bound c
  omega

theorem deficiency (products rank syzygies width cubics : Nat)
    (nullity : rank + syzygies = products)
    (span : rank + cubics = width) :
    cubics + products = width + syzygies ∧
    (cubics = 0 ↔ width + syzygies = products) := by omega

-- The length sandwich forces equality of every homogeneous layer.
theorem layers (a b c x y z : Nat)
    (h1 : a ≤ x) (h2 : b ≤ y) (h3 : c ≤ z)
    (total : x + y + z ≤ a + b + c) :
    a = x ∧ b = y ∧ c = z := by omega

end Macaulay
#print axioms Macaulay.complement
#print axioms Macaulay.deficiency
#print axioms Macaulay.layers
