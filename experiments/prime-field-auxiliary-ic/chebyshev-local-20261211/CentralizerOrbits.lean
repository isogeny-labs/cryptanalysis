import CentralizerLabels

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem projected_rows (s : FourPerm) (hs : s*s = 1) (hn : s ≠ 1) :
    vertexRow s = 1 ∨ vertexRow s = 2 := by
  have ht : ∀ i, (∀ k, vertexIndex i (vertexIndex i k) = k) →
      (∀ k, vertexIndex i k = k) ∨ vertexRow (vertexIndex i) = 1 ∨
        vertexRow (vertexIndex i) = 2 := by decide +kernel
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  exact (ht i (DFunLike.congr_fun hs)).resolve_left (fun h => hn (Equiv.ext h))

theorem central_representative (j : Fin 5) (hj : j = 1 ∨ j = 2)
    (x y : SquareParams K (cycleRep j)) (w : FourPerm)
    (hw : w * cycleRep j = cycleRep j * w)
    (hy : y.val = relabelDiag K w⁻¹ x.val) :
    ∃ e, shifted (cycleRep j) e x.val = y.val := by
  rcases hj with rfl|rfl
  · exact (forms_iff (singleForms K) x y).mp (central_single x y w hw hy)
  · exact (forms_iff (doubleForms K) x y).mp (central_double x y w hw hy)

theorem central_transport (j : Fin 5) (hj : j = 1 ∨ j = 2) (u : FourPerm)
    (x y : SquareParams K (u⁻¹ * cycleRep j * u)) (w : FourPerm)
    (hw : w * (u⁻¹ * cycleRep j * u) = (u⁻¹ * cycleRep j * u) * w)
    (hy : y.val = relabelDiag K w⁻¹ x.val) :
    ∃ e, shifted (u⁻¹ * cycleRep j * u) e x.val = y.val := by
  let T := squareTransport K (cycleRep j) u
  let t := u*w*u⁻¹
  have ht : t * cycleRep j = cycleRep j * t := by
    have he := congrArg (fun a => u*a*u⁻¹) hw
    simpa only [t,mul_assoc,mul_inv_cancel,inv_mul_cancel,mul_inv_cancel_left,
      mul_one] using he
  have hv (z : SquareParams K (u⁻¹ * cycleRep j * u)) :
      relabelDiag K u⁻¹ (T.symm z).val = z.val :=
    congrArg Subtype.val (T.apply_symm_apply z)
  have he : (T.symm y).val = relabelDiag K t⁻¹ (T.symm x).val := by
    apply (relabelDiag K u⁻¹).injective
    have hm : u⁻¹*t⁻¹ = w⁻¹*u⁻¹ := by simp [t,mul_assoc]
    rw [hv,← relabel_mul,hm,relabel_mul,hv,hy]
  obtain ⟨e,he⟩ := central_representative j hj _ _ t ht he
  exact ⟨relabelDiag K u⁻¹ e,(shift_iff_transport _ u e x y).mp he⟩

theorem central_shift (s : FourPerm) (hn : s ≠ 1) (x y : SquareParams K s)
    (w : FourPerm) (hw : w*s = s*w) (hy : y.val = relabelDiag K w⁻¹ x.val) :
    ∃ e, shifted s e x.val = y.val := by
  have hj := projected_rows s x.property.1 hn
  obtain ⟨u,hu⟩ := row_conjugate s
  generalize vertexRow s = j at hu hj
  subst s
  exact central_transport j hj u x y w hw hy

#print axioms projected_rows
#print axioms central_representative
#print axioms central_transport
#print axioms central_shift

end Effective
end ChebyshevLocal
