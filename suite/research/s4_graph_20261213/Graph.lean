namespace QuadGraph

theorem weight (a b c j d : Nat) (bound : a+b+c+j ≤ d) :
    a+b+c+2*j ≤ 2*d := by omega

-- old and lifted express whether all functions can be interpolated
-- through a given degree. The cutoffs are one more than that degree.
theorem cutoff (old lifted : Nat → Prop) (r s : Nat)
    (oldLeast : ∀ d, old d ↔ r ≤ d)
    (newLeast : ∀ d, lifted d ↔ s ≤ d)
    (embed : ∀ d, old d → lifted d)
    (substitute : ∀ d, lifted d → old (2*d)) :
    s+1 ≤ r+1 ∧ r+1 ≤ 2*(s+1)-1 := by
  have h := (newLeast r).mp (embed r ((oldLeast r).mpr (Nat.le_refl r)))
  have k := (oldLeast (2*s)).mp (substitute s ((newLeast s).mpr (Nat.le_refl s)))
  omega

-- Extending by a graph coordinate has a unique inverse on solutions.
theorem fibers {X K : Type} (valid : X → Prop) (q : X → K) (x : X) :
    valid x ↔ ∃ z, (valid x ∧ z = q x) ∧
      ∀ w, (valid x ∧ w = q x) → w = z := by
  constructor
  · exact fun h => ⟨q x, ⟨h, rfl⟩, fun _ hw => hw.2⟩
  · rintro ⟨_,⟨h,_⟩,_⟩
    exact h
end QuadGraph
#print axioms QuadGraph.weight
#print axioms QuadGraph.cutoff
#print axioms QuadGraph.fibers
