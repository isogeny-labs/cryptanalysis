import JoinMeetCoset

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h k : ThreeVertex H} {u : CubeFiber K h} {v : CubeFiber K k}
variable {S : ThroughSix u.val} {T : ThroughSix v.val}

theorem third_order_vertex (h : ThreeVertex H) :
    orderOf h.val = 3 := orderOf_eq_prime h.property.1 h.property.2

theorem fixed_same_projection (h k : ThreeVertex H)
    (he : Subgroup.zpowers h.val = Subgroup.zpowers k.val) (d : DiagCoords K) :
    d ∈ fixedDiagonal K h.val.val ↔ d ∈ fixedDiagonal K k.val.val := by
  have hm := Subgroup.mem_zpowers k.val
  rw [← he] at hm
  rcases three_generators (third_order_vertex h) k.property.2 hm with ht|ht
  · rw [ht]
  · rw [ht]
    change relabelDiag K h.val.val d = d ↔ relabelDiag K h.val.val⁻¹ d = d
    rw [← (relabelDiag K h.val.val).injective.eq_iff (a := relabelDiag K h.val.val⁻¹ d),
      ← relabel_mul,mul_inv_cancel,relabel_one,eq_comm]

theorem scalar_if_moved (s : FourPerm) (hs : s 0 ≠ 0) (r a : Kˣ)
    (hd : relabelDiag K s (r,a,a,a) = (r,a,a,a)) : a = 1 := by
  let v := (expandDiag (r,a,a,a)).2
  have hv (i : Idx) (hi : i ≠ 0) : v i = a := by
    fin_cases i <;> first | rfl | exact (hi rfl).elim
  have hz : s⁻¹ 0 ≠ 0 := fun he => hs (by simpa using (congrArg s he).symm)
  change (r*v (s⁻¹ 0)^2,v (s⁻¹ 1)*(v (s⁻¹ 0))⁻¹,v (s⁻¹ 2)*(v (s⁻¹ 0))⁻¹,
    v (s⁻¹ 3)*(v (s⁻¹ 0))⁻¹) = (r,a,a,a) at hd
  rw [hv _ hz,Prod.mk.injEq,Prod.mk.injEq,Prod.mk.injEq] at hd
  by_cases hi : s⁻¹ 1 = 0
  · have hj : s⁻¹ 2 ≠ 0 := fun he => (by decide : (2 : Idx) ≠ 1)
      (s⁻¹.injective (he.trans hi.symm))
    simpa only [hv _ hj,mul_inv_cancel] using hd.2.2.1.symm
  · simpa only [hv _ hi,mul_inv_cancel] using hd.2.1.symm

theorem different_moves_zero (h k : ThreeVertex H)
    (hn : Subgroup.zpowers h.val ≠ Subgroup.zpowers k.val) :
    (cycleChange h * k.val.val * (cycleChange h)⁻¹) 0 ≠ 0 := by
  let w := cycleChange h
  have hr : vertexRow (w*k.val.val*w⁻¹) = 3 := by
    apply (three_row _).mp
    have hc := (three_row _).mpr (three_vertex_row k)
    exact ⟨(map_pow (MulAut.conj w) k.val.val 3).symm.trans (by rw [hc.1,map_one]),
      fun he => hc.2 ((MulAut.conj w).injective (he.trans (map_one _).symm))⟩
  intro hz
  apply hn
  have hw : MulAut.conj w h.val.val = cycleRep 3 := cycle_change_eq h
  rcases three_fixes_zero _ hr hz with he|he
  · have ht : k.val = h.val := Subtype.ext ((MulAut.conj w).injective (he.trans hw.symm))
    rw [ht]
  · have ht : k.val = h.val⁻¹ := by
      apply Subtype.ext
      apply (MulAut.conj w).injective
      change MulAut.conj w k.val.val = MulAut.conj w h.val.val⁻¹
      rw [map_inv,hw]
      exact he
    rw [ht,Subgroup.zpowers_inv]

theorem shared_fixed_scalar (h k : ThreeVertex H)
    (hn : Subgroup.zpowers h.val ≠ Subgroup.zpowers k.val) (d : DiagCoords K)
    (hh : d ∈ fixedDiagonal K h.val.val) (hk : d ∈ fixedDiagonal K k.val.val) :
    ∃ r : Kˣ, d = scalarTuple r := by
  let w := cycleChange h
  have hf := (fixed_move_iff h.val.val w d).mpr hh
  have hg := (fixed_move_iff k.val.val w d).mpr hk
  rw [show w*h.val.val*w⁻¹ = cycleRep 3 from cycle_change_eq h] at hf
  obtain ⟨⟨r,a⟩,he⟩ := (cycleFixedEquiv K).surjective ⟨relabelDiag K w d,hf⟩
  have hp : (r,a,a,a) = relabelDiag K w d := congrArg Subtype.val he
  rw [← hp] at hg
  have ha := scalar_if_moved _ (different_moves_zero h k hn) r a hg
  refine ⟨r,(relabelDiag K w).injective ?_⟩
  rw [scalar_relabel,← hp,ha]
  rfl

#print axioms third_order_vertex
#print axioms fixed_same_projection
#print axioms scalar_if_moved
#print axioms different_moves_zero
#print axioms shared_fixed_scalar

end Effective
end ChebyshevLocal
