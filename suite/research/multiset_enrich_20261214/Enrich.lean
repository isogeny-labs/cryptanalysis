namespace Enrich

-- Prefix rank targets and uniform minima.
theorem sharp (width target k : Nat)
    (rank : Nat → Nat) (bound : ∀ j, rank j ≤ j * width)
    (attain : rank k = target) (miss : (k-1) * width < target) :
    rank k = target ∧ ∀ j, rank j = target → k ≤ j := by
  refine ⟨attain, ?_⟩
  intro j full
  apply Classical.byContradiction
  intro h
  have le : j ≤ k - 1 := by omega
  have hm := Nat.mul_le_mul_right width le
  have hj := bound j
  omega

theorem five (m : Nat) (lo : 398 ≤ m) (hi : m ≤ 429) :
    4 * 91 < m ∧ m ≤ 5 * 91 := by omega

theorem four (m : Nat) (lo : 398 ≤ m) (hi : m ≤ 429) :
    31 ≤ (m+12)/13 ∧ (m+12)/13 ≤ 33 ∧
    ((m+12)/13 - 1)*13 < m ∧ m ≤ ((m+12)/13)*13 := by omega

-- Adjoining any family of consequences leaves the generated ideal unchanged.
-- Use its universal property, abstracted as containment in every candidate.
theorem redundant {P : Type} (ideal : (P → Prop) → Prop)
    (base extra : P → Prop)
    (consequence : ∀ J, ideal J → (∀ p, base p → J p) → ∀ p, extra p → J p)
    (x : P) :
    (∀ J, ideal J → (∀ p, base p ∨ extra p → J p) → J x) ↔
    (∀ J, ideal J → (∀ p, base p → J p) → J x) := by
  constructor
  · intro all J hj inc
    apply all J hj
    intro p hp
    exact hp.elim (inc p) (consequence J hj inc p)
  · intro all J hj inc
    exact all J hj (fun p hp => inc p (Or.inl hp))

end Enrich

#print axioms Enrich.sharp
#print axioms Enrich.five
#print axioms Enrich.four
#print axioms Enrich.redundant
