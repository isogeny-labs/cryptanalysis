import SubgroupKernel

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def kleinPeak (Q : ℕ) (S : EdgeSet) :=
  2 ≤ partialPairs S ∧ (Q = 2 ∨ S.card = 4)

def matchingPeak (Q : ℕ) (S : EdgeSet) :=
  kleinPeak Q S ∧ ¬ balancedEdges S

instance (Q : ℕ) (S : EdgeSet) : Decidable (kleinPeak Q S) := by
  unfold kleinPeak
  infer_instance

instance (Q : ℕ) (S : EdgeSet) : Decidable (matchingPeak Q S) := by
  unfold matchingPeak
  infer_instance

theorem peak_mask_facts (S : EdgeSet) :
    S.card - orbitExponent S ≤ 4 ∧
    (2 ≤ partialPairs S → orbitExponent S = 0 ∧
      (balancedEdges S → 1 ∉ livePairs S ∧ 2 ∉ livePairs S)) := by
  have key : ∀ w : Pattern6, let A := bitSet w
      (A.card - orbitExponent A ≤ 4 ∧
        (2 ≤ partialPairs A → orbitExponent A = 0 ∧
          (balancedEdges A → 1 ∉ livePairs A ∧ 2 ∉ livePairs A))) := by decide +kernel
  obtain ⟨w,rfl⟩ := maskEquiv.surjective S
  exact key w

theorem klein_peak_iff {Q : ℕ} (hQ : 1 < Q) (S : EdgeSet) :
    kleinSizeAt (Q-1) S = 4*(Q-1)^4 ↔ kleinPeak Q S := by
  have ht : 0 < Q-1 := by omega
  have hp : 0 < (Q-1)^4 := pow_pos ht _
  have hb := (peak_mask_facts S).1
  have he := Nat.pow_le_pow_right ht hb
  unfold kleinSizeAt kleinPeak
  by_cases hd : 2 ≤ partialPairs S
  · have hw : kleinWidth S = 4 := by unfold kleinWidth; split_ifs <;> omega
    have hz := ((peak_mask_facts S).2 hd).1
    rw [hw,hz,Nat.sub_zero]
    rw [hz,Nat.sub_zero] at hb
    by_cases h : Q = 2
    · simp [h,hd]
    have ht' : 1 < Q-1 := by omega
    simp only [hd,h,false_or,true_and]
    constructor
    · intro eq
      by_contra hn
      have hl : (Q-1)^S.card < (Q-1)^4 := Nat.pow_lt_pow_right ht' (by omega)
      omega
    · intro h4
      rw [h4]
  · have hw : kleinWidth S = 1 ∨ kleinWidth S = 2 := by unfold kleinWidth; split_ifs <;> omega
    rcases hw with hw|hw <;> rw [hw] <;> omega

theorem peak_intact (q : Six K) (hd : 2 ≤ partialPairs (positions q)) :
    intactMatching q ↔ balancedEdges (positions q) := by
  rw [matching_criterion]
  refine ⟨And.left, fun h => ⟨h,Or.inl ?_⟩⟩
  obtain ⟨hb,hc⟩ := ((peak_mask_facts _).2 hd).2 h
  rw [product_live] at hb hc
  exact (not_ne_iff.mp hb).trans (not_ne_iff.mp hc).symm

variable [Fintype K]

theorem klein_peak (q : Six K) :
    kleinSize q = 4*(Fintype.card K-1)^4 ↔ kleinPeak (Fintype.card K) (positions q) := by
  rw [klein_size,klein_peak_iff Fintype.one_lt_card]

theorem matching_peak_factor (q : Six K) :
    matchingSize q = 8*(Fintype.card K-1)^4 ↔
      kleinSize q = 4*(Fintype.card K-1)^4 ∧ ¬ intactMatching q := by
  have hb := (klein_sharp q).1
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  have hp : 0 < (Fintype.card K-1)^4 := pow_pos ht _
  rw [matching_size,direct_matching,matchingOf,matching_multiplicity]
  change kleinSize q * (if intactMatching q then 1 else 2) = _ ↔ _
  split
  · rename_i h
    exact iff_of_false (by omega) (fun a => a.2 h)
  · rename_i h
    exact ⟨fun he => ⟨by omega,h⟩,fun he => by omega⟩

theorem matching_peak (q : Six K) :
    matchingSize q = 8*(Fintype.card K-1)^4 ↔ matchingPeak (Fintype.card K) (positions q) := by
  rw [matching_peak_factor,klein_peak,matchingPeak]
  exact and_congr_right fun h => not_congr (peak_intact q h.1)

theorem matching_peak_attained :
    ∃ q : Six K, kleinSize q = 4*(Fintype.card K-1)^4 ∧
      matchingSize q = 8*(Fintype.card K-1)^4 ∧
      groupFixers kleinSubgroup q = Fintype.card K-1 ∧
      groupFixers matchingSubgroup q = Fintype.card K-1 := by
  let S : EdgeSet := {0,1,2,4}
  let q := fillSupport (K := K) S 1
  have hs : matchingPeak (Fintype.card K) (positions q) := by
    rw [show positions q = S from fill_positions _ _]
    exact ⟨⟨by decide +kernel,Or.inr (by decide +kernel)⟩,by decide +kernel⟩
  have hk := (klein_peak q).mpr hs.1
  have hm := (matching_peak q).mpr hs
  exact ⟨q,hk,hm,(klein_sharp q).2.mp hk,(matching_sharp q).2.mp hm⟩

#print axioms peak_mask_facts
#print axioms klein_peak_iff
#print axioms peak_intact
#print axioms klein_peak
#print axioms matching_peak_factor
#print axioms matching_peak
#print axioms matching_peak_attained

end ChebyshevLocal
