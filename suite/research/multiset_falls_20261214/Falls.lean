namespace Falls

-- A variable step followed by reduction remains in the bounded closure.
theorem iterate {P X : Type} (degree : P → Nat) (member : P → Prop)
    (mul : P → X → P) (nf : P → P) (d : Nat)
    (bound : ∀ p, degree (nf p) ≤ d)
    (multiply : ∀ p x, member p → degree p ≤ d → member (mul p x))
    (reduce : ∀ p x, member (mul p x) → degree p ≤ d → member (nf (mul p x)))
    (xs : List X) (p : P) (inSpan : member p) (small : degree p ≤ d) :
    member (xs.foldl (fun r x => nf (mul r x)) p) := by
  induction xs generalizing p with
  | nil => exact inSpan
  | cons x xs ih =>
    exact ih _ (reduce p x (multiply p x inSpan small) small) (bound _)

-- The least uniform cap for a degree-indexed family follows from
-- completeness at and above the cap and a single smaller-degree witness.
def uniform {P : Type} (deg : P → Nat) (ideal : P → Prop)
    (span : Nat → P → Prop) (k : Nat) :=
  ∀ p, ideal p → span (max k (deg p)) p

theorem sharp {P : Type} (deg : P → Nat) (ideal : P → Prop)
    (span : Nat → P → Prop) (k : Nat)
    (mono : ∀ i j p, i ≤ j → span i p → span j p)
    (complete : ∀ i p, k ≤ i → deg p ≤ i → ideal p → span i p)
    (w : P) (low : deg w < k) (hw : ideal w) (miss : ¬ span (k-1) w) :
    ∀ c, uniform deg ideal span c ↔ k ≤ c := by
  intro c
  constructor
  · intro h
    apply Classical.byContradiction
    intro hlt
    exact miss (mono _ _ _ (show max c (deg w) ≤ k-1 by omega) (h w hw))
  · intro hc p hp
    exact complete _ _ (by omega) (by omega) hp

-- Degrees below the first nonzero piece and at/above the vanishing
-- bound are empty. A surviving class realizes the full exponent.
theorem exponent {P : Type} (h : P → P) (zero : P)
    (piece : Nat → P → Prop)
    (shift : ∀ i p, piece i p → piece (i+1) (h p))
    (ends : ∀ i p, piece i p → (i < 2 ∨ 6 ≤ i) → p = zero)
    (fixed : h zero = zero)
    (p : P) (hp : piece 2 p) (live : h (h (h p)) ≠ zero) :
    (∀ i x, piece i x → h (h (h (h x))) = zero) ∧
      ∃ x, piece 2 x ∧ h (h (h x)) ≠ zero := by
  refine ⟨?_, ⟨p, hp, live⟩⟩
  intro i x hx
  by_cases hi : i < 2
  · simp [ends i x hx (Or.inl hi), fixed]
  · exact ends _ _ (shift _ _ (shift _ _ (shift _ _ (shift _ _ hx)))) (by omega)

end Falls

#print axioms Falls.iterate
#print axioms Falls.sharp
#print axioms Falls.exponent
