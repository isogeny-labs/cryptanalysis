namespace IndicatorFlag

-- h high-incidence sites among three n-site fibers.
-- At most one can be served in any single common slot.
theorem shared_bound (n h k served : Nat)
    (one : served ≤ k) (left : served ≤ h)
    (budget : 2*(h-served)+3*k ≤ 3*n) : k+2*h ≤ 3*n := by omega

theorem extra_forms (k split forms : Nat)
    (positions : k+split=54) (large : k+2*58 ≤ 3*55)
    (cost : 56+split ≤ forms) : 5 ≤ split ∧ 61 ≤ forms := by omega

theorem line (ones : Nat) (range : ones < 13) (sum : ones % 13 = 0) :
    ones=0 := by omega

theorem all_degrees {P : Type} (degree : P → Nat) (vanishes generated : P → Prop)
    (small : ∀ p, vanishes p → degree p ≤ 1 → generated p)
    (lower : ∀ p, vanishes p → 2 ≤ degree p →
      ∃ q, vanishes q ∧ degree q < degree p ∧ (generated q → generated p)) :
    ∀ p, vanishes p → generated p := by
  intro p
  induction h : degree p using Nat.strongRecOn generalizing p with
  | ind k ih =>
    intro hp
    by_cases low : k ≤ 1
    · exact small p hp (by omega)
    · obtain ⟨q, hq, lt, back⟩ := lower p hp (by omega)
      exact back (ih (degree q) (by omega) q rfl hq)

end IndicatorFlag

#print axioms IndicatorFlag.shared_bound
#print axioms IndicatorFlag.extra_forms
#print axioms IndicatorFlag.line
#print axioms IndicatorFlag.all_degrees
