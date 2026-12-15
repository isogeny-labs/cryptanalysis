namespace QuadOnly

-- Use the dimension after restricting to the affine hull.
theorem capacity (n w b c : Nat) (positive : 0 < w)
    (quadrics : 2*(b+n) = (w+1)*(w+2))
    (cubics : 6*(c+n) = (w+3)*((w+1)*(w+2)))
    (cover : c ≤ (w+1)*b) :
    3*n ≤ (w+1)*(w+2) := by
  rw [← quadrics] at cubics
  rw [Nat.add_mul, ← Nat.mul_assoc w 2, Nat.mul_comm w 2, Nat.mul_assoc 2 w,
      Nat.mul_add w b n] at cubics
  rw [Nat.add_mul, Nat.one_mul] at cover
  have h : w*(3*n) ≤ w*((w+1)*(w+2)) := by
    rw [← quadrics, ← Nat.mul_assoc, Nat.mul_comm w 3, Nat.mul_assoc,
        ← Nat.mul_assoc w 2, Nat.mul_comm w 2, Nat.mul_assoc 2 w, Nat.mul_add w b n]
    omega
  exact Nat.le_of_mul_le_mul_left h positive

theorem least_width (n w v : Nat)
    (gap : w*(w+1) < 3*n) (cover : 3*n ≤ (v+1)*(v+2)) : w ≤ v := by
  apply Classical.byContradiction
  intro h
  have bound := Nat.mul_le_mul (show v+1 ≤ w by omega) (show v+2 ≤ w+1 by omega)
  omega

theorem row_cost (n w k total r : Nat)
    (gap : (w+1)*k+n < total)
    (cover : total ≤ (w+1)*r+n) : k+1 ≤ r := by
  apply Classical.byContradiction
  intro h
  have le := Nat.mul_le_mul_left (w+1) (show r ≤ k by omega)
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

end QuadOnly

#print axioms QuadOnly.capacity
#print axioms QuadOnly.least_width
#print axioms QuadOnly.row_cost
#print axioms QuadOnly.all_degrees
