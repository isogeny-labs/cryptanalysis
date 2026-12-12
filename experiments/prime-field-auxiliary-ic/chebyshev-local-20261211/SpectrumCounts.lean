import SpectrumOccupancy

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def weightSize (row : ℕ × ℕ × ℕ) := (row.1,row.2.1)

theorem klein_no_repeats {t : ℕ} (ht : 0 < t) : (kleinSpectrum t).Nodup := by
  have h2 : 0 < t^2 := pow_pos ht _
  have h3 : 0 < t^3 := pow_pos ht _
  have h4 : t^3 ≤ t^4 := Nat.pow_le_pow_right ht (by decide)
  apply List.Nodup.of_map weightSize
  simp [kleinSpectrum,kleinRows,realizeRow,weightSize]
  omega

theorem matching_no_repeats {t : ℕ} (ht : 0 < t) : (matchingSpectrum t).Nodup := by
  have h2 : 0 < t^2 := pow_pos ht _
  have h3 : 0 < t^3 := pow_pos ht _
  have h4 : t^3 ≤ t^4 := Nat.pow_le_pow_right ht (by decide)
  apply List.Nodup.of_map weightSize
  by_cases h : 1 < t
  · simp [matchingSpectrum,matchingRows,h,realizeRow,weightSize]
    omega
  · have he : t = 1 := by omega
    subst t
    decide +kernel

theorem klein_spectrum_count {Q : ℕ} (hQ : 1 < Q) :
    (kleinSpectrum (Q-1)).toFinset.card = 10 := by
  rw [List.toFinset_card_of_nodup (klein_no_repeats (Nat.sub_pos_of_lt hQ))]
  simp [kleinSpectrum,kleinRows]

theorem matching_spectrum_count {Q : ℕ} (hQ : 1 < Q) :
    (matchingSpectrum (Q-1)).toFinset.card = if Q = 2 then 15 else 16 := by
  rw [List.toFinset_card_of_nodup (matching_no_repeats (Nat.sub_pos_of_lt hQ))]
  by_cases h : Q = 2
  · subst Q
    decide +kernel
  · have ht : 1 < Q-1 := by omega
    simp [matchingSpectrum,matchingRows,h,ht]

def occupiedTriples (G : ℕ → ℕ → ℕ → ℕ) :=
  {x : ℕ × ℕ × ℕ // 0 < G x.1 x.2.1 x.2.2}

theorem occupied_count (G : ℕ → ℕ → ℕ → ℕ) (L : List (ℕ × ℕ × ℕ))
    (h : ∀ n s f, (n,s,f) ∈ L ↔ 0 < G n s f) :
    Nat.card (occupiedTriples G) = L.toFinset.card := by
  have he : Nat.card (occupiedTriples G) = Nat.card ↥L.toFinset := by
    apply Nat.card_congr
    refine Equiv.subtypeEquivRight ?_
    rintro ⟨n,s,f⟩
    exact (h n s f).symm.trans List.mem_toFinset.symm
  rw [he,Nat.card_eq_fintype_card,Fintype.card_coe]

theorem klein_triples {Q : ℕ} (hQ : 1 < Q) :
    Nat.card (occupiedTriples (kleinVectorBin Q)) = 10 :=
  (occupied_count _ _ (klein_occupied hQ)).trans (klein_spectrum_count hQ)

theorem matching_triples {Q : ℕ} (hQ : 1 < Q) :
    Nat.card (occupiedTriples (matchingVectorBin Q)) = if Q = 2 then 15 else 16 :=
  (occupied_count _ _ (matching_occupied hQ)).trans (matching_spectrum_count hQ)

theorem two_pair_gap {t : ℕ} (ht : 0 < t) :
    Nat.gcd 2 t < t ↔ 2 < t := by
  by_cases h : 2 < t
  · exact iff_of_true (lt_of_le_of_lt (Nat.gcd_le_left t (by decide)) h) h
  · have he : t = 1 ∨ t = 2 := by omega
    rcases he with rfl|rfl <;> decide

variable [Fintype K]

theorem klein_class_triples :
    Nat.card (occupiedTriples (kleinClassBin (Fintype.card K))) = 10 := by
  refine (occupied_count _ (kleinSpectrum (Fintype.card K-1)) ?_).trans
    (klein_spectrum_count Fintype.one_lt_card)
  intro n s f
  rw [← klein_class_bin (K := K)]
  exact klein_class_occupied n s f

theorem matching_class_triples :
    Nat.card (occupiedTriples (matchingClassBin (Fintype.card K))) =
      if Fintype.card K = 2 then 15 else 16 := by
  refine (occupied_count _ (matchingSpectrum (Fintype.card K-1)) ?_).trans
    (matching_spectrum_count Fintype.one_lt_card)
  intro n s f
  rw [← matching_class_bin (K := K)]
  exact matching_class_occupied n s f

#print axioms klein_no_repeats
#print axioms matching_no_repeats
#print axioms klein_spectrum_count
#print axioms matching_spectrum_count
#print axioms occupied_count
#print axioms klein_triples
#print axioms matching_triples
#print axioms two_pair_gap
#print axioms klein_class_triples
#print axioms matching_class_triples

end ChebyshevLocal
