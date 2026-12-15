namespace JointCounts

-- Signed full-selection prices give integer lower and upper bounds.
theorem lower (g f : Int) (h : 0 ≤ g + 1000000 * f) :
    -(g / 1000000) ≤ f := by
  omega

theorem upper (g f : Int) (h : 0 ≤ g - 1000000 * f) :
    f ≤ g / 1000000 := by
  omega

-- The exact contribution from n known selections needs no sign constraint.
theorem budget (base known actual bound reward : Int)
    (paid : reward ≤ base + known + actual) (path : actual ≤ bound) :
    0 ≤ (base - reward) + known + bound := by
  omega

#print axioms lower
#print axioms upper
#print axioms budget
end JointCounts
