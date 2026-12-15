import Init

open Lean.Grind
namespace CM19

section Tower
variable {R : Type} [CommRing R] [IsCharP R 7]

theorem conjugateDigit (a b i : R) (ha : a^7 = a) (hb : b^7 = b)
    (hi : i^2 = -1) : (a + b*i)^7 = a - b*i := by
  have h : i^7 = -i := by
    calc
      _ = i * (i^2)^3 := by grind
      _ = _ := by rw [hi]; grind
  calc
    _ = a^7 + b^7*i^7 := by grind
    _ = _ := by rw [ha, hb, h]; grind

theorem twistSeventh (z i x : R) (hz : z^2 = 2+i) :
    (z*x)^7 = z*((2+i)^3*x^7) := by
  rw [← hz]
  grind

theorem twistSquare (i x : R) (hi : i^2 = -1) :
    (2+i)^3*((2-i)^3*x) = -x := by
  have h : (2+i)*(2-i) = 5 := by grind
  calc
    _ = ((2+i)*(2-i))^3*x := by grind
    _ = _ := by rw [h]; grind

theorem scaledNorm (z i c h u v l : R) (hz : z^2 = 2+i) :
    (z*c)^2 - h = l*u*v ↔ (2+i)*c^2 - h = l*u*v := by
  rw [← hz]
  grind

theorem fixedPartZero (b z c : R) (anti : b-z*c = -(b+z*c)) : b = 0 := by
  grind

end Tower

-- A is the coefficient vector and B is the six-dimensional residual space.
theorem uniqueAntiSolution {A B : Type} [IntModule A] [IntModule B]
    (m : A → B) (s : A → A) (t : B → B)
    (injective : ∀ x y, m x = m y → x = y)
    (neg : ∀ x, m (-x) = -(m x))
    (equivariant : ∀ x, m (s x) = t (m x))
    (v : A) (rhs : B) (solution : m v = rhs) (sign : t rhs = -rhs) :
    s v = -v := by
  apply injective
  rw [equivariant, neg, solution, sign]

#print axioms conjugateDigit
#print axioms twistSeventh
#print axioms twistSquare
#print axioms scaledNorm
#print axioms fixedPartZero
#print axioms uniqueAntiSolution
end CM19
