import EffectiveGroup

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev DiagCoords (K : Type*) [Field K] := Kˣ × Kˣ × Kˣ × Kˣ

def expandDiag (d : DiagCoords K) : Scales K :=
  (d.1,![1,d.2.1,d.2.2.1,d.2.2.2])

def readDiag (g : Scales K) : DiagCoords K :=
  (g.1,g.2 1,g.2 2,g.2 3)

def diagonalPart (x : Effective H K) := readDiag x.raw.2

theorem expand_read (g : Scales K) (h : g.2 0 = 1) : expandDiag (readDiag g) = g := by
  refine Prod.ext rfl ?_
  funext i
  fin_cases i
  · exact h.symm
  all_goals rfl

theorem expand_mul (d e : DiagCoords K) : expandDiag (d*e) = expandDiag d * expandDiag e := by
  refine Prod.ext rfl ?_
  funext i
  fin_cases i
  · exact (one_mul _).symm
  all_goals rfl

def diagonalElem (H : Subgroup FourPerm) (d : DiagCoords K) : Effective H K :=
  ⟨⟨(1,expandDiag d),rfl⟩⟩

theorem run_diagonal (d : DiagCoords K) (q : Six K) :
    run (diagonalElem H d) q = rescale (expandDiag d) q := by
  change rescale (expandDiag d) (permSix 1 q) = _
  rw [permSix_one]

def diagonalMap (H : Subgroup FourPerm) (K : Type*) [Field K] :
    DiagCoords K →* Effective H K where
  toFun := diagonalElem H
  map_one' := by
    have he : expandDiag (1 : DiagCoords K) = 1 := by
      refine Prod.ext rfl ?_
      funext i
      fin_cases i <;> rfl
    apply run_injective
    funext q
    rw [run_diagonal,he,rescale_one]
    exact (run_unit _).symm
  map_mul' d e := by
    apply run_injective
    funext q
    rw [run_mul,run_diagonal,run_diagonal,run_diagonal,expand_mul,rescale_mul]

theorem diagonal_injective : Function.Injective (diagonalMap H K) :=
  Function.LeftInverse.injective (show Function.LeftInverse diagonalPart (diagonalMap H K)
    from fun _ => rfl)

theorem projection_diagonal (d : DiagCoords K) :
    projection H K (diagonalMap H K d) = 1 := inv_one

theorem diagonal_section (d : DiagCoords K) (h : H) :
    (diagonalMap H K d * sectionMap H K h).raw = (h⁻¹,expandDiag d) := by
  let z : NormalTuples H K := ⟨(h⁻¹,expandDiag d),rfl⟩
  have he : diagonalMap H K d * sectionMap H K h = Effective.mk z := by
    apply run_injective
    funext q
    rw [run_mul]
    change run (diagonalElem H d) (run (purePerm K h) q) = _
    rw [run_diagonal,run_pure]
    rfl
  rw [he]
  rfl

theorem factorization (x : Effective H K) :
    diagonalMap H K (diagonalPart x) * sectionMap H K (projection H K x) = x := by
  apply run_injective
  funext q
  rw [run,diagonal_section]
  change tupleAction ((x.raw.1⁻¹)⁻¹,expandDiag (readDiag x.raw.2)) q = _
  rw [inv_inv,expand_read x.raw.2 x.params.property]
  rfl

def splitCoords (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Effective H K ≃ DiagCoords K × ↥H where
  toFun x := (diagonalPart x,projection H K x)
  invFun z := diagonalMap H K z.1 * sectionMap H K z.2
  left_inv := factorization
  right_inv z := by
    refine Prod.ext ?_ ?_
    · change readDiag (diagonalMap H K z.1 * sectionMap H K z.2).raw.2 = _
      rw [diagonal_section]
      rfl
    · change projection H K (_ * _) = _
      rw [map_mul,projection_diagonal,projection_section,one_mul]

theorem kernel_image (x : Effective H K) :
    x ∈ (projection H K).ker ↔ ∃ d, diagonalMap H K d = x := by
  constructor
  · intro h
    have he := factorization x
    rw [MonoidHom.mem_ker] at h
    rw [h,map_one,mul_one] at he
    exact ⟨_,he⟩
  · rintro ⟨d,rfl⟩
    exact projection_diagonal _

def kernelIso (H : Subgroup FourPerm) (K : Type*) [Field K] :
    DiagCoords K ≃* (projection H K).ker where
  toFun d := ⟨diagonalMap H K d,projection_diagonal d⟩
  invFun x := diagonalPart x.val
  left_inv _ := rfl
  right_inv x := by
    apply Subtype.ext
    obtain ⟨d,hd⟩ := (kernel_image _).mp x.property
    change diagonalMap H K (diagonalPart x.val) = x.val
    rw [← hd]
    rfl
  map_mul' d e := Subtype.ext (map_mul (diagonalMap H K) d e)

#print axioms expand_read
#print axioms expand_mul
#print axioms run_diagonal
#print axioms diagonal_injective
#print axioms projection_diagonal
#print axioms diagonal_section
#print axioms factorization
#print axioms kernel_image

end Effective
end ChebyshevLocal
