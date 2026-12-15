namespace PairLift

-- Columns split into a lower part and the quadratic head. For a
-- given head choose a lower part cancelling its image in the quotient.
theorem heads {L H K : Type} [Add K] [Neg K] [Zero K]
    (low : L → K) (high : H → K) (rows : L → H → Prop)
    (neg : ∀ x : K, -x + x = 0)
    (interpolate : ∀ x, ∃ l, low l = x)
    (complete : ∀ l h, low l + high h = 0 → rows l h) :
    ∀ h, ∃ l, rows l h := by
  intro h
  obtain ⟨l, hl⟩ := interpolate (-(high h))
  exact ⟨l, complete l h (by rw [hl, neg])⟩

-- A kernel correction can clear the omitted coordinates.
theorem trim {V W K : Type} [Sub V] [Sub W] [Sub K] [Zero W] [Zero K]
    (image : V → W) (omitted : V → K)
    (subImage : ∀ x y, image (x-y) = image x - image y)
    (subOmitted : ∀ x y, omitted (x-y) = omitted x - omitted y)
    (rightZero : ∀ x : W, x - 0 = x)
    (cancel : ∀ x : K, x - x = 0)
    (adjust : ∀ k, ∃ y, image y = 0 ∧ omitted y = k) :
    ∀ x, ∃ z, image z = image x ∧ omitted z = 0 := by
  intro x
  obtain ⟨y,hy,ho⟩ := adjust (omitted x)
  exact ⟨x-y, by rw [subImage, hy, rightZero], by rw [subOmitted, ho, cancel]⟩

theorem rank (columns plain grid n r : Nat)
    (sizes : n ≤ grid ∧ grid ≤ plain ∧ plain ≤ columns)
    (lower : columns-plain + (plain-grid) + (grid-n) ≤ r)
    (upper : r+n ≤ columns) : r+n = columns := by omega

theorem minima (slots count : Nat) (linear : 54 ≤ slots)
    (small : slots*(slots+1)/2 ≤ count + 3) :
    50 ≤ slots - 4 ∧ 1482 ≤ count := by
  have h : 2970 ≤ slots*(slots+1) := Nat.mul_le_mul linear (Nat.succ_le_succ linear)
  omega
end PairLift
#print axioms PairLift.heads
#print axioms PairLift.trim
#print axioms PairLift.rank
#print axioms PairLift.minima
