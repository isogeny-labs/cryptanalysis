import Std

namespace Buckets
open Lean.Grind
variable {K : Type} [CommRing K]

def s3 (a b x y z : K) : K :=
  (x-y)^2*z^2 - 2*((x+y)*(x*y+a)+2*b)*z + (x*y-a)^2 - 4*b*(x+y)

theorem exchange (a b x y z : K) :
    s3 a b x y z = s3 a b x z y := by
  unfold s3
  grind

theorem diagonal (a b x : K) :
    -2*((x+x)*(x*x+a)+2*b) = -4*(x^3+a*x+b) ∧
    (x*x-a)^2-4*b*(x+x) = (3*x^2+a)^2-8*x*(x^3+a*x+b) := by
  constructor <;> grind

def resultant (a b c d e f : K) : K :=
  (a*f-d*c)^2 - (a*e-d*b)*(b*f-e*c)

-- Factor the first binary form as (iX+jY)(kX+lY), allowing i or k zero.
theorem factor (i j k l d e f : K) :
    resultant (i*k) (i*l+j*k) (j*l) d e f =
    (d*j^2-e*i*j+f*i^2)*(d*l^2-e*k*l+f*k^2) := by
  unfold resultant
  grind

-- Evaluation at a fiber zero with the two selected entries in the bucket union.
-- gx,gy,gz are node polynomial values. P - R = gz*q and q = f*h + rem.
theorem correction (P R gx gy gz q f h rem tx ty tz : K)
    (hx : gx = 0) (hy : gy = 0)
    (division : P - R = gz*q) (reduction : q = f*h + rem)
    (root : f = 0) (interpolate : tz = rem) :
    R + gx*tx + gy*ty + gz*tz = P := by
  grind

-- In the quotient by the low-degree rows, the compressed values of a
-- chain of successive variable multiplications recover the whole product.
theorem recover (c : List K → K) (start : c [] = 1)
    (step : ∀ x xs, c (x::xs) = x*c xs) (xs : List K) :
    c xs = xs.prod := by
  induction xs with
  | nil => exact start
  | cons x xs ih => rw [step, ih, List.prod_cons]

end Buckets
#print axioms Buckets.exchange
#print axioms Buckets.diagonal
#print axioms Buckets.factor
#print axioms Buckets.correction
#print axioms Buckets.recover
