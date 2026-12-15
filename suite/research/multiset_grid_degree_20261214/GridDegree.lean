namespace GridDegree

def cutoff (w : Nat) : Nat :=
  if w < 4 then 12 else if w < 5 then 8 else if w < 6 then 6 else
  if w < 8 then 5 else if w < 12 then 4 else if w < 29 then 3 else
  if w < 454 then 2 else 1

def minimum (w : Nat) : Nat :=
  if w < 4 then 1 else if w < 5 then 5 else if w < 6 then 6 else
  if w < 7 then 5 else if w < 8 then 3 else if w < 10 then 4 else
  if w < 12 then 3 else if w < 14 then 5 else if w < 29 then 4 else
  if w < 454 then 6 else 12

def capacity (d : Nat) : Nat := (d+1)*(d+2)*(d+3)/6

theorem capacity_mono {a b : Nat} (h : a ≤ b) : capacity a ≤ capacity b := by
  apply Nat.div_le_div_right
  exact Nat.mul_le_mul (Nat.mul_le_mul (by omega) (by omega)) (by omega)

-- Inputs correspond to elementary interpolation, graph multiples and the
-- number of pure auxiliary products at the right end of each short band.
theorem lower (w t : Nat) (lo : 3 ≤ w) (hi : w ≤ 454)
    (productBound : 12 ≤ cutoff w * t)
    (four : w = 4 → t ≤ 4 → 455 + 70 ≤ 495)
    (five : w = 5 → t ≤ 5 → 455 + 12 ≤ 462)
    (six : w = 6 → t ≤ 4 → 455 + 14 ≤ 462)
    (eight : 8 ≤ w → w ≤ 9 → t ≤ 3 → 455 ≤ capacity 10 + 126)
    (twelve : 12 ≤ w → w ≤ 13 → t ≤ 4 → 455 ≤ capacity 9 + 220) :
    minimum w ≤ t := by
  have c : capacity 10 = 286 := by decide
  have e : capacity 9 = 220 := by decide
  have h4 : w = 4 → 5 ≤ t := fun h => by
    have := four h
    omega
  have h5 : w = 5 → 6 ≤ t := fun h => by
    have := five h
    omega
  have h6 : w = 6 → 5 ≤ t := fun h => by
    have := six h
    omega
  have h8 : 8 ≤ w → w ≤ 9 → 4 ≤ t := fun a b => by
    have := eight a b
    omega
  have h12 : 12 ≤ w → w ≤ 13 → 5 ≤ t := fun a b => by
    have := twelve a b
    omega
  unfold minimum
  unfold cutoff at productBound
  have h4' : w ≠ 4 ∨ 5 ≤ t := by omega
  have h5' : w ≠ 5 ∨ 6 ≤ t := by omega
  have h6' : w ≠ 6 ∨ 5 ≤ t := by omega
  have h8' : w < 8 ∨ 9 < w ∨ 4 ≤ t := by omega
  have h12' : w < 12 ∨ 13 < w ∨ 5 ≤ t := by omega
  repeat first | (solve | omega) | split at productBound | split

-- A list containing the width-five optimum retains its degree lower bound.
theorem nested (deg : Nat → Nat) (mono : ∀ u v, u ≤ v → deg u ≤ deg v)
    (sharp : ∀ w, 3 ≤ w → w ≤ 454 → minimum w ≤ deg w)
    (w : Nat) (lo : 5 ≤ w) (hi : w ≤ 454) :
    max 6 (minimum w) ≤ deg w := by
  have h : 6 ≤ deg 5 := sharp 5 (by decide) (by decide)
  have a := mono 5 w lo
  have b := sharp w (by omega) hi
  omega

theorem independent (w t d : Nat) (slots : w+1 ≤ capacity t)
    (small : capacity d ≤ w) : d < t := by
  apply Classical.byContradiction
  intro h
  have := capacity_mono (show t ≤ d by omega)
  omega

end GridDegree

#print axioms GridDegree.capacity_mono
#print axioms GridDegree.lower
#print axioms GridDegree.nested
#print axioms GridDegree.independent
