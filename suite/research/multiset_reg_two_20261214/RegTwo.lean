namespace RegTwo

theorem minimal_width (n w : Nat) (affine : n ≤ w+1) : n-1 ≤ w := by omega

theorem minimal_rows (n w k : Nat) (affine : n ≤ w+1)
    (heads : w*(w+1) ≤ 2*k) : (n-1)*n ≤ 2*k := by
  exact Nat.le_trans (Nat.mul_le_mul (minimal_width n w affine) affine) heads

-- At most one new low-degree slot per step after a fiber's last slot.
theorem growth (low : Nat → Nat) (step : ∀ i, low (i+1) ≤ low i + 1)
    (n d : Nat) : low (n+d) ≤ low n+d := by
  induction d with
  | zero => simp
  | succ d ih =>
    have h := step (n+d)
    change low (n+d+1) ≤ low n+d+1
    omega

theorem prefix_bound (low : Nat → Nat) (step : ∀ i, low (i+1) ≤ low i + 1)
    (j n h : Nat) (rank : ∀ i, i ≤ n → low i ≤ h) :
    low j ≤ h + (j-n) := by
  by_cases early : j ≤ n
  · have := rank j early
    omega
  · have g := growth low step n (j-n)
    rw [show n + (j-n) = j by omega] at g
    have := rank n (Nat.le_refl n)
    omega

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

end RegTwo

#print axioms RegTwo.minimal_width
#print axioms RegTwo.minimal_rows
#print axioms RegTwo.growth
#print axioms RegTwo.prefix_bound
#print axioms RegTwo.all_degrees
