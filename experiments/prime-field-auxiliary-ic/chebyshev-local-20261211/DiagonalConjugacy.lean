import InvolutionCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def diagConj (e : DiagCoords K) (x : Effective H K) :=
  diagonalMap H K e * x * (diagonalMap H K e)⁻¹

def diagOrbit (x : Effective H K) : Set (Effective H K) :=
  Set.range fun e => diagConj e x

theorem conj_one_diag (x : Effective H K) : diagConj 1 x = x := by
  simp [diagConj]

theorem conj_mul_diag (e f : DiagCoords K) (x : Effective H K) :
    diagConj (e*f) x = diagConj e (diagConj f x) := by
  simp [diagConj,mul_assoc]

theorem conj_projection (e : DiagCoords K) (x : Effective H K) :
    projection H K (diagConj e x) = projection H K x := by
  simp [diagConj,projection_diagonal]

theorem conj_square (e : DiagCoords K) (x : Effective H K) (hx : x^2 = 1) :
    (diagConj e x)^2 = 1 := by
  rw [pow_two] at hx
  simp only [diagConj,pow_two,mul_assoc,inv_mul_cancel_left,← mul_assoc x x,hx,one_mul,
    mul_inv_cancel]

theorem conj_translation (e : DiagCoords K) (x : Effective H K) :
    diagonalPart (diagConj e x) =
      diagonalPart x * (e / relabelDiag K (projection H K x).val e) := by
  unfold diagConj
  rw [← map_inv,(product_coords _ _).1,(product_coords _ _).1,
    map_mul,projection_diagonal,one_mul,transport_one]
  change e * diagonalPart x * relabelDiag K (projection H K x).val e⁻¹ = _
  rw [map_inv,div_eq_mul_inv,mul_comm e (diagonalPart x),mul_assoc]

def fixedDiagonal (K : Type*) [Field K] (s : FourPerm) : Subgroup (DiagCoords K) where
  carrier := {e | relabelDiag K s e = e}
  one_mem' := map_one _
  mul_mem' := fun {a b} ha hb => (map_mul _ a b).trans (congrArg₂ (· * ·) ha hb)
  inv_mem' := fun {a} ha => (map_inv _ a).trans (congrArg Inv.inv ha)

theorem conj_stabilizer (e : DiagCoords K) (x : Effective H K) :
    diagConj e x = x ↔ e ∈ fixedDiagonal K (projection H K x).val := by
  rw [← (splitCoords H K).injective.eq_iff]
  change (diagonalPart (diagConj e x),projection H K (diagConj e x)) =
    (diagonalPart x,projection H K x) ↔ relabelDiag K _ e = e
  rw [conj_projection,conj_translation,Prod.mk.injEq,eq_self,and_true,mul_eq_left,div_eq_one,eq_comm]

theorem diagOrbit_eq {x y : Effective H K} : diagOrbit y = diagOrbit x ↔ y ∈ diagOrbit x := by
  constructor
  · intro h
    rw [← h]
    exact ⟨1,conj_one_diag y⟩
  · rintro ⟨e,rfl⟩
    ext z
    constructor
    · rintro ⟨f,rfl⟩
      exact ⟨f*e,conj_mul_diag _ _ _⟩
    · rintro ⟨f,rfl⟩
      exact ⟨f*e⁻¹,by dsimp only; rw [← conj_mul_diag,inv_mul_cancel_right]⟩

theorem orbit_preserves_fiber {h : H} (x : SquareFiber K h) {y : Effective H K}
    (hy : y ∈ diagOrbit x.val) : projection H K y = h ∧ y^2 = 1 := by
  obtain ⟨e,rfl⟩ := hy
  exact ⟨(conj_projection e _).trans x.property.1,conj_square e _ x.property.2⟩

#print axioms conj_one_diag
#print axioms conj_mul_diag
#print axioms conj_projection
#print axioms conj_square
#print axioms conj_translation
#print axioms conj_stabilizer
#print axioms diagOrbit_eq
#print axioms orbit_preserves_fiber

end Effective
end ChebyshevLocal
