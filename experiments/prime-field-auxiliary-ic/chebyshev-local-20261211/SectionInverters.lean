import ReverserSigns

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

abbrev Inverters (x : G) := {z : G // orderOf z = 2 ∧ z*x*z⁻¹ = x⁻¹}

theorem section_reverse_iff (h : ThreeVertex H) (z : Effective H K) :
    z * sectionMap H K h.val * z⁻¹ = (sectionMap H K h.val)⁻¹ ↔
      transportDiag h.val (diagonalPart z) = diagonalPart z ∧
      projection H K z * h.val * (projection H K z)⁻¹ = h.val⁻¹ := by
  let v := projection H K z
  let d := diagonalPart z
  have hf : diagonalMap H K d * sectionMap H K v = z := factorization _
  rw [mul_inv_eq_iff_eq_mul,← map_inv,mul_inv_eq_iff_eq_mul]
  change z * _ = _ * z ↔ transportDiag h.val d = d ∧ v*h.val = h.val⁻¹*v
  rw [← hf,mul_assoc,← mul_assoc (sectionMap _ _ h.val⁻¹),section_diagonal,
    mul_assoc,← map_mul,← map_mul]
  change (splitCoords H K).symm (d,v*h.val) =
    (splitCoords H K).symm (transportDiag h.val⁻¹ d,h.val⁻¹*v) ↔ _
  rw [Equiv.apply_eq_iff_eq,Prod.mk.injEq]
  apply and_congr_left'
  change d = relabelDiag K h.val.val⁻¹ d ↔ relabelDiag K h.val.val d = d
  rw [← (relabelDiag K h.val.val).injective.eq_iff (a := d)
    (b := relabelDiag K h.val.val⁻¹ d),← relabel_mul,mul_inv_cancel,relabel_one]

theorem section_inverter_iff (h : ThreeVertex H) (z : Effective H K) :
    orderOf z = 2 ∧ z * sectionMap H K h.val * z⁻¹ = (sectionMap H K h.val)⁻¹ ↔
      (transportDiag h.val (diagonalPart z) = diagonalPart z ∧ (diagonalPart z)^2 = 1) ∧
      projection H K z * h.val * (projection H K z)⁻¹ = h.val⁻¹ := by
  rw [section_reverse_iff,order_two_iff,square_iff,squareCondition]
  constructor
  · rintro ⟨⟨⟨_,hs⟩,_⟩,hd,hv⟩
    have he : relabelDiag K (projection H K z).val (diagonalPart z) = diagonalPart z :=
      reverse_fixes (h := h) ⟨_,hv⟩ _ hd
    rw [he,← pow_two] at hs
    exact ⟨⟨hd,hs⟩,hv⟩
  · rintro ⟨⟨hd,hs⟩,hv⟩
    have ho := reversing_order h _ hv
    have he : relabelDiag K (projection H K z).val (diagonalPart z) = diagonalPart z :=
      reverse_fixes (h := h) ⟨_,hv⟩ _ hd
    have hp : (projection H K z)^2 = 1 := by rw [← ho,pow_orderOf_eq_one]
    rw [he,← pow_two (diagonalPart z),hs]
    refine ⟨⟨⟨congrArg Subtype.val (show projection H K z * projection H K z = 1 by
      rw [← pow_two,hp]),rfl⟩,?_⟩,hd,hv⟩
    intro hz
    simp [hz] at ho

def sectionPair (K : Type*) [Field K] (h : ThreeVertex H) :
    Inverters (sectionMap H K h.val) ≃ (ReverserDiagonal K h × VertexReversers h) where
  toFun z :=
    let hp := (section_inverter_iff h z.val).mp z.property
    (⟨diagonalPart z.val,hp.1⟩,⟨projection H K z.val,hp.2⟩)
  invFun p := ⟨(splitCoords H K).symm (p.1.val,p.2.val),by
    apply (section_inverter_iff h _).mpr
    have he := (splitCoords H K).apply_symm_apply (p.1.val,p.2.val)
    generalize (splitCoords H K).symm (p.1.val,p.2.val) = z at he ⊢
    change (diagonalPart z,projection H K z) = _ at he
    rw [Prod.mk.injEq] at he
    rw [he.1,he.2]
    exact ⟨p.1.property,p.2.property⟩⟩
  left_inv z := Subtype.ext ((splitCoords H K).symm_apply_apply z.val)
  right_inv p := by
    have he := (splitCoords H K).apply_symm_apply (p.1.val,p.2.val)
    exact Prod.ext (Subtype.ext (congrArg Prod.fst he)) (Subtype.ext (congrArg Prod.snd he))

#print axioms section_reverse_iff
#print axioms section_inverter_iff

end Effective
end ChebyshevLocal
