import EffectiveSplit

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def fixedDiag (H : Subgroup FourPerm) (d : DiagCoords K) :=
  ∀ h : H, transportDiag h d = d

theorem commutes_diagonal (x : Effective H K) (d : DiagCoords K) :
    diagonalMap H K d * x = x * diagonalMap H K d ↔
      transportDiag (projection H K x) d = d := by
  let g := projection H K x
  let a := diagonalPart x
  have he : diagonalMap H K a * sectionMap H K g = x := factorization x
  change _ ↔ transportDiag g d = d
  rw [← he,← mul_assoc,← map_mul,mul_comm d a,map_mul,mul_assoc,mul_assoc,
    section_diagonal,mul_right_inj,mul_left_inj,diagonal_injective.eq_iff,eq_comm]

theorem commutes_section (x : Effective H K) (h : H) :
    sectionMap H K h * x = x * sectionMap H K h ↔
      transportDiag h (diagonalPart x) = diagonalPart x ∧
      h * projection H K x = projection H K x * h := by
  let g := projection H K x
  let a := diagonalPart x
  have he : diagonalMap H K a * sectionMap H K g = x := factorization x
  change _ ↔ transportDiag h a = a ∧ h*g = g*h
  rw [← he,← mul_assoc,section_diagonal,mul_assoc,mul_assoc,← map_mul,← map_mul]
  change (splitCoords H K).symm (transportDiag h a,h*g) =
    (splitCoords H K).symm (a,g*h) ↔ _
  rw [Equiv.apply_eq_iff_eq,Prod.mk.injEq]

theorem center_iff (x : Effective H K) :
    x ∈ Subgroup.center (Effective H K) ↔
      projection H K x ∈ Subgroup.center H ∧ fixedDiag H (diagonalPart x) ∧
      ∀ d : DiagCoords K, transportDiag (projection H K x) d = d := by
  rw [Subgroup.mem_center_iff,Subgroup.mem_center_iff]
  constructor
  · intro hx
    have he (h : H) := (commutes_section x h).mp (hx _)
    exact ⟨fun h => (he h).2,fun h => (he h).1,fun d => (commutes_diagonal x d).mp (hx _)⟩
  · rintro ⟨hc,hf,hd⟩ y
    rw [← factorization y,mul_assoc,(commutes_section x _).mpr ⟨hf _,hc _⟩,← mul_assoc,
      (commutes_diagonal x _).mpr (hd _),mul_assoc]

def diagWeight (d : DiagCoords K) := edgeWeights (expandDiag d)

theorem fixed_edges (h : H) (d : DiagCoords K) :
    transportDiag h d = d ↔ ∀ i, diagWeight d (edgeIndex h.val⁻¹ i) = diagWeight d i := by
  have he : transportDiag h d = d ↔
      sectionMap H K h * diagonalMap H K d = diagonalMap H K d * sectionMap H K h := by
    rw [section_diagonal,mul_left_inj,diagonal_injective.eq_iff]
  rw [he,← run_injective.eq_iff,funext_iff]
  simp only [run_mul,show sectionMap H K h = purePerm K h from rfl,
    show diagonalMap H K d = diagonalElem H d from rfl,run_pure,run_diagonal]
  constructor
  · intro he i
    apply Units.ext
    simpa [permSix,rescale,diagWeight] using congrFun (he (fun _ => 1)) i
  · intro hw q
    funext i
    unfold diagWeight at hw
    simp only [permSix,rescale,Function.comp_apply,hw]

theorem weights_separate (u : Kˣ) (hu : u ≠ 1) (i j : Fin 6)
    (h : ∀ d : DiagCoords K, diagWeight d i = diagWeight d j) : i = j := by
  have a := h (1,u,1,1)
  have b := h (1,1,u,1)
  have c := h (1,1,1,u)
  fin_cases i <;> fin_cases j <;> first | rfl |
    solve | simp [diagWeight,expandDiag,edgeWeights,hu,Ne.symm hu] at a b c

theorem action_kernel (u : Kˣ) (hu : u ≠ 1) (h : H) :
    (∀ d : DiagCoords K, transportDiag h d = d) ↔ h = 1 := by
  refine ⟨fun hh => ?_, by rintro rfl; exact transport_one⟩
  have he : h.val⁻¹ = 1 := edge_faithful _ (fun i =>
    weights_separate u hu _ _ (fun d => (fixed_edges h d).mp (hh d) i))
  exact Subtype.ext (inv_eq_one.mp he)

theorem faithful_diagonal (u : Kˣ) (hu : u ≠ 1) :
    Function.Injective (diagonalAction H K) := by
  intro g h he
  apply inv_mul_eq_one.mp
  apply (action_kernel u hu _).mp
  intro d
  change diagonalAction H K (g⁻¹*h) d = d
  rw [map_mul,map_inv,he,inv_mul_cancel]
  rfl

theorem self_centralizing (u : Kˣ) (hu : u ≠ 1) (x : Effective H K) :
    (∀ d, diagonalMap H K d * x = x * diagonalMap H K d) ↔
      x ∈ (diagonalMap H K).range := by
  simp only [commutes_diagonal,action_kernel u hu]
  exact kernel_image x

theorem center_nonbinary (u : Kˣ) (hu : u ≠ 1) (x : Effective H K) :
    x ∈ Subgroup.center (Effective H K) ↔
      projection H K x = 1 ∧ fixedDiag H (diagonalPart x) := by
  rw [center_iff,action_kernel u hu]
  exact ⟨fun h => ⟨h.2.2,h.2.1⟩, fun h => ⟨h.1.symm ▸ (Subgroup.center H).one_mem,h.2,h.1⟩⟩

#print axioms commutes_diagonal
#print axioms commutes_section
#print axioms center_iff
#print axioms fixed_edges
#print axioms weights_separate
#print axioms action_kernel
#print axioms faithful_diagonal
#print axioms self_centralizing
#print axioms center_nonbinary

end Effective
end ChebyshevLocal
