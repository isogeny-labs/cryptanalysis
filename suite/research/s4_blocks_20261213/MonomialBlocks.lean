namespace MonomialBlocks

-- A sequence of legal pair replacements gives equal values
-- under any map constant on each edge (e.g. a quotient map).
inductive Walk {α : Type} (edge : α → α → Prop) : α → α → Prop
  | refl (x : α) : Walk edge x x
  | step {x y z : α} : Walk edge x y → edge y z → Walk edge x z

theorem collapse {α β : Type} {edge : α → α → Prop} (value : α → β)
    (legal : ∀ x y, edge x y → value x = value y)
    {a b : α} (path : Walk edge a b) : value a = value b := by
  induction path with
  | refl => rfl
  | step _ h ih => exact ih.trans (legal _ _ h)

-- Any ordinary degree in [11,18] has an available axis shift
-- of degree 0,1,2,4,5 or 6 leaving exactly 11 or 12.
theorem shift (a b c : Nat) (lo : 11 ≤ a+b+c) (hi : a+b+c ≤ 18) :
    ∃ k : Nat, (k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 4 ∨ k = 5 ∨ k = 6) ∧
      (k ≤ a ∨ k ≤ b ∨ k ≤ c) ∧ (a+b+c = k+11 ∨ a+b+c = k+12) := by
  by_cases h : a+b+c ≤ 12
  · exact ⟨0, by omega⟩
  by_cases i : a+b+c = 13
  · exact ⟨1, by omega⟩
  by_cases j : a+b+c = 14
  · exact ⟨2, by omega⟩
  by_cases l : a+b+c ≤ 16
  · exact ⟨4, by omega⟩
  by_cases m : a+b+c = 17
  · exact ⟨5, by omega⟩
  exact ⟨6, by omega⟩

theorem rank (columns plain grid n rank : Nat)
    (sizes : n ≤ grid ∧ grid ≤ plain ∧ plain ≤ columns)
    (lower : columns - plain + (plain - grid) + (grid - n) ≤ rank)
    (evaluation : rank + n ≤ columns) : rank + n = columns := by omega

end MonomialBlocks
#print axioms MonomialBlocks.collapse
#print axioms MonomialBlocks.shift
#print axioms MonomialBlocks.rank
