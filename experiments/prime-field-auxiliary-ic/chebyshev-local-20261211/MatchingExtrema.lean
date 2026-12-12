import MatchingSharp

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def kleinPeakNumber (Q : ℕ) := if Q = 2 then 8 else 3
def matchingPeakNumber (Q : ℕ) := if Q = 2 then 2 else 1

theorem mask_card_filter (P : EdgeSet → Prop) [DecidablePred P] :
    Nat.card {S : EdgeSet // P S} = (univ.filter fun w => P (bitSet w)).card := by
  have h : Nat.card {S : EdgeSet // P S} = Nat.card {w : Pattern6 // P (bitSet w)} :=
    (Nat.card_congr (Equiv.subtypeEquiv maskEquiv (fun _ => Iff.rfl))).symm
  rw [h,Nat.card_eq_fintype_card,Fintype.card_subtype]

theorem peak_mask_counts (Q : ℕ) :
    Nat.card {S : EdgeSet // kleinPeak Q S} = kleinPeakNumber Q * 4 ∧
    Nat.card {S : EdgeSet // matchingPeak Q S} = matchingPeakNumber Q * 8 := by
  by_cases h : Q = 2
  · subst Q
    rw [mask_card_filter,mask_card_filter]
    decide +kernel
  · have he : kleinPeak Q = kleinPeak 3 := by
      funext S
      simp [kleinPeak,h]
    have hm : matchingPeak Q = matchingPeak 3 := by
      funext S
      rw [matchingPeak,matchingPeak,he]
    rw [he,hm,kleinPeakNumber,matchingPeakNumber,ite_eq_right h,ite_eq_right h,
      mask_card_filter,mask_card_filter]
    decide +kernel

variable [Fintype K]

theorem peak_support_vectors (P : EdgeSet → Prop)
    (h : ∀ S, P S → kleinPeak (Fintype.card K) S) :
    Nat.card {q : Six K // P (positions q)} =
      Nat.card {S : EdgeSet // P S} * (Fintype.card K-1)^4 := by
  apply selected_fibers positions P
  intro S hS
  rw [vectors_on]
  rcases (h S hS).2 with hQ|hw
  · simp [hQ]
  · rw [hw]

theorem largest_klein_vectors :
    Nat.card {q : Six K // kleinSize q = 4*(Fintype.card K-1)^4} =
      kleinPeakNumber (Fintype.card K) * (4*(Fintype.card K-1)^4) := by
  have h := peak_support_vectors (K := K) (kleinPeak (Fintype.card K)) (fun _ => id)
  rw [(peak_mask_counts _).1,mul_assoc] at h
  exact (Nat.card_congr (Equiv.subtypeEquivRight klein_peak)).trans h

theorem largest_matching_vectors :
    Nat.card {q : Six K // matchingSize q = 8*(Fintype.card K-1)^4} =
      matchingPeakNumber (Fintype.card K) * (8*(Fintype.card K-1)^4) := by
  have h := peak_support_vectors (K := K) (matchingPeak (Fintype.card K)) (fun _ => And.left)
  rw [(peak_mask_counts _).2,mul_assoc] at h
  exact (Nat.card_congr (Equiv.subtypeEquivRight matching_peak)).trans h

def kleinLargest (a : KleinClasses K) :=
  Nat.card (KleinVectors a) = 4*(Fintype.card K-1)^4

def matchingLargest (a : MatchingClasses K) :=
  Nat.card {q : Six K // matchingOf q = a} = 8*(Fintype.card K-1)^4

theorem largest_klein_classes :
    Nat.card {a : KleinClasses K // kleinLargest a} = kleinPeakNumber (Fintype.card K) := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  have h := selected_fibers (kleinOf (K := K)) kleinLargest (4*(Fintype.card K-1)^4)
    (fun _ ha => ha)
  exact Nat.eq_of_mul_eq_mul_right (by positivity) (h.symm.trans largest_klein_vectors)

theorem largest_matching_classes :
    Nat.card {a : MatchingClasses K // matchingLargest a} =
      matchingPeakNumber (Fintype.card K) := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  have h := selected_fibers (matchingOf (K := K)) matchingLargest (8*(Fintype.card K-1)^4)
    (fun _ ha => ha)
  exact Nat.eq_of_mul_eq_mul_right (by positivity) (h.symm.trans largest_matching_vectors)

#print axioms mask_card_filter
#print axioms peak_mask_counts
#print axioms peak_support_vectors
#print axioms largest_klein_vectors
#print axioms largest_matching_vectors
#print axioms largest_klein_classes
#print axioms largest_matching_classes

end ChebyshevLocal
