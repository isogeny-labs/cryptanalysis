namespace SparseTwo

-- Head terms, square tails, cross tails, and excess on the squares.
theorem cost (heads w squares cross : Nat) (nonzero : w ≤ squares) :
    heads+w ≤ heads+squares+cross ∧
    (heads+w = heads+squares+cross ↔ squares=w ∧ cross=0) := by omega

theorem global (heads w high low : Nat) (span : heads ≤ high) (image : w ≤ low) :
    heads+w ≤ high+low := by omega

theorem minimum (cost : Nat → Nat) (winner : Nat)
    (frames : ∀ i, cost winner ≤ cost i)
    (candidate : Nat) (inFamily : ∃ i, cost i = candidate) :
    cost winner ≤ candidate := by
  obtain ⟨i,rfl⟩ := inFamily
  exact frames i

theorem savings : 20 * 15005 < 618846 ∧ 20 * 19037 < 618846 ∧
    20 * (15005+25411+22559) > 618846 ∧
    20 * (19037+23852+20519) > 618846 := by decide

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

end SparseTwo

#print axioms SparseTwo.cost
#print axioms SparseTwo.global
#print axioms SparseTwo.minimum
#print axioms SparseTwo.savings
#print axioms SparseTwo.all_degrees
