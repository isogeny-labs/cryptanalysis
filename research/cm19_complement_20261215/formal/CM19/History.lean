import Init
open Lean.Grind
namespace CM19
variable {R : Type} [CommRing R]

-- f1(s) = y means y*(3-5*s)=s. Work with an explicit inverse to
-- separate polynomial identities from the local unit criterion.
theorem suffixZero (z q s:R) :
    z-q = s*(3*q) ↔ z = (1+3*s)*q := by grind

theorem suffixOne (z q s t:R) (ht : (3-5*s)*t=1) :
    3*z = s*(5*z+q) ↔ z = (s*t)*q := by
  constructor
  · intro h
    have e : (3-5*s)*z = s*q := by grind
    calc
      _ = ((3-5*s)*t)*z := by rw [ht]; grind
      _ = ((3-5*s)*z)*t := by grind
      _ = _ := by rw [e]; grind
  · intro h
    rw [h]
    have a : (3-5*s)*((s*t)*q) = s*q := by
      calc
        _ = ((3-5*s)*t)*(s*q) := by grind
        _ = _ := by rw [ht]; grind
    grind

theorem nextSecond (s t q:R) (ht : (3-5*s)*t=1) :
    5*(s*t*q)+q = 3*t*q := by
  have h := congrArg (fun y => y*q) ht
  grind

theorem firstPrecision (a:R) :
    1+3*(1+3*a) = 4+9*a ∧
    (1+3*a)-4*(3-5*(1+3*a)) = 9*(1+7*a) := by grind

theorem splitPrecision (a:R) :
    1+3*(4+9*a) = 13+27*a ∧
    (4+9*a)-22*(3-5*(4+9*a)) = 27*(14+37*a) := by grind

theorem precisionGain (s t a b:R)
    (hs : a*(3-5*s)=s) (ht : b*(3-5*t)=t) :
    (1+3*s)-(1+3*t)=3*(s-t) ∧
    (a-b)*(3-5*s)*(3-5*t)=3*(s-t) := by
  constructor
  · grind
  · calc
      _ = a*(3-5*s)*(3-5*t)-b*(3-5*t)*(3-5*s) := by grind
      _ = _ := by rw [hs,ht]; grind

#print axioms suffixZero
#print axioms suffixOne
#print axioms nextSecond
#print axioms firstPrecision
#print axioms splitPrecision
#print axioms precisionGain
end CM19
