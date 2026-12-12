import CenterOrders

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

-- Work in the full vertex group for changes of labels, even for a proper H.
def relabelDiag (K : Type*) [Field K] (s : FourPerm) : MulAut (DiagCoords K) :=
  diagonalAction ⊤ K ⟨s,Subgroup.mem_top s⟩

theorem relabel_mul (s u : FourPerm) (d : DiagCoords K) :
    relabelDiag K (s*u) d = relabelDiag K s (relabelDiag K u d) :=
  transport_comp (H := ⊤) ⟨s,Subgroup.mem_top s⟩ ⟨u,Subgroup.mem_top u⟩ d

theorem relabel_one (d : DiagCoords K) : relabelDiag K 1 d = d :=
  transport_one (H := ⊤) d

def squareCondition (s : FourPerm) (d : DiagCoords K) :=
  s*s = 1 ∧ d * relabelDiag K s d = 1

abbrev SquareParams (K : Type*) [Field K] (s : FourPerm) :=
  {d : DiagCoords K // squareCondition s d}

abbrev SquareFiber (K : Type*) [Field K] (h : H) :=
  {x : Effective H K // projection H K x = h ∧ x^2 = 1}

theorem square_iff (x : Effective H K) :
    x^2 = 1 ↔ squareCondition (projection H K x).val (diagonalPart x) := by
  rw [pow_two,← (splitCoords H K).injective.eq_iff]
  change (diagonalPart (x*x),projection H K (x*x)) = (1,1) ↔ _
  rw [Prod.mk.injEq,(product_coords x x).1,(product_coords x x).2,Subtype.ext_iff,and_comm]
  rfl

def squareEquiv (K : Type*) [Field K] (h : H) : SquareFiber K h ≃ SquareParams K h.val where
  toFun x := ⟨diagonalPart x.val,by
    have he := (square_iff x.val).mp x.property.2
    rw [x.property.1] at he
    exact he⟩
  invFun d := ⟨(splitCoords H K).symm (d.val,h),by
    have he := (splitCoords H K).apply_symm_apply (d.val,h)
    rw [square_iff]
    change (splitCoords H K ((splitCoords H K).symm (d.val,h))).2 = h ∧
      squareCondition (splitCoords H K ((splitCoords H K).symm (d.val,h))).2.val
        (splitCoords H K ((splitCoords H K).symm (d.val,h))).1
    rw [he]
    exact ⟨rfl,d.property⟩⟩
  left_inv x := by
    apply Subtype.ext
    change (splitCoords H K).symm (diagonalPart x.val,h) = x.val
    rw [Equiv.symm_apply_eq]
    exact Prod.ext rfl x.property.1.symm
  right_inv d := by
    apply Subtype.ext
    exact congrArg Prod.fst ((splitCoords H K).apply_symm_apply (d.val,h))

theorem square_conjugate (s u : FourPerm) (d : DiagCoords K) :
    squareCondition s d ↔ squareCondition (u⁻¹*s*u) (relabelDiag K u⁻¹ d) := by
  have he : (u⁻¹*s*u)*(u⁻¹*s*u) = 1 ↔ s*s = 1 := by
    rw [show (u⁻¹*s*u)*(u⁻¹*s*u) = u⁻¹*(s*s)*u by simp [mul_assoc]]
    rw [mul_eq_one_iff_eq_inv,inv_mul_eq_iff_eq_mul,mul_inv_cancel]
  have ht : relabelDiag K (u⁻¹*s*u) (relabelDiag K u⁻¹ d) =
      relabelDiag K u⁻¹ (relabelDiag K s d) := by
    rw [← relabel_mul,mul_inv_cancel_right,relabel_mul]
  rw [squareCondition,squareCondition,he,ht,← map_mul,map_eq_one_iff _ (relabelDiag K u⁻¹).injective]

def squareTransport (K : Type*) [Field K] (s u : FourPerm) :
    SquareParams K s ≃ SquareParams K (u⁻¹*s*u) :=
  Equiv.subtypeEquiv (relabelDiag K u⁻¹).toEquiv (square_conjugate s u)

theorem square_row (K : Type*) [Field K] (h : H) :
    Nat.card (SquareFiber K h) = Nat.card (SquareParams K (cycleRep (vertexRow h.val))) := by
  rw [Nat.card_congr (squareEquiv K h)]
  obtain ⟨u,hu⟩ := row_conjugate h.val
  exact (congrArg (fun s => Nat.card (SquareParams K s)) hu).trans
    (Nat.card_congr (squareTransport K _ u)).symm

#print axioms relabel_mul
#print axioms relabel_one
#print axioms square_iff
#print axioms square_conjugate
#print axioms squareEquiv
#print axioms squareTransport
#print axioms square_row

end Effective
end ChebyshevLocal
