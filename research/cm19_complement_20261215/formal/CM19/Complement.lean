import Init

open Lean.Grind
namespace CM19

section Coordinates
variable {R : Type} [CommRing R] [IsCharP R 7]

def F (x : R) := x^3 + x^2 + 3*x + 1
def G (x : R) := 6*x^3 + x^2 + 4*x + 1
def N (x : R) := 6*x^3 + 5
def V (x : R) := 2*x^3 + x^2 + 6*x + 1

theorem sextic (x : R) : F x * G x = 6*x^6 + 2*x^4 + 1 := by
  unfold F G
  grind

theorem target (x : R) :
    N x ^ 3 + 2*N x * F x ^ 2 + 6*F x ^ 3 = G x * V x ^ 2 := by
  unfold N F G V
  grind

theorem differentialNumerator (x : R) :
    18*x^2 * F x - N x * (3*x^2 + 2*x + 3) = (3*x - 1) * V x := by
  unfold N F V
  grind

theorem doubleFibre (x : R) : N x - 4*F x = 2*(x-5)^2*(x-6) := by
  unfold N F
  grind
-- Polynomial Bezout combinations certify units at every root of F.
theorem poleUnits (x : R) (hx : F x = 0) :
    (2 * (1 + (5*x+5)*(x-2))) * N x = 1 ∧
    (-(1+4*x*(x+1))) * V x = 1 ∧
    (4*(1+4*x*(x+1))) * G x = 1 := by
  have a : 2*((N x + F x) - (5*x+5)*(F x - (x-2)*(N x + F x))) = 1 := by
    unfold N F
    grind
  have b : (2*F x - V x) - 4*x*(F x - (x+1)*(2*F x - V x)) = 1 := by
    unfold F V
    grind
  have c : G x = 3*F x - 2*V x := by
    unfold G F V
    grind
  rw [hx] at a b c
  rw [c]
  grind only

theorem affineImage (x y t : R) (curve : y^2 = 6*x^6 + 2*x^4 + 1)
    (inv : F x * t = 1) :
    (y * V x * t^2)^2 = (N x * t)^3 + 2*(N x * t) + 6 := by
  calc
    _ = y^2 * V x ^ 2 * t^4 := by grind
    _ = (F x * t) * (G x * V x ^ 2) * t^3 := by
      rw [curve, ← sextic]
      grind
    _ = (N x ^ 3 + 2*N x * F x ^ 2 + 6*F x ^ 3) * t^3 := by
      rw [inv, ← target]
      grind
    _ = (N x*t)^3 + 2*(N x*t)*(F x*t)^2 + 6*(F x*t)^3 := by grind
    _ = _ := by rw [inv]; grind

#print axioms poleUnits
#print axioms affineImage
end Coordinates

#print axioms sextic
#print axioms target
#print axioms differentialNumerator
#print axioms doubleFibre
end CM19
