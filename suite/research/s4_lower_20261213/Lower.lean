import Std

namespace GridLower

open Lean.Grind

variable {K : Type} [CommRing K]

def resultant (A B C D E L : K) : K :=
  (A*L-D*C)^2 - (A*E-D*B)*(B*L-E*C)

theorem specialize (x y z : K) :
    resultant ((x-y)^2) (-2*((x+y)*(x*y-1))) ((x*y+1)^2)
      (z^2) (2*z) 1 =
    ((x+y+z+x*y*z)^2 - 4*(x*y+x*z+y*z))^2 := by
  unfold resultant
  grind

theorem expand (x y z : K) :
    (x+y+z+x*y*z)^2 - 4*(x*y+x*z+y*z) =
    (x*y+1)^2*z^2 + 2*(x+y)*(x*y-1)*z + (x-y)^2 := by
  grind

theorem discriminant (x y : K) :
    (2*(x+y)*(x*y-1))^2 - 4*(x*y+1)^2*(x-y)^2 =
      16*(x^3-x)*(y^3-y) := by
  grind

theorem completeSquare (a b c z : K) :
    (2*a*z+b)^2 - (b^2-4*a*c) = 4*a*(a*z^2+b*z+c) := by
  grind

theorem size (w s total traceSq : Nat) (hw : 2 ≤ w)
    (count : total + w = w*w + traceSq + 1)
    (fibers : total ≤ 6*s) : w*w ≤ 12*s := by
  have := Nat.mul_le_mul_left w hw
  omega

end GridLower

#print axioms GridLower.specialize
#print axioms GridLower.expand
#print axioms GridLower.discriminant
#print axioms GridLower.completeSquare
#print axioms GridLower.size
