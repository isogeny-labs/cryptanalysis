namespace Scaled

-- h high-incidence sites among three n-site fibers.
-- At most one can be served in any single common slot.
theorem shared_bound (n h k served : Nat)
    (one : served ≤ k) (left : served ≤ h)
    (budget : 2*(h-served)+3*k ≤ 3*n) : k+2*h ≤ 3*n := by omega

-- Each non-common form supplies at most two of the three fibers.
theorem dictionary_bound (m k served : Nat)
    (one : served ≤ k) (left : served ≤ 58)
    (budget : 2*(58-served)+3*k ≤ 3*55)
    (incidences : 3*54 ≤ 2*m+k) :
    57 ≤ m := by
  have := shared_bound 55 58 k served one left budget
  omega

theorem large_overlap (common : Nat)
    (incidences : 56+4*55+3*54 ≤ 7*57+common) :
    39 ≤ common := by omega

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

theorem forced (common high : Nat)
    (incidences : 56+4*55+3*54 ≤ 7*57+common)
    (packing : common ≤ high+5) : 34 ≤ high := by
  have := large_overlap common incidences
  omega

end Scaled

#print axioms Scaled.shared_bound
#print axioms Scaled.dictionary_bound
#print axioms Scaled.large_overlap
#print axioms Scaled.all_degrees
#print axioms Scaled.forced
