import VectorDistributions

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def kleinClassBin (Q n s f : ℕ) := kleinVectorBin Q n s f / s
def matchingClassBin (Q n s f : ℕ) := matchingVectorBin Q n s f / s

abbrev KleinBinClasses (K : Type*) [Field K] (n s f : ℕ) :=
  {a : KleinClasses K // classInBin kleinOf kleinSubgroup kleinSize n s f a}

abbrev MatchingBinClasses (K : Type*) [Field K] (n s f : ℕ) :=
  {a : MatchingClasses K // classInBin matchingOf matchingSubgroup matchingSize n s f a}

theorem empty_class_bin {A : Type*} (π : Six K → A) (H : Subgroup FourPerm)
    (size : Six K → ℕ) (hp : ∀ q, 0 < size q) (n f : ℕ) :
    IsEmpty {a // classInBin π H size n 0 f a} := by
  constructor
  rintro ⟨a,q,_,_,h,_⟩
  exact (hp q).ne' h

variable [Fintype K]

theorem klein_bin_product (n s f : ℕ) :
    kleinVectorBin (Fintype.card K) n s f = Nat.card (KleinBinClasses K n s f) * s := by
  rw [← klein_vector_bin (K := K)]
  exact bin_product kleinOf kleinSubgroup kleinSize n s f (fun _ => rfl) (klein_bin_iff n s f)

theorem matching_bin_product (n s f : ℕ) :
    matchingVectorBin (Fintype.card K) n s f = Nat.card (MatchingBinClasses K n s f) * s := by
  rw [← matching_vector_bin (K := K)]
  exact bin_product matchingOf matchingSubgroup matchingSize n s f (fun _ => rfl)
    (matching_bin_iff n s f)

theorem vector_bin_divisibility (n s f : ℕ) :
    s ∣ kleinVectorBin (Fintype.card K) n s f ∧ s ∣ matchingVectorBin (Fintype.card K) n s f := by
  rw [klein_bin_product (K := K),matching_bin_product (K := K)]
  exact ⟨dvd_mul_left _ _,dvd_mul_left _ _⟩

theorem empty_size_bins (n f : ℕ) :
    kleinVectorBin (Fintype.card K) n 0 f = 0 ∧ matchingVectorBin (Fintype.card K) n 0 f = 0 ∧
    Nat.card (KleinBinClasses K n 0 f) = 0 ∧ Nat.card (MatchingBinClasses K n 0 f) = 0 := by
  let _ : IsEmpty (KleinBinClasses K n 0 f) :=
    empty_class_bin kleinOf kleinSubgroup kleinSize klein_size_pos n f
  let _ : IsEmpty (MatchingBinClasses K n 0 f) :=
    empty_class_bin matchingOf matchingSubgroup matchingSize matching_size_pos n f
  rw [klein_bin_product (K := K),matching_bin_product (K := K),mul_zero,mul_zero]
  simp [Nat.card_eq_fintype_card]

theorem klein_class_bin (n s f : ℕ) :
    Nat.card (KleinBinClasses K n s f) = kleinClassBin (Fintype.card K) n s f := by
  rw [kleinClassBin,klein_bin_product (K := K)]
  rcases Nat.eq_zero_or_pos s with rfl|hs
  · rw [Nat.div_zero]
    exact (empty_size_bins (K := K) n f).2.2.1
  · rw [Nat.mul_div_cancel _ hs]

theorem matching_class_bin (n s f : ℕ) :
    Nat.card (MatchingBinClasses K n s f) = matchingClassBin (Fintype.card K) n s f := by
  rw [matchingClassBin,matching_bin_product (K := K)]
  rcases Nat.eq_zero_or_pos s with rfl|hs
  · rw [Nat.div_zero]
    exact (empty_size_bins (K := K) n f).2.2.2
  · rw [Nat.mul_div_cancel _ hs]

set_option maxHeartbeats 4000000 in
theorem distribution_examples :
    kleinVectorBin 3 3 32 4 = 64 ∧ kleinClassBin 3 3 32 4 = 2 ∧
    matchingVectorBin 3 3 32 8 = 160 ∧ matchingClassBin 3 3 32 8 = 5 ∧
    matchingClassBin 2 3 0 1 = 0 ∧ matchingVectorBin 4 4 648 3 = 648 := by
  decide +kernel

#print axioms empty_class_bin
#print axioms klein_bin_product
#print axioms matching_bin_product
#print axioms vector_bin_divisibility
#print axioms empty_size_bins
#print axioms klein_class_bin
#print axioms matching_class_bin
#print axioms distribution_examples

end ChebyshevLocal
