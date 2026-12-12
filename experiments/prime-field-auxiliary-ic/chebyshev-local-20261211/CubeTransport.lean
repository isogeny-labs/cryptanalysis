import CubeCriterion

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def scalarTuple (r : Kˣ) : DiagCoords K := (r,1,1,1)

theorem scalar_relabel (s : FourPerm) (r : Kˣ) :
    relabelDiag K s (scalarTuple r) = scalarTuple r := by
  have hv (i : Idx) : (expandDiag (scalarTuple r)).2 i = 1 := by fin_cases i <;> rfl
  let v := (expandDiag (scalarTuple r)).2
  change (r*v (s⁻¹ 0)^2,v (s⁻¹ 1)*(v (s⁻¹ 0))⁻¹,v (s⁻¹ 2)*(v (s⁻¹ 0))⁻¹,
    v (s⁻¹ 3)*(v (s⁻¹ 0))⁻¹) = _
  simp only [v,hv,one_pow,mul_one,inv_one]
  rfl

theorem cube_move (s w : FourPerm) (d : DiagCoords K) (hd : cubeTest s d) :
    cubeTest (w*s*w⁻¹) (relabelDiag K w d) := by
  have hr (a : FourPerm) :
      relabelDiag K (w*a*w⁻¹) (relabelDiag K w d) = relabelDiag K w (relabelDiag K a d) := by
    rw [← relabel_mul,inv_mul_cancel_right,relabel_mul]
  have he : w*s*w⁻¹*(w*s*w⁻¹) = w*(s*s)*w⁻¹ := by simp [mul_assoc]
  constructor
  · rw [pow_succ,pow_two,he]
    have hs := hd.1
    rw [pow_succ,pow_two] at hs
    rw [mul_assoc w s w⁻¹,mul_assoc _ w⁻¹,inv_mul_cancel_left,
      ← mul_assoc _ s w⁻¹,mul_assoc w (s*s),hs,mul_one,mul_inv_cancel]
  · rw [he,hr,hr,← map_mul,← map_mul,hd.2,map_one]

theorem three_change (s : FourPerm) (hr : vertexRow s = 3) :
    ∃ w : FourPerm, w*s*w⁻¹ = cycleRep 3 := by
  obtain ⟨w,hw⟩ := row_conjugate s
  rw [hr] at hw
  exact ⟨w,by rw [hw]; simp [mul_assoc]⟩

theorem cube_shift_at_zero (u a b c : Kˣ) (h : a*b*c = 1) :
    shifted (cycleRep 3) (1,a,a*b,1) (scalarTuple u) = (u,a,b,c) := by
  rw [shifted,(cycle_three_action _ _ _ _).1]
  have hc : c = (a*b)⁻¹ := mul_eq_one_iff_eq_inv.mp ((mul_comm c _).trans h)
  simp [scalarTuple,hc,mul_comm a b]

theorem cube_transport_normal (s w : FourPerm) (hw : w*s*w⁻¹ = cycleRep 3)
    (d : DiagCoords K) (hd : cubeTest s d) :
    let p := relabelDiag K w d
    p.1^3 = 1 ∧ shifted s (relabelDiag K w⁻¹ (1,p.2.1,p.2.1*p.2.2.1,1))
      (scalarTuple p.1) = d := by
  have ht := cube_move s w d hd
  rw [hw] at ht
  have hback : w⁻¹ * cycleRep 3 * w = s := by rw [← hw]; simp [mul_assoc]
  have he := (cube_test_at_zero (cycleRep 3) (by decide +kernel) (by decide +kernel)
    (relabelDiag K w d).1 (relabelDiag K w d).2.1 (relabelDiag K w d).2.2.1
    (relabelDiag K w d).2.2.2).mp ht
  refine ⟨he.1,?_⟩
  have hu := congrArg (relabelDiag K w⁻¹) (cube_shift_at_zero (relabelDiag K w d).1 _ _ _ he.2)
  rw [shifted_transport,hback,scalar_relabel] at hu
  have hh : relabelDiag K w⁻¹ (relabelDiag K w d) = d := by
    rw [← relabel_mul,inv_mul_cancel,relabel_one]
  exact hu.trans hh

theorem cube_scalar_unique (s : FourPerm) (hr : vertexRow s = 3)
    (e : DiagCoords K) (r t : Kˣ) (he : shifted s e (scalarTuple r) = scalarTuple t) : r = t := by
  obtain ⟨w,hw⟩ := three_change s hr
  have ht := congrArg (relabelDiag K w) he
  have hs := shifted_transport s w⁻¹ e (scalarTuple r)
  rw [inv_inv,hw] at hs
  rw [hs,scalar_relabel,scalar_relabel] at ht
  let u := (relabelDiag K w e).1
  rw [shifted,(cycle_three_action _ _ _ _).1] at ht
  have hh : r*(u/u) = t := congrArg Prod.fst ht
  simpa using hh

#print axioms scalar_relabel
#print axioms cube_move
#print axioms three_change
#print axioms cube_shift_at_zero
#print axioms cube_transport_normal
#print axioms cube_scalar_unique

end Effective
end ChebyshevLocal
