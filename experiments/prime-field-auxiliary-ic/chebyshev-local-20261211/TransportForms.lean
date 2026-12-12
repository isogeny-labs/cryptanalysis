import DoubleForms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

universe v

def RowLabels (K : Type v) [Field K] (j : Fin 5) : Type v :=
  match j.val with
  | 0 => IdentitySigns K
  | 1 => Signs K × Signs K
  | 2 => Signs K × UnitClass K
  | _ => PEmpty

def emptyForms (K : Type v) [Field K] (s : FourPerm) (h : s*s ≠ 1) :
    LiftForms K s PEmpty.{v+1} where
  label x := (h x.property.1).elim
  rep := PEmpty.elim
  realizes l := PEmpty.elim l
  invariant x := (h x.property.1).elim
  witness x := (h x.property.1).elim

def representativeForms (K : Type*) [Field K] (j : Fin 5) :
    LiftForms K (cycleRep j) (RowLabels K j) :=
  match j with
  | ⟨0,_⟩ => identityForms K
  | ⟨1,_⟩ => singleForms K
  | ⟨2,_⟩ => doubleForms K
  | ⟨3,_⟩ => emptyForms K (cycleRep 3) (by
      intro h
      exact (by decide +kernel : (cycleRep 3 * cycleRep 3) 1 ≠ (1 : FourPerm) 1)
        (DFunLike.congr_fun h 1))
  | ⟨4,_⟩ => emptyForms K (cycleRep 4) (by
      intro h
      exact (by decide +kernel : (cycleRep 4 * cycleRep 4) 0 ≠ (1 : FourPerm) 0)
        (DFunLike.congr_fun h 0))

theorem shifted_transport (s u : FourPerm) (e d : DiagCoords K) :
    relabelDiag K u⁻¹ (shifted s e d) =
      shifted (u⁻¹*s*u) (relabelDiag K u⁻¹ e) (relabelDiag K u⁻¹ d) := by
  unfold shifted
  rw [map_mul,map_div,← relabel_mul (u⁻¹*s*u),mul_inv_cancel_right,relabel_mul]

theorem shift_iff_transport (s u : FourPerm) (e : DiagCoords K)
    (x y : SquareParams K (u⁻¹*s*u)) :
    shifted s e ((squareTransport K s u).symm x).val =
      ((squareTransport K s u).symm y).val ↔
    shifted (u⁻¹*s*u) (relabelDiag K u⁻¹ e) x.val = y.val := by
  have he (z : SquareParams K (u⁻¹*s*u)) :
      relabelDiag K u⁻¹ ((squareTransport K s u).symm z).val = z.val :=
    congrArg Subtype.val ((squareTransport K s u).apply_symm_apply z)
  rw [← (relabelDiag K u⁻¹).injective.eq_iff,shifted_transport,he,he]

def transportForms {s : FourPerm} {L : Type*} (F : LiftForms K s L) (u : FourPerm) :
    LiftForms K (u⁻¹*s*u) L where
  label x := F.label ((squareTransport K s u).symm x)
  rep l := squareTransport K s u (F.rep l)
  realizes l := by rw [Equiv.symm_apply_apply,F.realizes]
  invariant x y e he := by
    obtain ⟨f,rfl⟩ := (relabelDiag K u⁻¹).surjective e
    exact F.invariant _ _ f ((shift_iff_transport s u f x y).mpr he)
  witness x y he :=
    let w := F.witness _ _ he
    ⟨relabelDiag K u⁻¹ w.val,(shift_iff_transport s u w.val x y).mp w.property⟩

def rowChange (s : FourPerm) :=
  if s = cycleRep (vertexRow s) then (1 : FourPerm) else (row_conjugate s).choose

theorem rowChange_spec (s : FourPerm) :
    s = (rowChange s)⁻¹ * cycleRep (vertexRow s) * rowChange s := by
  unfold rowChange
  split
  · simpa only [inv_one,one_mul,mul_one]
  · exact (row_conjugate s).choose_spec

def formsAt (K : Type*) [Field K] (s : FourPerm) : LiftForms K s (RowLabels K (vertexRow s)) :=
  let F := transportForms (representativeForms K (vertexRow s)) (rowChange s)
  Eq.mp (congrArg (fun t => LiftForms K t (RowLabels K (vertexRow s))) (rowChange_spec s).symm) F

#print axioms representativeForms
#print axioms transportForms
#print axioms formsAt

#print axioms shifted_transport
#print axioms shift_iff_transport
#print axioms rowChange_spec

end Effective
end ChebyshevLocal
