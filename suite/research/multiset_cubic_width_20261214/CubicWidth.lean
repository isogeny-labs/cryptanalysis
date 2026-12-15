namespace CubicWidth

theorem least_width (n w v : Nat)
    (gap : w*(w+1) < 2*n) (cover : 2*n ≤ (v+1)*(v+2)) : w ≤ v := by
  apply Classical.byContradiction
  intro h
  have bound := Nat.mul_le_mul (show v+1 ≤ w by omega) (show v+2 ≤ w+1 by omega)
  omega

theorem seven_limit (n : Nat) (sites : 42 ≤ n) (cover : n ≤ 36) : False := by omega

theorem exceptional (low products : Nat) (quartics : low ≤ 25)
    (pairs : products ≤ 15) : low + products < 42 := by omega

-- k independent quadratic inputs, c cubic inputs. b is the full quadratic dimension.
theorem price (w k c b m : Nat) (positive : 0 < w) (bound : k ≤ b)
    (cover : m ≤ (w+1)*k+c) (budget : k+c+w*b ≤ m) :
    k=b ∧ (w+1)*b+c=m := by
  rw [Nat.add_mul, Nat.one_mul] at cover
  have le := Nat.mul_le_mul_left w bound
  have eq : k=b := by
    apply Classical.byContradiction
    intro h
    have lt := Nat.mul_lt_mul_of_pos_left (show k < b by omega) positive
    omega
  rw [Nat.add_mul, Nat.one_mul]
  omega

theorem all_degrees {P : Type} (degree : P → Nat) (vanishes generated : P → Prop)
    (small : ∀ p, vanishes p → degree p ≤ 2 → generated p)
    (lower : ∀ p, vanishes p → 3 ≤ degree p →
      ∃ q, vanishes q ∧ degree q < degree p ∧ (generated q → generated p)) :
    ∀ p, vanishes p → generated p := by
  intro p
  induction h : degree p using Nat.strongRecOn generalizing p with
  | ind k ih =>
    intro hp
    by_cases low : k ≤ 2
    · exact small p hp (by omega)
    · obtain ⟨q, hq, lt, back⟩ := lower p hp (by omega)
      exact back (ih (degree q) (by omega) q rfl hq)

end CubicWidth

#print axioms CubicWidth.least_width
#print axioms CubicWidth.seven_limit
#print axioms CubicWidth.exceptional
#print axioms CubicWidth.price
#print axioms CubicWidth.all_degrees
