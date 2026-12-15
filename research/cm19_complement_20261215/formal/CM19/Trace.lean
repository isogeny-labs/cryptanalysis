import CM19.Lift
open Lean.Grind
namespace CM19
variable {R : Type} [CommRing R]

theorem traceFour (x:R) (h : x^2+3*x+7=0) :
    1+x+x^2+x^3 = 15 := by grind

-- Specialize to the commutative algebra acting on quartic points.
theorem quarticExponent (x:R) (h : x^2+3*x+7=0) (fixed : x^4=1) :
    (165:R) = 0 := by
  have pair := fourthFactor x h
  calc
    (165:R) = 3*(5*(x-1)*(-4-x)) := by rw [pair.2]; grind
    _ = (x^4-1)*(-4-x) := by rw [pair.1]; grind
    _ = 0 := by rw [fixed]; grind

theorem quarticProjectors (x:R) (h : x^2+3*x+7=0) (fixed : x^4=1) :
    let p := 3*(1+x+x^2+x^3)
    p*p = p ∧ (1-p)*(1-p) = 1-p ∧ p*(1-p) = 0 ∧
      11*p = 0 ∧ 15*(1-p) = 0 ∧ x*p = p := by
  have annihilator := quarticExponent x h fixed
  have eq := (fourthFactor x h).1
  rw [traceFour x h]
  dsimp
  grind

#print axioms traceFour
#print axioms quarticExponent
#print axioms quarticProjectors

-- An obstruction that does not require the candidate map to commute with Frobenius.
def repeatAdd {A : Type} (zero:A) (add:A → A → A) (p:A) : Nat → A
  | 0 => zero
  | n+1 => add (repeatAdd zero add p n) p

theorem mapRepeat {A B:Type} (za:A) (zb:B) (aa:A → A → A) (ab:B → B → B)
    (f:A → B) (hz:f za = zb) (ha:∀ p q, f (aa p q) = ab (f p) (f q))
    (p:A) (n:Nat) :
    f (repeatAdd za aa p n) = repeatAdd zb ab (f p) n := by
  induction n with
  | zero => exact hz
  | succ n ih => rw [repeatAdd,ha,ih,repeatAdd]

theorem divisionObstruction {A B:Type} (za:A) (zb:B) (aa:A → A → A) (ab:B → B → B)
    (inc:B → A) (p:A) (q:B) (n:Nat) (nonzero:q ≠ zb)
    (division:repeatAdd za aa p n = inc q)
    (killed:∀ y, repeatAdd zb ab y n = zb)
    (f:A → B) (hz:f za = zb) (ha:∀ u v, f (aa u v) = ab (f u) (f v)) :
    f (inc q) ≠ q := by
  rw [← division, mapRepeat za zb aa ab f hz ha, killed]
  exact Ne.symm nonzero

theorem scaledTraceIdentity (e k t x:R) (bezout:k*e = 1+11*t) (torsion:11*x=0) :
    k*(e*x) = x := by
  rw [← Semiring.mul_assoc,bezout]
  grind

#print axioms mapRepeat
#print axioms divisionObstruction
#print axioms scaledTraceIdentity

-- A unit correction after extracting eleven from the geometric sum.
def correctionEleven (t:R) :=
  5*t + 15*t^2 + 30*t^3 + 42*t^4 + 42*t^5 + 30*t^6 +
    15*t^7 + 5*t^8 + t^9

theorem liftEleven (s:R) :
    (1+11*s)^11 - 1 =
    11*(11*s)*(1 + correctionEleven (11*s) + (11*s)^9*s) := by
  unfold correctionEleven
  grind

theorem correctionResidue (s:R) (h:(11:R)=0) :
    1 + correctionEleven (11*s) + (11*s)^9*s = 1 := by
  rw [h]
  unfold correctionEleven
  grind

#print axioms liftEleven
#print axioms correctionResidue
end CM19
