import DirectMatching

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem swap_moves_pair (S : EdgeSet) (hk : completePairs S = 2) :
    ¬ pairsFixed (Equiv.swap 1 2) S := by
  intro hf
  have hz (i : Fin 3) (hi : i ∈ livePairs S) : i = 0 := by
    have h := hf i hi
    fin_cases i <;> simp at h ⊢
  have hc : (livePairs S).card ≤ 1 :=
    card_le_one.mpr (fun i hi j hj => (hz i hi).trans (hz j hj).symm)
  rw [live_card,hk] at hc
  omega

def matchingLabelCount (t k : ℕ) := if k ≤ 1 then 1 else if k = 2 then Nat.gcd 2 t else t

def matchingMaskLaw (t : ℕ) (S : EdgeSet) :=
  if balancedEdges S then t^(S.card-(completePairs S-1)) * matchingLabelCount t (completePairs S)
  else 0

variable [Fintype K]

theorem stable_label_count {S : EdgeSet} {s : FourPerm} (h : reflectionLift s)
    (hs : maskStable s S) :
    maskCount K s S = matchingLabelCount (Fintype.card K-1) (completePairs S) := by
  unfold matchingLabelCount
  split
  next hk => exact mask_small hs hk
  next hk =>
    split
    next he =>
      rw [mask_two h hs he,ite_eq_right (swap_moves_pair S he)]
    next he =>
      rw [mask_full h (by omega : 3 ≤ completePairs S)]
      rw [show matchingFixes (Equiv.swap 1 2) = 1 by decide +kernel]
      rfl

theorem stable_matching_count {S : EdgeSet} {s : FourPerm} (h : reflectionLift s)
    (hs : maskStable s S) :
    ∑ q : MaskVectors K S, tick (intactMatching q.val) =
      (Fintype.card K-1)^(S.card-orbitExponent S) * maskCount K s S := by
  have hp (q : MaskVectors K S) :
      intactMatching q.val ↔ moveClass s (labelOn S q).val = (labelOn S q).val := by
    change _ ↔ moveClass s (diagClass q.val) = diagClass q.val
    rw [intact_products,fixed_products q.val h,q.property]
    simp only [show admitsReflection S from ⟨s,h,hs⟩,hs,true_and]
    rfl
  rw [mask_switch,mul_comm]
  have he := selected_fibers (labelOn (K := K) S)
    (fun z => moveClass s z.val = z.val) _ (fun z _ => mask_fiber_size S z)
  rw [← he,← tally,tally_card,← Fintype.card_subtype,← Nat.card_eq_fintype_card]
  exact Nat.card_congr (Equiv.subtypeEquivRight hp)

theorem matching_mask_count (S : EdgeSet) :
    ∑ q : MaskVectors K S, tick (intactMatching q.val) =
      matchingMaskLaw (Fintype.card K-1) S := by
  unfold matchingMaskLaw
  split
  next hb =>
    obtain ⟨s,h,hs⟩ := (balanced_lift S).mpr hb
    rw [stable_matching_count h hs,stable_label_count h hs]
    rfl
  next hb =>
    apply sum_eq_zero
    intro q _
    have hn : ¬ intactMatching q.val := by
      rw [matching_criterion,q.property]
      simp [hb]
    simp [tick,hn]

#print axioms swap_moves_pair
#print axioms stable_label_count
#print axioms stable_matching_count
#print axioms matching_mask_count

end ChebyshevLocal
