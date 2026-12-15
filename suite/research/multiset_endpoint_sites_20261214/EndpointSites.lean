namespace EndpointSites

-- Replacing the pair (7,14) with (6,15) preserves site membership.
theorem exchange (a b c d rest : Prop) (same : (a ∨ b) ↔ (c ∨ d)) :
    ((a ∨ b) ∨ rest) ↔ ((c ∨ d) ∨ rest) := by rw [same]

-- The common sites of the two alternatives are forced in every pack.
theorem forced (base left right selected : Prop)
    (cases : (base ∨ left → selected) ∨ (base ∨ right → selected))
    (site : base ∨ (left ∧ right)) : selected := by
  rcases cases with h | h
  · exact h (site.imp_right And.left)
  · exact h (site.imp_right And.right)

theorem interior (f : Nat) (prior : 6 ≤ f ∧ f ≤ 11)
    (exclusion : f ≠ 6 ∧ f ≠ 11) : 7 ≤ f ∧ f ≤ 10 := by omega

#print axioms exchange
#print axioms forced
#print axioms interior
end EndpointSites
