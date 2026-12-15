import Std

namespace Radix

-- s counts the two low digits and the remaining quartic exponent together.
theorem compress (b w s h : Nat) (base : 2 ≤ b) (room : 2*b+1 ≤ w)
    (low : s ≤ 2*b+1) (weight : s + b*h ≤ w) :
    s + h ≤ 2*b+1 + (w-(2*b+1))/b := by
  by_cases small : s+h ≤ 2*b+1
  · exact Nat.le_trans small (Nat.le_add_right _ _)
  have aux : (2*b+1-s) ≤ (2*b+1-s)*b := Nat.le_mul_of_pos_right _ (by omega)
  have bound : (s+h-(2*b+1))*b ≤ w-(2*b+1) := by
    rw [show s+h-(2*b+1) = h-(2*b+1-s) by omega, Nat.sub_mul, Nat.mul_comm h]
    omega
  have := (Nat.le_div_iff_mul_le (by omega : 0 < b)).mpr bound
  omega

-- P means membership of the indicated monomial in the homogeneous ideal.
-- The monic relation trades r^4 for terms of equal degree with smaller r exponent.
theorem cover (b d : Nat) (P : Nat → Nat → Nat → Nat → Nat → Prop)
    (graph : ∀ i j k a c, b ≤ i ∨ b ≤ j → P i j k a c)
    (edge : ∀ i j k a c, i < b → j < b → k < 4 →
      i+j+k+a+c = d → P i j k a c)
    (monic : ∀ i j k a c, 4 ≤ k →
      (∀ x y z, z < k → x+y+z = i+j+k → P x y z a c) → P i j k a c)
    (i j k a c : Nat) (deg : i+j+k+a+c = d) : P i j k a c := by
  induction k using Nat.strongRecOn generalizing i j with
  | ind k ih =>
    by_cases large : b ≤ i ∨ b ≤ j
    · exact graph i j k a c large
    by_cases high : 4 ≤ k
    · apply monic i j k a c high
      intro x y z hz hsum
      exact ih z hz x y (by omega)
    exact edge i j k a c (by omega) (by omega) (by omega) deg

end Radix

#print axioms Radix.compress
#print axioms Radix.cover
