import SizeCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def hasMass (L : List OrbitTriple) (B : ℕ) :=
  0 < B ∧ ∀ r ∈ L, r.2.1 * r.2.2 = B

theorem size_iff_fix {L : List OrbitTriple} {B : ℕ} (h : hasMass L B)
    {x y : OrbitTriple} (hx : x ∈ L) (hy : y ∈ L) :
    x.2.1 = y.2.1 ↔ x.2.2 = y.2.2 := by
  have he := (h.2 x hx).trans (h.2 y hy).symm
  have hp := (positive_factors _ _).mp ((h.2 x hx).symm ▸ h.1 :
    0 < x.2.1 * x.2.2)
  constructor
  · intro hs
    rw [← hs] at he
    exact Nat.eq_of_mul_eq_mul_left hp.1 he
  · intro hf
    rw [← hf] at he
    exact Nat.eq_of_mul_eq_mul_right hp.2 he

theorem fixing_criterion {L : List SizeCode} {b t B : ℕ} (ht : 0 < t)
    (hm : hasMass (L.map (realizeRow b t)) B) {x y : SizeCode} (hx : x ∈ L) (hy : y ∈ L) :
    (realizeRow b t x).2.2 = (realizeRow b t y).2.2 ↔ samePower t x.2 y.2 := by
  rw [← size_iff_fix hm (List.mem_map_of_mem hx) (List.mem_map_of_mem hy)]
  exact power_criterion ht x.2 y.2

theorem fixers_count {L : List OrbitTriple} {B : ℕ} (h : hasMass L B) :
    (fixersOf L).card = (sizesOf L).card := by
  have div (r : OrbitTriple) (hr : r ∈ L) : B / r.2.1 = r.2.2 := by
    have hp : 0 < r.2.1 := ((positive_factors _ _).mp
      ((h.2 r hr).symm ▸ h.1 : 0 < r.2.1 * r.2.2)).1
    rw [← h.2 r hr,Nat.mul_div_cancel_left _ hp]
  have he : fixersOf L = (sizesOf L).image (fun s => B / s) := by
    rw [sizesOf,image_image,fixersOf]
    exact image_congr (fun r hr => (div r (List.mem_toFinset.mp hr)).symm)
  rw [he]
  apply card_image_iff.mpr
  intro a ha b hb
  obtain ⟨x,hx,rfl⟩ := mem_image.mp ha
  obtain ⟨y,hy,rfl⟩ := mem_image.mp hb
  have hx' := List.mem_toFinset.mp hx
  have hy' := List.mem_toFinset.mp hy
  intro e
  exact (size_iff_fix h hx' hy').mpr ((div x hx').symm.trans (e.trans (div y hy')))

variable [Fintype K]

theorem klein_mass_table :
    hasMass (kleinSpectrum (Fintype.card K-1)) (4*(Fintype.card K-1)^5) := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  refine ⟨by positivity,?_⟩
  rintro ⟨n,s,f⟩ h
  obtain ⟨⟨q,_,hs,hf⟩⟩ := (Nat.card_pos_iff.mp ((klein_vector_occupied n s f).mp h)).1
  exact hs ▸ hf ▸ klein_stabilizer q

theorem matching_mass_table :
    hasMass (matchingSpectrum (Fintype.card K-1)) (8*(Fintype.card K-1)^5) := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  refine ⟨by positivity,?_⟩
  rintro ⟨n,s,f⟩ h
  obtain ⟨⟨q,_,hs,hf⟩⟩ := (Nat.card_pos_iff.mp ((matching_vector_occupied n s f).mp h)).1
  exact hs ▸ hf ▸ matching_stabilizer q

theorem klein_fixers_count :
    (fixersOf (kleinSpectrum (Fintype.card K-1))).card = kleinSizeCount (Fintype.card K-1) :=
  (fixers_count (klein_mass_table (K := K))).trans
    (klein_sizes_count (Nat.sub_pos_of_lt Fintype.one_lt_card))

theorem matching_fixers_count :
    (fixersOf (matchingSpectrum (Fintype.card K-1))).card = matchingSizeCount (Fintype.card K-1) :=
  (fixers_count (matching_mass_table (K := K))).trans
    (matching_sizes_count (Nat.sub_pos_of_lt Fintype.one_lt_card))

#print axioms size_iff_fix
#print axioms fixing_criterion
#print axioms fixers_count
#print axioms klein_mass_table
#print axioms matching_mass_table
#print axioms klein_fixers_count
#print axioms matching_fixers_count

end ChebyshevLocal
