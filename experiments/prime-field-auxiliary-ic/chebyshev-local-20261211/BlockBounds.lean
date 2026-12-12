import TripleBlocks

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {D : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable {a b : ↥(productTriples K)}

theorem triple_coord_ext (h0 : a.val 0 = b.val 0) (h1 : a.val 1 = b.val 1) : a = b := by
  have hp := (product_triple_iff _).mp a.property
  rw [h0,h1] at hp
  have h2 := mul_left_cancel (hp.trans ((product_triple_iff _).mp b.property).symm)
  apply Subtype.ext
  funext i
  fin_cases i
  · exact h0
  · exact h1
  · exact h2

def switchTriple (i j : Fin 3) (a : ↥(productTriples K)) :=
  tripleAction K (Equiv.swap i j,1) a

theorem switch_val (i j k : Fin 3) (a : ↥(productTriples K)) :
    (switchTriple i j a).val k = a.val (Equiv.swap i j k) := by
  rw [switchTriple,triple_action_apply]
  simp

theorem stable_switch (hu : StableBlock U) (ha : a ∈ U) (i j : Fin 3) :
    switchTriple i j a ∈ U := hu _ _ ha

theorem small_le_stable (hu : StableBlock U) : smallBlock (blockUnits U) ≤ U := by
  intro a ha
  have h0 : elementaryTriple K (a.val 0) ∈ U := ha 0
  have h1 : elementaryTriple K (a.val 1) ∈ U := ha 1
  have hp := U.mul_mem (stable_switch hu h0 1 2)
    (stable_switch hu (stable_switch hu h1 1 2) 0 1)
  have he (j : Fin 3) :
      (switchTriple 1 2 (elementaryTriple K (a.val 0)) *
        switchTriple 0 1 (switchTriple 1 2 (elementaryTriple K (a.val 1)))).val j =
      ![a.val 0,(a.val 0)⁻¹,1] (Equiv.swap 1 2 j) *
      ![a.val 1,(a.val 1)⁻¹,1] (Equiv.swap 1 2 (Equiv.swap 0 1 j)) := by
    rw [Subgroup.coe_mul,Pi.mul_apply,switch_val,switch_val,switch_val]
    rfl
  have heq := triple_coord_ext ((he 0).trans (show a.val 0 * 1 = _ from mul_one _))
    ((he 1).trans (show 1 * a.val 1 = _ from one_mul _))
  rwa [heq] at hp

theorem ratio_units (hu : StableBlock U) (ha : a ∈ U) :
    a.val 0 / a.val 1 ∈ blockUnits U := by
  have hp := U.div_mem ha (stable_switch hu ha 0 1)
  have he : elementaryTriple K (a.val 0 / a.val 1) = a / switchTriple 0 1 a := by
    apply triple_coord_ext
    · rw [Subgroup.coe_div,Pi.div_apply,switch_val,Equiv.swap_apply_left]
      rfl
    · rw [Subgroup.coe_div,Pi.div_apply,switch_val,Equiv.swap_apply_right]
      exact inv_div _ _
  change elementaryTriple K _ ∈ U
  rwa [he]

theorem stable_le_large (hu : StableBlock U) : U ≤ largeBlock (blockUnits U) := by
  intro a ha
  have ht (i : Fin 3) : a.val 0 / a.val i ∈ blockUnits U := by
    fin_cases i
    · change a.val 0 / a.val 0 ∈ _
      rw [div_eq_mul_inv,mul_inv_cancel]
      exact Subgroup.one_mem _
    · exact ratio_units hu ha
    · have hr := ratio_units hu (stable_switch hu ha 1 2)
      rw [switch_val,switch_val,Equiv.swap_apply_left,
        Equiv.swap_apply_of_ne_of_ne (by decide) (by decide)] at hr
      exact hr
  intro i j
  exact (QuotientGroup.eq_iff_div_mem.mpr (ht i)).symm.trans
    (QuotientGroup.eq_iff_div_mem.mpr (ht j))

#print axioms triple_coord_ext
#print axioms switch_val
#print axioms stable_switch
#print axioms small_le_stable
#print axioms ratio_units
#print axioms stable_le_large

end Effective
end ChebyshevLocal
