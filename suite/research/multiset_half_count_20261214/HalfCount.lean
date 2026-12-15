namespace HalfCount

-- A heavy triple has 58 sites of weight six and loses at most nine.
theorem rowFloor (paid other : Nat) (total : 348 ≤ paid + other + 9)
    (bound : other ≤ 56 * 6) : 3 ≤ paid := by omega

-- The row and site prices use opposite signs for omitted memberships.
theorem budget (rows blocks misses sites drops correction : Int)
    (floor : rows ≤ blocks + misses)
    (ceiling : blocks - correction + drops ≤ sites) :
    rows ≤ sites + misses - drops + correction := by omega

theorem half (count : Int) (lower : 1 ≤ 2 * count)
    (upper : 2 * count ≤ 1) : False := by omega

#print axioms rowFloor
#print axioms budget
#print axioms half
end HalfCount
