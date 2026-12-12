import SpectrumMass

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem positive_patterns (g : Pattern6 → ℕ) :
    0 < ∑ w, g w ↔ ∃ w, 0 < g w := by
  simp only [Nat.pos_iff_ne_zero,ne_eq,sum_eq_zero_iff_of_nonneg (fun _ _ => Nat.zero_le _),
    mem_univ,true_implies,not_forall]

theorem spectrum_image (x : ℕ × ℕ × ℕ) (L : List SizeCode) (b t : ℕ) :
    x ∈ L.map (realizeRow b t) ↔ x ∈ L.toFinset.image (realizeRow b t) := by
  simp only [List.mem_map,mem_image,List.mem_toFinset]

theorem klein_occupied {Q : ℕ} (hQ : 1 < Q) (n s f : ℕ) :
    (n,s,f) ∈ kleinSpectrum (Q-1) ↔ 0 < kleinVectorBin Q n s f := by
  have ht : 0 < Q-1 := Nat.sub_pos_of_lt hQ
  rw [kleinVectorBin,positive_patterns,kleinSpectrum,spectrum_image,← klein_codes,image_image]
  simp only [mem_image,mem_univ,true_and,Function.comp_apply,klein_term_pos ht]

theorem matching_occupied {Q : ℕ} (hQ : 1 < Q) (n s f : ℕ) :
    (n,s,f) ∈ matchingSpectrum (Q-1) ↔ 0 < matchingVectorBin Q n s f := by
  have ht : 0 < Q-1 := Nat.sub_pos_of_lt hQ
  rw [matchingVectorBin,positive_patterns,matchingSpectrum,spectrum_image,
    ← matching_codes (decide (Nat.gcd 2 (Q-1) < Q-1))]
  simp only [matching_term_pos ht,mem_image,mem_biUnion,mem_univ,true_and]
  constructor
  · rintro ⟨c,⟨w,hw⟩,he⟩
    exact ⟨w,c,hw,he⟩
  · rintro ⟨w,c,hw,he⟩
    exact ⟨c,⟨w,hw⟩,he⟩

variable [Fintype K]

theorem klein_vector_occupied (n s f : ℕ) :
    (n,s,f) ∈ kleinSpectrum (Fintype.card K-1) ↔
      0 < Nat.card {q : Six K // inBin kleinSubgroup kleinSize n s f q} := by
  rw [klein_vector_bin,klein_occupied Fintype.one_lt_card]

theorem matching_vector_occupied (n s f : ℕ) :
    (n,s,f) ∈ matchingSpectrum (Fintype.card K-1) ↔
      0 < Nat.card {q : Six K // inBin matchingSubgroup matchingSize n s f q} := by
  rw [matching_vector_bin,matching_occupied Fintype.one_lt_card]

theorem klein_class_occupied (n s f : ℕ) :
    (n,s,f) ∈ kleinSpectrum (Fintype.card K-1) ↔
      0 < Nat.card (KleinBinClasses K n s f) := by
  rw [klein_occupied Fintype.one_lt_card,klein_bin_product (K := K),positive_factors]
  rcases Nat.eq_zero_or_pos s with rfl|hs
  · rw [(empty_size_bins (K := K) n f).2.2.1]
    simp
  · simp [hs]

theorem matching_class_occupied (n s f : ℕ) :
    (n,s,f) ∈ matchingSpectrum (Fintype.card K-1) ↔
      0 < Nat.card (MatchingBinClasses K n s f) := by
  rw [matching_occupied Fintype.one_lt_card,matching_bin_product (K := K),positive_factors]
  rcases Nat.eq_zero_or_pos s with rfl|hs
  · rw [(empty_size_bins (K := K) n f).2.2.2]
    simp
  · simp [hs]

#print axioms positive_patterns
#print axioms spectrum_image
#print axioms klein_occupied
#print axioms matching_occupied
#print axioms klein_vector_occupied
#print axioms matching_vector_occupied
#print axioms klein_class_occupied
#print axioms matching_class_occupied

end ChebyshevLocal
