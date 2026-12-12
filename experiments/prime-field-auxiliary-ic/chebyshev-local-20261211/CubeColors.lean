import CubeElements

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev CubeColors (K : Type*) [Field K] := Idx → CubeSign K

abbrev CubeTuples (K : Type*) [Field K] := {d : DiagCoords K // d^3 = 1}

theorem tuple_cube (d : DiagCoords K) :
    d^3 = 1 ↔ d.1^3 = 1 ∧ d.2.1^3 = 1 ∧ d.2.2.1^3 = 1 ∧ d.2.2.2^3 = 1 := by
  simp [Prod.ext_iff]

def readColors (d : CubeTuples K) : CubeColors K := fun i =>
  ⟨(expandDiag d.val).2 i / d.val.1,by
    obtain ⟨hu,ha,hb,hc⟩ := (tuple_cube _).mp d.property
    rw [div_pow,hu,div_one]
    fin_cases i
    · exact one_pow _
    · exact ha
    · exact hb
    · exact hc⟩

def colorTuple (c : CubeColors K) : CubeTuples K :=
  ⟨((c 0).val⁻¹,(c 1).val / (c 0).val,(c 2).val / (c 0).val,(c 3).val / (c 0).val),by
    rw [tuple_cube]
    simp only [inv_pow,div_pow,(c 0).property,(c 1).property,(c 2).property,(c 3).property,
      inv_one,div_one,and_self]⟩

theorem color_vertices (c : CubeColors K) (i : Idx) :
    (expandDiag (colorTuple c).val).2 i = (c i).val / (c 0).val := by
  fin_cases i
  · exact (div_self' _).symm
  all_goals rfl

def colorEquiv (K : Type*) [Field K] : CubeTuples K ≃ CubeColors K where
  toFun := readColors
  invFun := colorTuple
  left_inv d := by
    apply Subtype.ext
    change ((1 / d.val.1)⁻¹, (d.val.2.1 / d.val.1) / (1 / d.val.1),
      (d.val.2.2.1 / d.val.1) / (1 / d.val.1), (d.val.2.2.2 / d.val.1) / (1 / d.val.1)) = _
    simp
  right_inv c := by
    funext i
    apply Subtype.ext
    change (expandDiag (colorTuple c).val).2 i / (c 0).val⁻¹ = _
    rw [color_vertices,div_inv_eq_mul,div_mul_cancel]

theorem color_transport (c : CubeColors K) (w : FourPerm) :
    relabelDiag K w⁻¹ (colorTuple c).val = (colorTuple (c ∘ w)).val := by
  change readDiag (reanchor (moveScales w⁻¹⁻¹ (expandDiag (colorTuple c).val))) = _
  rw [inv_inv]
  have hu : (c 0).val⁻¹ * ((c (w 0)).val / (c 0).val)^2 = (c (w 0)).val⁻¹ := by
    rw [div_pow,div_eq_mul_inv,mul_left_comm,← mul_inv,← pow_succ', (c 0).property,
      inv_one,mul_one]
    exact mul_eq_one_iff_eq_inv.mp ((pow_succ _ 2).symm.trans (c (w 0)).property)
  let v := (expandDiag (colorTuple c).val).2
  have hv (i : Idx) : v (w i) * (v (w 0))⁻¹ = (c (w i)).val / (c (w 0)).val := by
    unfold v
    rw [color_vertices,color_vertices,← div_eq_mul_inv,div_div_div_cancel_right]
  change ((c 0).val⁻¹ * v (w 0)^2,v (w 1) * (v (w 0))⁻¹,v (w 2) * (v (w 0))⁻¹,
    v (w 3) * (v (w 0))⁻¹) = _
  rw [hv,hv,hv,show v (w 0) = _ from color_vertices c (w 0),hu]
  rfl

theorem color_conjugate (c b : CubeColors K) :
    IsConj (diagonalMap H K (colorTuple c).val) (diagonalMap H K (colorTuple b).val) ↔
      ∃ w : H, c ∘ w.val = b := by
  rw [diagonal_conj_iff]
  apply exists_congr
  intro w
  rw [color_transport,← Subtype.ext_iff]
  exact (colorEquiv K).symm.injective.eq_iff

#print axioms tuple_cube
#print axioms color_vertices
#print axioms color_transport
#print axioms color_conjugate

end Effective
end ChebyshevLocal
