import IntervalOrbits

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

variable {T U : Subgroup (Effective H K)}

variable [Fintype K]

theorem interval_normalizer_order (ht : T ∈ joinInterval u S) :
    Nat.card ↥(subNormal T) = 6*(Fintype.card K-1)^2 := by
  rw [interval_normalizer ht]
  exact through_normalizer u S

theorem interval_orbit_size (ht : T ∈ joinInterval u S) :
    Nat.card (subgroupClass T) = conjSize h.val * (Fintype.card K-1)^2 / 2 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  have he : Nat.card (subgroupClass S.val) = conjSize h.val * (Fintype.card K-1)^2 / 2 :=
    six_class_size u (throughClass S)
  rw [← he]
  apply Nat.eq_of_mul_eq_mul_right (show 0 < Nat.card ↥(subNormal S.val) from Nat.card_pos)
  have hm := sub_class_product T
  change Nat.card _ * Nat.card ↥(subNormal T) = _ at hm
  rw [interval_normalizer ht] at hm
  exact hm.trans (sub_class_product S.val).symm

theorem union_orbit_size (hu : U ∈ intervalUnion u S) :
    Nat.card (subgroupClass U) = conjSize h.val * (Fintype.card K-1)^2 / 2 := by
  obtain ⟨T,ht,he⟩ := hu
  rw [← (sub_class_eq _ _).mpr he]
  exact interval_orbit_size ht

theorem interval_union_size (u : CubeFiber K h) (S : ThroughSix u.val) :
    (intervalUnion u S).ncard =
      (if ringChar K = 2 then 2 else 16) * (conjSize h.val * (Fintype.card K-1)^2 / 2) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ := Fintype.ofFinite ↥(joinInterval u S)
  have he : Fintype.card ↥(joinInterval u S) = if ringChar K = 2 then 2 else 16 := by
    rw [← Nat.card_eq_fintype_card,Nat.card_coe_set_eq]
    split
    · exact interval_two_count u S (by assumption)
    · exact interval_count u S (by assumption)
  rw [← Nat.card_coe_set_eq,← Nat.card_congr (Equiv.ofBijective _ (interval_orbit_bijective u S)),
    Nat.card_sigma]
  have hh (T : ↥(joinInterval u S)) := interval_orbit_size T.property
  simp only [hh,Finset.sum_const,Finset.card_univ,smul_eq_mul,he]

theorem interval_union_three (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K = 3) :
    (intervalClasses u S).ncard = 16 ∧
    (intervalUnion u S).ncard = 8 * conjSize h.val * (Fintype.card K-1)^2 := by
  have hn : ringChar K ≠ 2 := by omega
  have he := six_class_double u (intoFamily S)
  rw [interval_class_count,interval_union_size,ite_eq_right hn,mul_assoc 8,← he,
    Nat.mul_div_cancel_left _ (by decide : 0 < 2)]
  exact ⟨rfl,by ring⟩

#print axioms interval_normalizer_order
#print axioms interval_orbit_size
#print axioms union_orbit_size
#print axioms interval_union_size
#print axioms interval_union_three

end Effective
end ChebyshevLocal
