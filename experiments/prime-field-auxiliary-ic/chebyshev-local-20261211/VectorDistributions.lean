import DistributionMasks

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def inBin (H : Subgroup FourPerm) (size : Six K → ℕ) (n s f : ℕ) (q : Six K) :=
  (positions q).card = n ∧ size q = s ∧ groupFixers H q = f

variable [Fintype K]

theorem bin_sum (H : Subgroup FourPerm) (size : Six K → ℕ) (n s f : ℕ) :
    Nat.card {q // inBin H size n s f q} =
      ∑ S : EdgeSet, ∑ q : MaskVectors K S,
        hit n s f (positions q.val).card (size q.val) (groupFixers H q.val) := by
  rw [Fintype.sum_fiberwise (positions (K := K)) (fun q =>
    hit n s f (positions q).card (size q) (groupFixers H q))]
  rw [Nat.card_eq_fintype_card,Fintype.card_subtype,← tally_card]
  apply sum_congr rfl
  intro q _
  by_cases h : inBin H size n s f q <;> unfold inBin at h ⊢ <;> simp [tick,hit,h]

theorem klein_vector_bin (n s f : ℕ) :
    Nat.card {q : Six K // inBin kleinSubgroup kleinSize n s f q} =
      kleinVectorBin (Fintype.card K) n s f := by
  rw [bin_sum]
  simp only [klein_contribution]
  exact (Equiv.sum_comp maskEquiv (kleinContribution (Fintype.card K-1) n s f)).symm

theorem matching_vector_bin (n s f : ℕ) :
    Nat.card {q : Six K // inBin matchingSubgroup matchingSize n s f q} =
      matchingVectorBin (Fintype.card K) n s f := by
  rw [bin_sum]
  simp only [matching_contribution]
  exact (Equiv.sum_comp maskEquiv (matchingContribution (Fintype.card K-1) n s f)).symm

-- A quotient class is counted when it has a representative with the given data.
variable {A : Type*}

def classInBin (π : Six K → A) (H : Subgroup FourPerm) (size : Six K → ℕ)
    (n s f : ℕ) (a : A) :=
  ∃ q, π q = a ∧ inBin H size n s f q

omit [Fintype K] in
theorem bin_transport (π : Six K → A) (H : Subgroup FourPerm) (size : Six K → ℕ)
    (wt : A → ℕ) (mass : ℕ)
    (hw : ∀ q, wt (π q) = (positions q).card)
    (hs : ∀ q, size q = Nat.card {r // π r = π q})
    (hp : ∀ q, 0 < size q)
    (hm : ∀ q, size q * groupFixers H q = mass)
    (n s f : ℕ) (q : Six K) :
    inBin H size n s f q ↔ classInBin π H size n s f (π q) := by
  refine ⟨fun h => ⟨q,rfl,h⟩,?_⟩
  rintro ⟨r,hr,h₁,h₂,h₃⟩
  have he : size q = size r := by rw [hs q,hs r,hr]
  have hf : groupFixers H q = groupFixers H r := by
    apply Nat.eq_of_mul_eq_mul_left (hp q)
    rw [hm q,he,hm r]
  exact ⟨by rw [← hw,← hr,hw,h₁],he.trans h₂,hf.trans h₃⟩

theorem bin_product [Finite A] (π : Six K → A) (H : Subgroup FourPerm) (size : Six K → ℕ)
    (n s f : ℕ)
    (hs : ∀ q, size q = Nat.card {r // π r = π q})
    (ht : ∀ q, inBin H size n s f q ↔ classInBin π H size n s f (π q)) :
    Nat.card {q // inBin H size n s f q} =
      Nat.card {a // classInBin π H size n s f a} * s := by
  refine (Nat.card_congr (Equiv.subtypeEquivRight ht)).trans ?_
  apply selected_fibers π (classInBin π H size n s f)
  rintro a ⟨q,rfl,_,hq,_⟩
  exact (hs q).symm.trans hq

theorem klein_bin_iff (n s f : ℕ) (q : Six K) :
    inBin kleinSubgroup kleinSize n s f q ↔
      classInBin kleinOf kleinSubgroup kleinSize n s f (kleinOf q) :=
  bin_transport kleinOf kleinSubgroup kleinSize kleinWeight _ (fun _ => rfl)
    (fun _ => rfl) klein_size_pos klein_stabilizer n s f q

theorem matching_bin_iff (n s f : ℕ) (q : Six K) :
    inBin matchingSubgroup matchingSize n s f q ↔
      classInBin matchingOf matchingSubgroup matchingSize n s f (matchingOf q) :=
  bin_transport matchingOf matchingSubgroup matchingSize matchingWeight _
    (fun q => matching_weight_mk (kleinOf q)) (fun _ => rfl) matching_size_pos
    matching_stabilizer n s f q

#print axioms bin_sum
#print axioms klein_vector_bin
#print axioms matching_vector_bin
#print axioms bin_transport
#print axioms bin_product
#print axioms klein_bin_iff
#print axioms matching_bin_iff

end ChebyshevLocal
