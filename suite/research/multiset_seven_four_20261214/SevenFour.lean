namespace SevenFour

-- m is the target dimension in E(4), s the full quadratic product rank.
-- The inputs give both the pair bound and the whole-space bound.
theorem small_fibers (r c d m s : Nat)
    (need : 253 ≤ m) (missing : s + 12 = m)
    (pairs : m + r*(r-1)/2 ≤ 36*r + 8*c + d)
    (whole : m ≤ s + 8*c + d) (budget : r+c+d ≤ 10) :
    (r = 7 ∧ c = 3 ∧ d = 0) ∨ (r = 8 ∧ c = 2 ∧ d = 0) := by
  by_cases seven : r = 7
  · subst r
    omega
  · omega

theorem unique_quadratic (r c d : Nat) (flag : r ≤ 1)
    (cover : 238 ≤ 36*r + 8*c + d) (budget : r+c+d ≤ 27) :
    r = 1 ∧ c = 26 ∧ d = 0 := by omega

theorem no_quadratics (c d m : Nat) (range : 223 ≤ m ∧ m ≤ 225)
    (cover : m ≤ 8*c + d) (budget : c+d ≤ (m+7)/8) :
    (m ≤ 224 ∧ c = 28 ∧ d = 0) ∨
    (m = 225 ∧ ((c = 29 ∧ d = 0) ∨ (c = 28 ∧ d = 1))) := by omega

-- A degree-lowering step and cutoff completeness suffice for the full ideal.
theorem all_degrees {P : Type} (degree : P → Nat) (vanishes generated : P → Prop)
    (small : ∀ p, vanishes p → degree p ≤ 3 → generated p)
    (lower : ∀ p, vanishes p → 4 ≤ degree p →
      ∃ q, vanishes q ∧ degree q < degree p ∧ (generated q → generated p)) :
    ∀ p, vanishes p → generated p := by
  intro p
  induction h : degree p using Nat.strongRecOn generalizing p with
  | ind k ih =>
    intro hp
    by_cases low : k ≤ 3
    · exact small p hp (by omega)
    · obtain ⟨q, hq, lt, back⟩ := lower p hp (by omega)
      exact back (ih (degree q) (by omega) q rfl hq)

end SevenFour

#print axioms SevenFour.small_fibers
#print axioms SevenFour.unique_quadratic
#print axioms SevenFour.no_quadratics
#print axioms SevenFour.all_degrees
