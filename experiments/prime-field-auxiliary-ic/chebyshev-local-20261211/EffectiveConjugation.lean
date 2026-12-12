import EffectiveDiagonal

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

-- Relabel and restore the normalization at vertex zero.
def reanchor (g : Scales K) : Scales K :=
  (g.1 * (g.2 0)^2,fun i => g.2 i * (g.2 0)⁻¹)

def transportDiag (h : H) (d : DiagCoords K) : DiagCoords K :=
  readDiag (reanchor (moveScales h.val⁻¹ (expandDiag d)))

theorem reanchor_action (g : Scales K) (q : Six K) :
    rescale (reanchor g) q = rescale g q := by
  let p : GroupTuples (⊤ : Subgroup FourPerm) K := (1,g)
  have he := congrFun (shift_action p (g.2 0)⁻¹) q
  change rescale (g.1 * ((g.2 0)⁻¹ ^ 2)⁻¹,fun i => g.2 i * (g.2 0)⁻¹)
    (permSix 1 q) = rescale g (permSix 1 q) at he
  rw [permSix_one,inv_pow,inv_inv] at he
  exact he

theorem section_diagonal (h : H) (d : DiagCoords K) :
    sectionMap H K h * diagonalMap H K d =
      diagonalMap H K (transportDiag h d) * sectionMap H K h := by
  apply run_injective
  funext q
  rw [run_mul,run_mul]
  change run (purePerm K h) (run (diagonalElem H d) q) =
    run (diagonalElem H (transportDiag h d)) (run (purePerm K h) q)
  rw [run_pure,run_pure,run_diagonal,run_diagonal,move_rescale,transportDiag,
    expand_read _ (by exact mul_inv_cancel _),reanchor_action]

theorem conjugate_diagonal (h : H) (d : DiagCoords K) :
    diagonalMap H K (transportDiag h d) =
      sectionMap H K h * diagonalMap H K d * (sectionMap H K h)⁻¹ := by
  rw [section_diagonal,mul_inv_cancel_right]

theorem transport_one (d : DiagCoords K) : transportDiag (1 : H) d = d := by
  apply diagonal_injective (H := H)
  rw [conjugate_diagonal,map_one,one_mul,inv_one,mul_one]

theorem transport_comp (g h : H) (d : DiagCoords K) :
    transportDiag (g*h) d = transportDiag g (transportDiag h d) := by
  apply diagonal_injective (H := H)
  simp only [conjugate_diagonal,map_mul,mul_inv_rev,mul_assoc]

theorem transport_mul (h : H) (d e : DiagCoords K) :
    transportDiag h (d*e) = transportDiag h d * transportDiag h e := by
  apply diagonal_injective (H := H)
  rw [map_mul,conjugate_diagonal,conjugate_diagonal,conjugate_diagonal,map_mul]
  simp only [mul_assoc,inv_mul_cancel_left]

def diagonalAction (H : Subgroup FourPerm) (K : Type*) [Field K] :
    ↥H →* MulAut (DiagCoords K) where
  toFun h := {
    toFun := transportDiag h
    invFun := transportDiag h⁻¹
    left_inv := fun d => by rw [← transport_comp,inv_mul_cancel,transport_one]
    right_inv := fun d => by rw [← transport_comp,mul_inv_cancel,transport_one]
    map_mul' := transport_mul h }
  map_one' := by
    apply MulEquiv.ext
    exact fun d => transport_one d
  map_mul' g h := by
    apply MulEquiv.ext
    exact fun d => transport_comp g h d

theorem split_product (d e : DiagCoords K) (g h : H) :
    (diagonalMap H K d * sectionMap H K g) * (diagonalMap H K e * sectionMap H K h) =
      diagonalMap H K (d * transportDiag g e) * sectionMap H K (g*h) := by
  rw [mul_assoc,← mul_assoc (sectionMap H K g),section_diagonal,map_mul,map_mul]
  simp only [mul_assoc]

#print axioms reanchor_action
#print axioms section_diagonal
#print axioms conjugate_diagonal
#print axioms transport_one
#print axioms transport_comp
#print axioms transport_mul
#print axioms split_product

end Effective
end ChebyshevLocal
