namespace DegreeTen

-- Units are sixths. Each of 58 sites starts at six, each omitted
-- incidence loses at most three. The other 56 columns have capacity 336.
theorem mandatory (other column : Nat)
    (capacity : other ≤ 56*6) (coverage : 58*6 ≤ other+column+3*3) :
    3 ≤ column := by omega

theorem positive_masks (small seven missed : Nat)
    (a : small ≤ 4) (b : seven ≤ 1)
    (pos : 2+2*missed < small+2*seven) :
    missed ≤ 1 ∧ (missed = 1 → 5 ≤ small+2*seven) := by omega

-- A surplus above three would force selection on the full union.
theorem full_scope (small seven missed : Nat)
    (a : small ≤ 4) (b : seven ≤ 1)
    (big : 2+2*missed+3 < small+2*seven) :
    small = 4 ∧ seven = 1 ∧ missed = 0 := by omega

theorem budget (positive : Nat)
    (count : 102+2*41 ≤ positive+2*57+2*18) :
    34 ≤ positive := by omega

theorem impossible (positive : Nat)
    (need : 34 ≤ positive) (prices : 10*positive ≤ 267) : False := by omega

theorem high_count (low high count : Nat)
    (need : 34 ≤ low+high)
    (prices : 10*low ≤ 267)
    (limit : high ≤ 3*count) :
    3 ≤ count := by omega

end DegreeTen

#print axioms DegreeTen.mandatory
#print axioms DegreeTen.positive_masks
#print axioms DegreeTen.full_scope
#print axioms DegreeTen.budget
#print axioms DegreeTen.impossible
#print axioms DegreeTen.high_count
