import SizeCoincidences

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

abbrev OrbitTriple := ℕ × ℕ × ℕ

def sizesOf (L : List OrbitTriple) := L.toFinset.image (fun r => r.2.1)
def fixersOf (L : List OrbitTriple) := L.toFinset.image (fun r => r.2.2)

def kleinSizeCount (t : ℕ) :=
  if t = 1 then 3 else if t = 2 then 6 else if t = 4 then 8 else 10

def matchingSizeCount (t : ℕ) :=
  if t = 1 then 4 else if t = 2 then 7 else if t = 4 then 10 else if t = 8 then 13 else 14

theorem projected_sizes (L : List SizeCode) (b t : ℕ) :
    sizesOf (L.map (realizeRow b t)) = (powersOf L).image (powerValue t) := by
  ext s
  simp only [sizesOf,powersOf,mem_image,List.mem_toFinset,List.mem_map]
  constructor
  · rintro ⟨_,⟨x,hx,rfl⟩,he⟩
    exact ⟨x.2,⟨x,hx,rfl⟩,he⟩
  · rintro ⟨_,⟨x,hx,rfl⟩,he⟩
    exact ⟨_,⟨x,hx,rfl⟩,he⟩

theorem klein_sizes_count {t : ℕ} (ht : 0 < t) :
    (sizesOf (kleinSpectrum t)).card = kleinSizeCount t := by
  rw [kleinSpectrum,projected_sizes]
  by_cases h : 8 < t
  · rw [card_image_iff.mpr (large_power_injective h _ (by decide +kernel)),
      show kleinSizeCount t = 10 by unfold kleinSizeCount; split_ifs <;> omega]
    decide +kernel
  · interval_cases t <;> decide +kernel

theorem matching_sizes_count {t : ℕ} (ht : 0 < t) :
    (sizesOf (matchingSpectrum t)).card = matchingSizeCount t := by
  rw [matchingSpectrum,projected_sizes]
  by_cases h : 8 < t
  · rw [show decide (1 < t) = true from decide_eq_true (by omega),
      card_image_iff.mpr (large_power_injective h _ (by decide +kernel)),
      show matchingSizeCount t = 14 by unfold matchingSizeCount; split_ifs <;> omega]
    decide +kernel
  · interval_cases t <;> decide +kernel

theorem klein_exceptional {Q : ℕ} (hQ : 1 < Q) :
    extraCollision kleinRows (Q-1) ↔ Q = 2 ∨ Q = 3 ∨ Q = 5 := by
  rw [extra_iff_drop,← projected_sizes kleinRows 4,← kleinSpectrum,
    klein_sizes_count (Nat.sub_pos_of_lt hQ),
    show (powersOf kleinRows).card = 10 by decide +kernel]
  unfold kleinSizeCount
  split_ifs <;> omega

theorem matching_exceptional {Q : ℕ} (hQ : 1 < Q) :
    extraCollision (matchingRows (decide (1 < Q-1))) (Q-1) ↔
      Q = 2 ∨ Q = 3 ∨ Q = 5 ∨ Q = 9 := by
  have hc : ∀ b, (powersOf (matchingRows b)).card = 14 := by decide +kernel
  rw [extra_iff_drop,← projected_sizes _ 8,← matchingSpectrum,
    matching_sizes_count (Nat.sub_pos_of_lt hQ),hc]
  unfold matchingSizeCount
  split_ifs <;> omega

#print axioms projected_sizes
#print axioms klein_sizes_count
#print axioms matching_sizes_count
#print axioms klein_exceptional
#print axioms matching_exceptional

end ChebyshevLocal
