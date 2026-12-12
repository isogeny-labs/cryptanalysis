import LabelStabilizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def combinedSetoid (K : Type*) [Field K] : Setoid (AllEdges K) where
  r := combined
  iseqv := by
    refine ⟨fun q => (combined_iff q q).mpr (peer_equivalence.refl _),?_,?_⟩
    · intro q r h
      exact (combined_iff _ _).mpr (peer_equivalence.symm ((combined_iff q r).mp h))
    · intro q r s h k
      exact (combined_iff _ _).mpr (peer_equivalence.trans
        ((combined_iff q r).mp h) ((combined_iff r s).mp k))

abbrev CombinedClasses (K : Type*) [Field K] := Quotient (combinedSetoid K)

theorem size_congr {x y : Labels K} (h : peers x y) : labelSize x = labelSize y := by
  have he : peers x = peers y := by
    funext z
    exact propext ⟨peer_equivalence.trans (peer_equivalence.symm h),peer_equivalence.trans h⟩
  unfold labelSize
  rw [he]

def width : CombinedClasses K → ℕ :=
  Quotient.lift (fun q => labelSize (ratios q))
    (fun q r h => size_congr ((combined_iff q r).mp h))

def projectLabel (l : Labels K) : CombinedClasses K :=
  Quotient.mk _ (recoverEdges l 1)

theorem width_label (l : Labels K) : width (projectLabel l) = labelSize l := by
  change labelSize (ratios (recoverEdges l 1)) = _
  rw [recover_ratios]

theorem label_in_class (q : AllEdges K) (l : Labels K) :
    projectLabel l = Quotient.mk (combinedSetoid K) q ↔ peers (ratios q) l := by
  rw [eq_comm, projectLabel, Quotient.eq]
  change combined q (recoverEdges l 1) ↔ _
  rw [combined_iff, recover_ratios]

theorem width_fiber (z : CombinedClasses K) :
    Nat.card {l : Labels K // projectLabel l = z} = width z := by
  induction z using Quotient.inductionOn with
  | _ q =>
    change _ = labelSize (ratios q)
    unfold labelSize
    simp_rw [label_in_class]

theorem widths_allowed [Fintype K] (z : CombinedClasses K) :
    width z = 1 ∨ width z = 2 ∨ width z = 3 ∨ width z = 6 := by
  induction z using Quotient.inductionOn with
  | _ q =>
    change labelSize (ratios q) = 1 ∨ labelSize (ratios q) = 2 ∨
      labelSize (ratios q) = 3 ∨ labelSize (ratios q) = 6
    have h := (label_partition (ratios q).1 (ratios q).2).2.2.2
    by_contra! hn
    simp [tick,hn.1,hn.2.1,hn.2.2.1,hn.2.2.2] at h

def combinedParameters (q : AllEdges K) :
    {r : AllEdges K // combined q r} ≃
      {l : Labels K // peers (ratios q) l} × FreeEdges K where
  toFun r := (⟨ratios r.val,(combined_iff q _).mp r.property⟩,freeEdges r.val)
  invFun p := ⟨recoverEdges p.1.val p.2, (combined_iff q _).mpr
    (by rw [recover_ratios]; exact p.1.property)⟩
  left_inv r := Subtype.ext (recover_self r.val)
  right_inv p := Prod.ext (Subtype.ext (recover_ratios p.1.val p.2)) (recover_free _ _)

variable [Fintype K]

theorem combined_size (q : AllEdges K) :
    Nat.card {r : AllEdges K // combined q r} =
      width (Quotient.mk (combinedSetoid K) q) * (Fintype.card K-1)^4 := by
  rw [Nat.card_congr (combinedParameters q), Nat.card_prod]
  change labelSize (ratios q) * Nat.card (FreeEdges K) = labelSize (ratios q) * _
  rw [Nat.card_eq_fintype_card]
  congr 1
  simp [FreeEdges,Fintype.card_units]
  ring

def widthCount (K : Type*) [Field K] (n : ℕ) :=
  Nat.card {z : CombinedClasses K // width z = n}

theorem tick_nat (x y : ℕ) : tick (x=y) = if x=y then 1 else 0 := by
  by_cases h : x=y <;> simp [tick,h]

theorem width_sum (n : ℕ) :
    ∑ l : Labels K, tick (labelSize l = n) = n * widthCount K n := by
  rw [← Fintype.sum_fiberwise (projectLabel (K := K))]
  have h (z : CombinedClasses K) :
      ∑ l : {l // projectLabel l = z}, tick (labelSize l.val = n) = n * tick (width z = n) := by
    have he (l : {l // projectLabel l = z}) : labelSize l.val = width z := by
      rw [← width_label, l.property]
    have hf := width_fiber z
    rw [Nat.card_eq_fintype_card] at hf
    simp only [he,sum_const,card_univ,hf,smul_eq_mul]
    by_cases hz : width z = n <;> simp [tick,hz]
  simp_rw [h, ← mul_sum]
  unfold widthCount
  rw [Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter]
  simp only [tick_nat]

theorem width_total :
    Nat.card (CombinedClasses K) = widthCount K 1 + widthCount K 2 +
      widthCount K 3 + widthCount K 6 := by
  have h (z : CombinedClasses K) :
      (1 : ℕ) = tick (width z = 1) + tick (width z = 2) +
        tick (width z = 3) + tick (width z = 6) := by
    rcases widths_allowed z with h|h|h|h <;> norm_num [h,tick]
  have he := sum_congr (s₁ := univ) rfl fun z _ => h z
  simp only [sum_const,card_univ,smul_eq_mul,mul_one,sum_add_distrib] at he
  simp only [widthCount, Nat.card_eq_fintype_card, Fintype.card_subtype, card_filter]
  simpa only [tick_nat] using he

#print axioms combinedSetoid
#print axioms combinedParameters

#print axioms size_congr
#print axioms width_label
#print axioms label_in_class
#print axioms width_fiber
#print axioms widths_allowed
#print axioms combined_size
#print axioms tick_nat
#print axioms width_sum
#print axioms width_total

end ChebyshevLocal
