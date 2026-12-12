import VertexReversers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem cycle_change_eq (h : ThreeVertex H) :
    cycleChange h * h.val.val * (cycleChange h)⁻¹ = cycleRep 3 :=
  (three_change _ (three_vertex_row h)).choose_spec

theorem fixed_move_iff (s p : FourPerm) (d : DiagCoords K) :
    relabelDiag K (p*s*p⁻¹) (relabelDiag K p d) = relabelDiag K p d ↔
      relabelDiag K s d = d := by
  rw [← relabel_mul,inv_mul_cancel_right,relabel_mul,(relabelDiag K p).injective.eq_iff]

theorem standard_reverse_fixes (s : FourPerm)
    (hs : s * cycleRep 3 * s⁻¹ = (cycleRep 3)⁻¹) (d : DiagCoords K)
    (hd : relabelDiag K (cycleRep 3) d = d) : relabelDiag K s d = d := by
  have hz : s⁻¹ 0 = 0 := by
    obtain ⟨j,rfl⟩ := vertex_bijective.2 s
    revert hs j
    simp only [Equiv.ext_iff]
    decide +kernel
  obtain ⟨⟨u,a⟩,he⟩ := (cycleFixedEquiv K).surjective ⟨d,hd⟩
  have hu : (u,a,a,a) = d := congrArg Subtype.val he
  subst d
  let v := (expandDiag (u,a,a,a)).2
  have hv (i : Idx) (hi : i ≠ 0) : v (s⁻¹ i) = a := by
    have hn : s⁻¹ i ≠ 0 := fun h => hi (s⁻¹.injective (h.trans hz.symm))
    generalize s⁻¹ i = j at hn ⊢
    fin_cases j
    · exact (hn rfl).elim
    all_goals rfl
  change (u*v (s⁻¹ 0)^2,v (s⁻¹ 1)*(v (s⁻¹ 0))⁻¹,v (s⁻¹ 2)*(v (s⁻¹ 0))⁻¹,
    v (s⁻¹ 3)*(v (s⁻¹ 0))⁻¹) = _
  rw [hz,hv 1 (by decide),hv 2 (by decide),hv 3 (by decide),show v 0 = 1 by rfl]
  simp

theorem reverse_fixes (w : VertexReversers h) (d : DiagCoords K)
    (hd : transportDiag h.val d = d) : transportDiag w.val d = d := by
  let p := cycleChange h
  have hp : p*h.val.val*p⁻¹ = cycleRep 3 := cycle_change_eq _
  apply (fixed_move_iff w.val.val p d).mp
  apply standard_reverse_fixes
  · have he : w.val.val*h.val.val*w.val.val⁻¹ = h.val.val⁻¹ := congrArg Subtype.val w.property
    rw [← hp]
    simpa only [MulAut.conj_apply,map_mul,map_inv] using congrArg (MulAut.conj p) he
  · rw [← hp]
    exact (fixed_move_iff _ _ _).mpr hd

abbrev CycleSigns (K : Type*) [Field K] := Signs K × Signs K

abbrev ReverserDiagonal (K : Type*) [Field K] (h : ThreeVertex H) :=
  {d : DiagCoords K // transportDiag h.val d = d ∧ d^2 = 1}

def atStandard (K : Type*) [Field K] (h : ThreeVertex H) :
    ReverserDiagonal K h ≃
      {d : DiagCoords K // relabelDiag K (cycleRep 3) d = d ∧ d^2 = 1} := by
  apply Equiv.subtypeEquiv (relabelDiag K (cycleChange h)).toEquiv
  intro d
  change _ ↔ relabelDiag K (cycleRep 3) (relabelDiag K (cycleChange h) d) = relabelDiag K (cycleChange h) d ∧
    (relabelDiag K (cycleChange h) d)^2 = 1
  rw [← cycle_change_eq h,fixed_move_iff,← map_pow,map_eq_one_iff _ (MulEquiv.injective _)]
  rfl

def standardSigns (K : Type*) [Field K] :
    CycleSigns K ≃ {d : DiagCoords K // relabelDiag K (cycleRep 3) d = d ∧ d^2 = 1} where
  toFun r := ⟨(r.1.val,r.2.val,r.2.val,r.2.val),(cycle_three_action _ _ _ _).1,by
    simp [Prod.ext_iff,r.1.property,r.2.property]⟩
  invFun d := (⟨d.val.1,congrArg Prod.fst d.property.2⟩,
    ⟨d.val.2.1,congrArg (fun z => z.2.1) d.property.2⟩)
  left_inv _ := rfl
  right_inv d := Subtype.ext (congrArg (fun x : ↥(fixedDiagonal K (cycleRep 3)) => x.val)
    ((cycleFixedEquiv K).apply_symm_apply ⟨d.val,d.property.1⟩))

def reverserSigns (K : Type*) [Field K] (h : ThreeVertex H) :
    ReverserDiagonal K h ≃ CycleSigns K := (atStandard K h).trans (standardSigns K).symm

#print axioms cycle_change_eq
#print axioms fixed_move_iff
#print axioms standard_reverse_fixes
#print axioms reverse_fixes

end Effective
end ChebyshevLocal
