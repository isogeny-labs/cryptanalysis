import Init
open Lean.Grind
namespace CM19
variable {R : Type} [CommRing R] [IsCharP R 7]

def div3 (x:R) := x^4+4*x^2+3*x+1
def rhs (x:R) := x^3+2*x+6
def gx (x:R) := 3+x+5*x^2
def gy (x:R) := 6+x+5*x^2+x^3
def witness (x w:R) :=
  4*x+5*x^3 + (3+3*x+6*x^2+4*x^3)*w +
  (5+x+2*x^2)*w^2 + (2+2*x+3*x^2+4*x^3)*w^3
def multiplier (x:R) := 3+x+x^2+3*x^3

theorem graphOnCurve (x:R) (hx : div3 x = 0) :
    (gy x)^2 * rhs x = rhs (gx x) := by
  unfold div3 at hx
  unfold gy gx rhs
  grind

def denomH (w:R) := 1+4*w+w^2+6*w^3
def denomK (w:R) := 1+3*w+w^2+w^3
def fibreH (x w:R) := 3+w+5*w^2+w^3 - gx x * denomH w
def fibreK (x w:R) := 5+6*w^3 - x * denomK w

set_option maxHeartbeats 2000000 in
theorem normCertificate (x w:R) (hx : div3 x = 0) :
    (1-6*gx x)*(6-x)*(rhs x * witness x w ^ 2 - (1+2*w^4+6*w^6)) =
    multiplier x * fibreH x w * fibreK x w := by
  unfold div3 at hx
  unfold multiplier fibreH fibreK denomH denomK rhs witness gx
  grind

theorem graphUnits (x:R) (hx : div3 x = 0) :
    rhs x*(5+3*x^3) = 1 ∧
    (x^7-x)*(4+5*x+2*x^2) = 1 ∧
    (1-6*gx x)*(2+2*x+x^2+2*x^3) = 1 ∧
    (6-x)*(4+4*x+2*x^2+5*x^3) = 1 ∧
    multiplier x*(1+6*x+6*x^2+2*x^3) = 1 ∧
    gy x*(2+4*x+x^2+4*x^3) = 1 := by
  unfold div3 at hx
  unfold rhs gx multiplier gy
  grind

def slopeFactor (x:R) := x+x^2+2*x^3

theorem graphSecant (x:R) (hx : div3 x = 0) :
    slopeFactor x*(x^7-x) = rhs x ^ 3 + 1 ∧
    gx x = rhs x * slopeFactor x ^ 2 - x^7 - x ∧
    gy x = 1 + slopeFactor x * (x-gx x) := by
  unfold div3 at hx
  unfold slopeFactor rhs gx gy
  grind

theorem firstCongruence (x w:R) (hx : div3 x = 0) :
    witness x w * (2+w+2*w^3) - gy x * denomH w ^ 2 =
    fibreH x w * ((1+5*x+x^3)+(4+3*x+4*x^2+x^3)*w+
      (1+5*x+4*x^2+3*x^3)*w^2+3*w^3) := by
  unfold div3 at hx
  unfold witness gy fibreH gx denomH
  grind

theorem secondCongruence (x w:R) (hx : div3 x = 0) :
    witness x w * (1+6*w+w^2+2*w^3) - denomK w ^ 2 =
    fibreK x w * ((4+3*x+2*x^2)+(4+6*x^2+5*x^3)*w+
      (2*x+6*x^2+4*x^3)*w^2+(3+4*x+6*x^3)*w^3) := by
  unfold div3 at hx
  unfold witness fibreK denomK
  grind

#print axioms graphOnCurve
#print axioms normCertificate
#print axioms graphUnits
#print axioms graphSecant
#print axioms firstCongruence
#print axioms secondCongruence

-- Doubling has x-coordinate x exactly when the tangent slope squares
-- to 3*x. Clearing the squared denominator leaves the division polynomial.
theorem tangentCriterion (x y a : R) (curve : y^2 = rhs x)
    (slope : (2*y)*a = 3*x^2+2) (unit : ∃ b, b*(2*y)=1) :
    a^2-2*x = x ↔ div3 x = 0 := by
  have h : (2*y)^2*(a^2-3*x) = -3 * div3 x := by
    calc
      _ = ((2*y)*a)^2-12*x*y^2 := by grind
      _ = _ := by rw [slope, curve]; unfold rhs div3; grind
  obtain ⟨b,hb⟩ := unit
  constructor
  · intro he
    have hz : a^2-3*x = 0 := by grind
    rw [hz] at h
    grind
  · intro hz
    have he : a^2-3*x = 0 := by
      calc
        _ = b^2*((2*y)^2*(a^2-3*x)) := by
          have e : b^2*(2*y)^2 = 1 := by
            calc
              _ = (b*(2*y))^2 := by grind
              _ = _ := by rw [hb]; grind
          grind
        _ = _ := by rw [h,hz]; grind
    grind

theorem simpleDivisorRoots (x:R) (hx : div3 x = 0) :
    (4*x^3+x+3)*(2*(5+3*x^3)) = 1 := by
  unfold div3 at hx
  grind

#print axioms tangentCriterion
#print axioms simpleDivisorRoots
end CM19
