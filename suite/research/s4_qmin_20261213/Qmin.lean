namespace Qmin

-- The projected algebra may have further initial relations.
theorem capacity (r q n : Nat) (positive : 0 < r)
    (length : 2*(n+q) ≤ (r+1)*(r+2))
    (products : r*((r+1)*(r+2)) ≤ r*(6*q)) :
    3*n ≤ (r+1)*(r+2) := by
  have bound := Nat.le_of_mul_le_mul_left products positive
  omega

-- Every linear restriction of a presentation with full cubic
-- span also has full cubic span. Compare rank bounds on the image.
theorem restriction (whole span image imageSpan : Nat)
    (surjective : image ≤ imageSpan + (whole - span))
    (full : whole = span) : image ≤ imageSpan := by omega

theorem forced (width products rank syzygies deficit : Nat)
    (loss : rank + deficit ≤ width)
    (kernel : rank + syzygies = products) :
    products + deficit ≤ width + syzygies := by omega

end Qmin
#print axioms Qmin.capacity
#print axioms Qmin.restriction
#print axioms Qmin.forced
