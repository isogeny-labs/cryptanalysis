namespace Menu

-- a G + z b G + c H = 0 with G = z - q and H a plain cubic.
-- a is a plain affine polynomial, b and c are scalars. The z^2,
-- z and constant coefficients of this identity force all three to vanish.
theorem independent {R : Type} [Zero R] [Mul R] [Sub R]
    (a b c q H : R) (h : H ≠ 0)
    (domain : ∀ x y : R, x * y = 0 → x = 0 ∨ y = 0)
    (zeroMul : ∀ x : R, 0 * x = 0) (subZero : ∀ x : R, x - 0 = x)
    (z2 : b = 0) (z1 : a - b * q = 0) (z0 : c * H - a * q = 0) :
    a = 0 ∧ b = 0 ∧ c = 0 := by
  rw [z2, zeroMul, subZero] at z1
  rw [z1, zeroMul, subZero] at z0
  exact ⟨z1, z2, (domain c H z0).resolve_right h⟩

theorem defect (rank nullity : Nat) (rn : rank + nullity = 35)
    (kernel : 6 ≤ nullity) : rank < 30 := by omega

end Menu
#print axioms Menu.independent
#print axioms Menu.defect
