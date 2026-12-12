import StrongTotals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev VertexReversers (h : ThreeVertex H) := {w : H // w*h.val*w⁻¹ = h.val⁻¹}

set_option maxHeartbeats 4000000 in
theorem three_commuters (h : ThreeVertex H) (v : H) (hv : v*h.val = h.val*v) :
    v = 1 ∨ v = h.val ∨ v = h.val⁻¹ := by
  have ht : ∀ i, vertexRow (vertexIndex i) = 3 → ∀ j,
      vertexIndex j * vertexIndex i = vertexIndex i * vertexIndex j →
      vertexIndex j = 1 ∨ vertexIndex j = vertexIndex i ∨ vertexIndex j = (vertexIndex i)⁻¹ := by
    simp only [Equiv.ext_iff]
    decide +kernel
  obtain ⟨i,hi⟩ := vertex_bijective.2 h.val.val
  obtain ⟨j,hj⟩ := vertex_bijective.2 v.val
  have he := ht i
  rw [hi] at he
  have hs := he (three_vertex_row h) j
  rw [hj] at hs
  simp only [Subtype.ext_iff]
  exact hs (congrArg Subtype.val hv)

theorem three_central_order (h : ThreeVertex H) : centralOrder h.val = 3 := by
  let S := Subgroup.centralizer ({h.val} : Set H)
  have he : S = Subgroup.zpowers h.val := by
    apply le_antisymm
    · intro v hv
      have hm := Subgroup.mem_zpowers h.val
      rcases three_commuters h v (Subgroup.mem_centralizer_singleton_iff.mp hv) with rfl|rfl|rfl
      · exact (Subgroup.zpowers _).one_mem
      · exact hm
      · exact (Subgroup.zpowers _).inv_mem hm
    · exact Subgroup.zpowers_le.mpr (Subgroup.mem_centralizer_singleton_iff.mpr rfl)
  change Nat.card S = 3
  rw [he,Nat.card_zpowers]
  exact orderOf_eq_prime h.property.1 h.property.2

theorem vertex_reversers_card (h : ThreeVertex H) (hc : IsConj h.val h.val⁻¹) :
    Nat.card (VertexReversers h) = 3 := by
  rw [← three_central_order h,← conjugator_count h.val ⟨h.val⁻¹,hc⟩]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro w
  symm
  exact Subtype.ext_iff

theorem vertex_reversers_transitive {h : ThreeVertex H} (w v : VertexReversers h) :
    ∃ u : H, u*h.val = h.val*u ∧ u*w.val*u⁻¹ = v.val := by
  have hsq (b : VertexReversers h) : b.val⁻¹ = b.val := by
    apply inv_eq_iff_mul_eq_one.mpr
    rw [← pow_two,← reversing_order h b.val b.property,pow_orderOf_eq_one]
  have hi (b : VertexReversers h) : b.val*h.val⁻¹ = h.val*b.val := by
    apply mul_inv_eq_iff_eq_mul.mp
    simpa only [mul_inv_rev,inv_inv,mul_assoc] using congrArg Inv.inv b.property
  have ht : v.val*w.val*h.val = h.val*(v.val*w.val) := by
    rw [mul_assoc,mul_inv_eq_iff_eq_mul.mp w.property,← mul_assoc,hi v,mul_assoc]
  have hp : h.val*h.val = h.val⁻¹ :=
    mul_eq_one_iff_eq_inv.mp (by simpa only [pow_succ,pow_zero,one_mul] using h.property.1)
  have hw := mul_inv_eq_iff_eq_mul.mp w.property
  have finish (b : H) (hb : v.val*w.val = b) : b*w.val = v.val := by
    rw [← hb,mul_assoc,inv_eq_iff_mul_eq_one.mp (hsq w),mul_one]
  rcases three_commuters h _ ht with he|he|he
  · refine ⟨1,by simp,?_⟩
    rw [← hsq w,mul_inv_eq_one] at he
    simp [he]
  · refine ⟨h.val⁻¹,by simp,?_⟩
    rw [inv_inv,mul_assoc,hw,← mul_assoc,← mul_inv_rev,hp,inv_inv]
    exact finish _ he
  · refine ⟨h.val,rfl,?_⟩
    rw [mul_assoc,hi w,← mul_assoc,hp]
    exact finish _ he

#print axioms three_commuters
#print axioms three_central_order
#print axioms vertex_reversers_card
#print axioms vertex_reversers_transitive

end Effective
end ChebyshevLocal
