namespace GridWidth

-- Number of monomials through degree d, C(w+d,d).
def count (w : Nat) : Nat → Nat
  | 0 => 1
  | d+1 => count w d * (w+d+1) / (d+1)

-- P means that some width w presentation spans through degree d.
-- Q means this particular nested list spans through degree d.
def Optimal (P Q : Nat → Nat → Prop) (w d : Nat) : Prop :=
  Q w d ∧ ∀ k, P w k → d ≤ k

theorem band {P Q : Nat → Nat → Prop}
    (cap : ∀ u d, P u d → 455 ≤ count u d)
    (extend : ∀ u v d e, u ≤ v → d ≤ e → P u d → P v e)
    (nested : ∀ u v d, u ≤ v → Q u d → Q v d)
    {a b d w : Nat} (hit : Q a d) (miss : count b (d-1) < 455)
    (lo : a ≤ w) (hi : w ≤ b) : Optimal P Q w d := by
  refine ⟨nested a w d lo hit, ?_⟩
  intro k stated
  apply Classical.byContradiction
  intro h
  exact Nat.not_le_of_gt miss (cap b (d-1) (extend w b k (d-1) hi (by omega) stated))

theorem frontier {P Q : Nat → Nat → Prop}
    (cap : ∀ u d, P u d → 455 ≤ count u d)
    (extend : ∀ u v d e, u ≤ v → d ≤ e → P u d → P v e)
    (nested : ∀ u v d, u ≤ v → Q u d → Q v d)
    (r3 : Q 3 12)
    (r4 : Q 4 8)
    (r5 : Q 5 6)
    (r6 : Q 6 5)
    (r8 : Q 8 4)
    (r12 : Q 12 3)
    (r29 : Q 29 2)
    (r454 : Q 454 1)
    (w : Nat) (lo : 3 ≤ w) (hi : w ≤ 454) :
    (3 ≤ w ∧ w ≤ 3 ∧ Optimal P Q w 12) ∨
    (4 ≤ w ∧ w ≤ 4 ∧ Optimal P Q w 8) ∨
    (5 ≤ w ∧ w ≤ 5 ∧ Optimal P Q w 6) ∨
    (6 ≤ w ∧ w ≤ 7 ∧ Optimal P Q w 5) ∨
    (8 ≤ w ∧ w ≤ 11 ∧ Optimal P Q w 4) ∨
    (12 ≤ w ∧ w ≤ 28 ∧ Optimal P Q w 3) ∨
    (29 ≤ w ∧ w ≤ 453 ∧ Optimal P Q w 2) ∨
    (454 ≤ w ∧ w ≤ 454 ∧ Optimal P Q w 1) := by
  have cases' : (3 ≤ w ∧ w ≤ 3) ∨
      (4 ≤ w ∧ w ≤ 4) ∨
      (5 ≤ w ∧ w ≤ 5) ∨
      (6 ≤ w ∧ w ≤ 7) ∨
      (8 ≤ w ∧ w ≤ 11) ∨
      (12 ≤ w ∧ w ≤ 28) ∨
      (29 ≤ w ∧ w ≤ 453) ∨
      (454 ≤ w ∧ w ≤ 454) := by omega
  rcases cases' with h3 | h4 | h5 | h6 | h8 | h12 | h29 | h454
  · left; exact ⟨h3.1, h3.2,
      band cap extend nested r3 (b := 3) (by decide) h3.1 h3.2⟩
  · right; left; exact ⟨h4.1, h4.2,
      band cap extend nested r4 (b := 4) (by decide) h4.1 h4.2⟩
  · right; right; left; exact ⟨h5.1, h5.2,
      band cap extend nested r5 (b := 5) (by decide) h5.1 h5.2⟩
  · right; right; right; left; exact ⟨h6.1, h6.2,
      band cap extend nested r6 (b := 7) (by decide) h6.1 h6.2⟩
  · right; right; right; right; left; exact ⟨h8.1, h8.2,
      band cap extend nested r8 (b := 11) (by decide) h8.1 h8.2⟩
  · right; right; right; right; right; left; exact ⟨h12.1, h12.2,
      band cap extend nested r12 (b := 28) (by decide) h12.1 h12.2⟩
  · right; right; right; right; right; right; left; exact ⟨h29.1, h29.2,
      band cap extend nested r29 (b := 453) (by decide) h29.1 h29.2⟩
  · right; right; right; right; right; right; right; exact ⟨h454.1, h454.2,
      band cap extend nested r454 (b := 454) (by decide) h454.1 h454.2⟩

theorem obstruction (rank : Nat) (kernel : 12 + rank ≤ count 5 6) :
    rank ≤ 450 ∧ rank < 455 := by
  have h : count 5 6 = 462 := by decide
  omega

end GridWidth

#print axioms GridWidth.band
#print axioms GridWidth.frontier
#print axioms GridWidth.obstruction
