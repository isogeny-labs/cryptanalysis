import SizeFixers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def weightsAt (L : List OrbitTriple) (s : ℕ) :=
  (L.filter fun r => r.2.1 == s).map Prod.fst

def sizeTable (L : List OrbitTriple) :=
  ((L.map fun r => r.2.1).eraseDups).map fun s => (s,weightsAt L s)

theorem weights_at (L : List OrbitTriple) (s n : ℕ) :
    n ∈ weightsAt L s ↔ ∃ f, (n,s,f) ∈ L := by
  simp only [weightsAt,List.mem_map,List.mem_filter,beq_iff_eq]
  constructor
  · rintro ⟨⟨m,u,f⟩,⟨h,hu⟩,hm⟩
    change u = s at hu
    change m = n at hm
    exact ⟨f,hm ▸ hu ▸ h⟩
  · rintro ⟨f,h⟩
    exact ⟨(n,s,f),⟨h,rfl⟩,rfl⟩

theorem size_table_mem (L : List OrbitTriple) (s : ℕ) (W : List ℕ) :
    (s,W) ∈ sizeTable L ↔ s ∈ sizesOf L ∧ W = weightsAt L s := by
  simp only [sizeTable,List.mem_map,List.mem_eraseDups,Prod.mk.injEq,
    sizesOf,mem_image,List.mem_toFinset]
  constructor
  · rintro ⟨_,h,rfl,rfl⟩
    exact ⟨h,rfl⟩
  · rintro ⟨h,rfl⟩
    exact ⟨s,h,rfl,rfl⟩

def projectionLaw (G : ℕ → ℕ → ℕ → ℕ) (L : List OrbitTriple) (N : ℕ) :=
  (∀ s n, n ∈ weightsAt L s ↔ ∃ f, 0 < G n s f) ∧
  Nat.card {s : ℕ // ∃ n f, 0 < G n s f} = N ∧
  Nat.card {f : ℕ // ∃ n s, 0 < G n s f} = N

theorem project_counts (G : ℕ → ℕ → ℕ → ℕ) (L : List OrbitTriple) (N : ℕ)
    (h : ∀ n s f, (n,s,f) ∈ L ↔ 0 < G n s f)
    (hs : (sizesOf L).card = N) (hf : (fixersOf L).card = N) :
    projectionLaw G L N := by
  refine ⟨fun s n => (weights_at L s n).trans (exists_congr (h n s)),?_,?_⟩
  · have he (s : ℕ) : (∃ n f, 0 < G n s f) ↔ s ∈ sizesOf L := by
      simp only [sizesOf,mem_image,List.mem_toFinset,← h]
      constructor
      · rintro ⟨n,f,hm⟩
        exact ⟨(n,s,f),hm,rfl⟩
      · rintro ⟨⟨n,u,f⟩,hm,hu⟩
        change u = s at hu
        exact ⟨n,f,hu ▸ hm⟩
    have hc := Nat.card_congr (Equiv.subtypeEquivRight he)
    rw [hc,Nat.card_eq_fintype_card,Fintype.card_coe,hs]
  · have he (f : ℕ) : (∃ n s, 0 < G n s f) ↔ f ∈ fixersOf L := by
      simp only [fixersOf,mem_image,List.mem_toFinset,← h]
      constructor
      · rintro ⟨n,s,hm⟩
        exact ⟨(n,s,f),hm,rfl⟩
      · rintro ⟨⟨n,s,u⟩,hm,hu⟩
        change u = f at hu
        exact ⟨n,s,hu ▸ hm⟩
    have hc := Nat.card_congr (Equiv.subtypeEquivRight he)
    rw [hc,Nat.card_eq_fintype_card,Fintype.card_coe,hf]

variable [Fintype K]

theorem klein_vector_projections :
    projectionLaw (fun n s f => Nat.card {q : Six K // inBin kleinSubgroup kleinSize n s f q})
      (kleinSpectrum (Fintype.card K-1)) (kleinSizeCount (Fintype.card K-1)) :=
  project_counts _ _ _ klein_vector_occupied
    (klein_sizes_count (Nat.sub_pos_of_lt Fintype.one_lt_card)) (klein_fixers_count (K := K))

theorem klein_class_projections :
    projectionLaw (fun n s f => Nat.card (KleinBinClasses K n s f))
      (kleinSpectrum (Fintype.card K-1)) (kleinSizeCount (Fintype.card K-1)) :=
  project_counts _ _ _ klein_class_occupied
    (klein_sizes_count (Nat.sub_pos_of_lt Fintype.one_lt_card)) (klein_fixers_count (K := K))

theorem matching_vector_projections :
    projectionLaw (fun n s f => Nat.card {q : Six K // inBin matchingSubgroup matchingSize n s f q})
      (matchingSpectrum (Fintype.card K-1)) (matchingSizeCount (Fintype.card K-1)) :=
  project_counts _ _ _ matching_vector_occupied
    (matching_sizes_count (Nat.sub_pos_of_lt Fintype.one_lt_card)) (matching_fixers_count (K := K))

theorem matching_class_projections :
    projectionLaw (fun n s f => Nat.card (MatchingBinClasses K n s f))
      (matchingSpectrum (Fintype.card K-1)) (matchingSizeCount (Fintype.card K-1)) :=
  project_counts _ _ _ matching_class_occupied
    (matching_sizes_count (Nat.sub_pos_of_lt Fintype.one_lt_card)) (matching_fixers_count (K := K))

#print axioms weights_at
#print axioms size_table_mem
#print axioms project_counts
#print axioms klein_vector_projections
#print axioms klein_class_projections
#print axioms matching_vector_projections
#print axioms matching_class_projections

end ChebyshevLocal
