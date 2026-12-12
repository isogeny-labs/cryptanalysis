import Mathlib

/-!
# Lane 9b: an elementary coordinate-to-section interpolation

For a short Weierstrass curve and two points with distinct x-coordinates, this
file certifies a quadratic-coefficient surface carrying a moving section and a
static section.  It proves no relation between those sections and no ECDLP
recovery.  The construction is the positive specialization control; the missing
scalar interface is treated separately in `Interface.lean`.
-/

namespace Lane9bConstruction

variable {R : Type*} [CommRing R]

/-- The linear-plus-quadratic A coefficient, with f=u(u+2y₁). -/
def surfaceA (a c y₁ u : R) : R := a + c * (2 * y₁ * u + u ^ 2)

/-- The matching B coefficient for a static section at x₂. -/
def surfaceB (b x₂ c y₁ u : R) : R := b - x₂ * c * (2 * y₁ * u + u ^ 2)

/-- The moving section (x₁,y₁+u) lies on the interpolated surface whenever
(x₁,y₁) lies on the original curve and c=(x₁-x₂)⁻¹. -/
theorem moving_section_identity
    (a b c x₁ x₂ y₁ u : R)
    (hc : (x₁ - x₂) * c = 1) (hG : y₁ ^ 2 = x₁ ^ 3 + a * x₁ + b) :
    (y₁ + u) ^ 2 = x₁ ^ 3 + surfaceA a c y₁ u * x₁ + surfaceB b x₂ c y₁ u := by
  dsimp [surfaceA, surfaceB]
  linear_combination hG - (2 * y₁ * u + u ^ 2) * hc

/-- The static section (x₂,y₂) lies on the same surface whenever it lies on the
original curve. -/
theorem static_section_identity
    (a b c x₂ y₁ y₂ u : R)
    (hQ : y₂ ^ 2 = x₂ ^ 3 + a * x₂ + b) :
    y₂ ^ 2 = x₂ ^ 3 + surfaceA a c y₁ u * x₂ + surfaceB b x₂ c y₁ u := by
  dsimp [surfaceA, surfaceB]
  linear_combination hQ

@[simp] theorem surfaceA_at_zero (a c y₁ : R) : surfaceA a c y₁ 0 = a := by
  simp [surfaceA]

@[simp] theorem surfaceB_at_zero (b x₂ c y₁ : R) : surfaceB b x₂ c y₁ 0 = b := by
  simp [surfaceB]

/-- At u=0 the moving section specializes to the original generator. -/
theorem moving_section_at_zero
    (a b x₁ y₁ : R) (hG : y₁ ^ 2 = x₁ ^ 3 + a * x₁ + b) :
    (y₁ + 0) ^ 2 = x₁ ^ 3 + a * x₁ + b := by
  simpa using hG

/-- At u=0 the static section specializes to the original target. -/
theorem static_section_at_zero
    (a b x₂ y₂ : R) (hQ : y₂ ^ 2 = x₂ ^ 3 + a * x₂ + b) :
    y₂ ^ 2 = x₂ ^ 3 + a * x₂ + b := hQ

/-- Public toy generator coordinate check over F₄₃. -/
theorem toy_generator_on_curve : (12 : ZMod 43) ^ 2 = 2 ^ 3 + (7 : ZMod 43) := by
  decide

/-- Public toy target coordinate check over F₄₃. -/
theorem toy_target_on_curve : (40 : ZMod 43) ^ 2 = 34 ^ 3 + (7 : ZMod 43) := by
  decide

/-- The inverse used by the archived F₄₃ instance of the construction. -/
theorem toy_x_difference_inverse : (2 - 34 : ZMod 43) * 4 = 1 := by
  decide

#print axioms moving_section_identity
#print axioms static_section_identity
#print axioms surfaceA_at_zero
#print axioms surfaceB_at_zero
#print axioms moving_section_at_zero
#print axioms static_section_at_zero
#print axioms toy_generator_on_curve
#print axioms toy_target_on_curve
#print axioms toy_x_difference_inverse

end Lane9bConstruction
