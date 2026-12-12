import FiberForms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem single_endpoints (w : FourPerm) (hw : w * cycleRep 1 = cycleRep 1 * w) :
    (w 0 = 0 ∧ w 3 = 3) ∨ (w 0 = 3 ∧ w 3 = 0) := by
  have ht : ∀ i, (∀ k, (vertexIndex i * cycleRep 1) k = (cycleRep 1 * vertexIndex i) k) →
      (vertexIndex i 0 = 0 ∧ vertexIndex i 3 = 3) ∨
      (vertexIndex i 0 = 3 ∧ vertexIndex i 3 = 0) := by decide +kernel
  obtain ⟨i,rfl⟩ := vertex_bijective.2 w
  exact ht i (DFunLike.congr_fun hw)

theorem central_single (x y : SquareParams K (cycleRep 1)) (w : FourPerm)
    (hw : w * cycleRep 1 = cycleRep 1 * w) (hy : y.val = relabelDiag K w⁻¹ x.val) :
    singleLabel x = singleLabel y := by
  obtain ⟨⟨u,a,b,c⟩,hx⟩ := x
  obtain ⟨d,hd⟩ := y
  change d = _ at hy
  subst d
  have hc := ((square_single _ _ _ _).mp hx).2.2
  let v : Fin 4 → Kˣ := ![1,a,b,c]
  apply Prod.ext <;> apply Subtype.ext
  · change u = u * v (w⁻¹⁻¹ 0)^2
    rw [inv_inv]
    rcases single_endpoints w hw with h|h <;> simp [h.1,v,hc]
  · change c = v (w⁻¹⁻¹ 3) * (v (w⁻¹⁻¹ 0))⁻¹
    have hi : c⁻¹ = c := inv_eq_iff_mul_eq_one.mpr (by simpa only [pow_two] using hc)
    rw [inv_inv]
    rcases single_endpoints w hw with h|h <;> simp [h.1,h.2,v,hi]

theorem double_pair (a b c : Kˣ) (hc : c = a*b) (w : FourPerm)
    (hw : w * cycleRep 2 = cycleRep 2 * w) :
    let v : Fin 4 → Kˣ := ![1,a,b,c]
    v (w 0) * v (w 3) = c := by
  have he : w 3 = cycleRep 2 (w 0) := DFunLike.congr_fun hw 0
  rw [he]
  generalize w 0 = i
  fin_cases i
  · exact one_mul _
  · exact hc.symm
  · exact (mul_comm b a).trans hc.symm
  · exact mul_one _

theorem central_double (x y : SquareParams K (cycleRep 2)) (w : FourPerm)
    (hw : w * cycleRep 2 = cycleRep 2 * w) (hy : y.val = relabelDiag K w⁻¹ x.val) :
    doubleLabel x = doubleLabel y := by
  obtain ⟨⟨u,a,b,c⟩,hx⟩ := x
  obtain ⟨d,hd⟩ := y
  change d = _ at hy
  subst d
  let v : Fin 4 → Kˣ := ![1,a,b,c]
  have hc : v (w 0)*v (w 3) = c :=
    double_pair a b c ((square_double _ _ _ _).mp hx).1 w hw
  refine Prod.ext (Subtype.ext ?_) ((unitClass_eq _ _).mpr ⟨(v (w 0))⁻¹,?_⟩)
  · change u*c = u * v (w⁻¹⁻¹ 0)^2 * (v (w⁻¹⁻¹ 3) * (v (w⁻¹⁻¹ 0))⁻¹)
    rw [inv_inv,pow_two,mul_assoc u,mul_assoc (v (w 0)),mul_comm (v (w 0)) (v (w 3) * _),
      mul_assoc (v (w 3)),inv_mul_cancel,mul_one,hc]
  · change v (w⁻¹⁻¹ 3) * (v (w⁻¹⁻¹ 0))⁻¹ = c * (v (w 0))⁻¹^2
    rw [inv_inv,← hc,pow_two,mul_comm (v (w 0)) (v (w 3)),mul_assoc (v (w 3)),
      ← mul_assoc (v (w 0)),mul_inv_cancel,one_mul]

#print axioms single_endpoints
#print axioms central_single
#print axioms double_pair
#print axioms central_double

end Effective
end ChebyshevLocal
