import ColorCycles

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev KernelCubes (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : ConjClasses (Effective H K) // ∃ x : Effective H K,
    x^3 = 1 ∧ projection H K x = 1 ∧ ConjClasses.mk x = C}

abbrev KernelCubeElements (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {x : Effective H K // x^3 = 1 ∧ projection H K x = 1}

def coloredMap (H : Subgroup FourPerm) (c : CubeColors K) : KernelCubeElements H K :=
  ⟨diagonalMap H K (colorTuple c).val,by rw [← map_pow,(colorTuple c).property,map_one],
    projection_diagonal _⟩

theorem colored_bijective (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Function.Bijective (coloredMap (K := K) H) := by
  constructor
  · intro c b he
    apply (colorEquiv K).symm.injective
    exact Subtype.ext (diagonal_injective (H := H) (congrArg Subtype.val he))
  · rintro ⟨x,hx,hp⟩
    obtain ⟨d,rfl⟩ := (kernel_image x).mp hp
    have hd : d^3 = 1 := diagonal_injective (H := H) (by rw [map_pow,hx,map_one])
    obtain ⟨c,hc⟩ := (colorEquiv K).symm.surjective ⟨d,hd⟩
    exact ⟨c,Subtype.ext (congrArg (diagonalMap H K) (congrArg Subtype.val hc))⟩

def coloredClass (H : Subgroup FourPerm) (c : CubeColors K) : KernelCubes H K :=
  let x := coloredMap H c
  ⟨ConjClasses.mk x.val,x.val,x.property.1,x.property.2,rfl⟩

local instance colorAction : MulAction H (CubeColors K) where
  smul w c := c ∘ ⇑(w.val⁻¹)
  one_smul c := by change c ∘ ⇑((1 : FourPerm)⁻¹) = c; rw [inv_one]; rfl
  mul_smul w v c := by
    change c ∘ ⇑((w.val * v.val)⁻¹) = (c ∘ ⇑(v.val⁻¹)) ∘ ⇑(w.val⁻¹)
    rw [mul_inv_rev]
    rfl

theorem colored_eq (c b : CubeColors K) :
    coloredClass H c = coloredClass H b ↔ MulAction.orbitRel H (CubeColors K) c b := by
  rw [eq_comm,Subtype.ext_iff]
  change ConjClasses.mk (diagonalMap H K (colorTuple b).val) =
    ConjClasses.mk (diagonalMap H K (colorTuple c).val) ↔ ∃ w : H, b ∘ ⇑(w.val⁻¹) = c
  rw [ConjClasses.mk_eq_mk_iff_isConj,color_conjugate]
  exact (Equiv.inv H).exists_congr_right.symm

def colorQuotient (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Quotient (MulAction.orbitRel H (CubeColors K)) → KernelCubes H K :=
  Quotient.lift (coloredClass H) (fun _ _ h => (colored_eq _ _).mpr h)

theorem color_quotient_bijective (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Function.Bijective (colorQuotient H K) := by
  constructor
  · intro x y
    induction x using Quotient.inductionOn with
    | _ c =>
      induction y using Quotient.inductionOn with
      | _ b => exact fun he => Quotient.sound ((colored_eq c b).mp he)
  · rintro ⟨_,x,hx,hp,rfl⟩
    obtain ⟨c,hc⟩ := (colored_bijective H K).2 ⟨x,hx,hp⟩
    exact ⟨Quotient.mk _ c,Subtype.ext (congrArg ConjClasses.mk (congrArg Subtype.val hc))⟩

variable [Fintype K]

theorem kernel_cube_count (H : Subgroup FourPerm) :
    Nat.card (KernelCubeElements H K) = Nat.gcd 3 (Fintype.card K-1)^4 := by
  rw [← Nat.card_congr (Equiv.ofBijective _ (colored_bijective H K)),← cube_signs_card,
    Nat.card_eq_fintype_card,Nat.card_eq_fintype_card,Fintype.card_fun,Fintype.card_fin]

theorem kernel_cube_burnside (H : Subgroup FourPerm) :
    Nat.card (KernelCubes H K) * Nat.card H =
      ∑ w : H, Nat.gcd 3 (Fintype.card K-1) ^ colorCycles (vertexRow w.val) := by
  rw [← Nat.card_congr (Equiv.ofBijective _ (color_quotient_bijective H K)),
    Nat.card_eq_fintype_card,Nat.card_eq_fintype_card,
    ← MulAction.sum_card_fixedBy_eq_card_orbits_mul_card_group]
  refine (Equiv.sum_comp (Equiv.inv H) _).symm.trans ?_
  apply sum_congr rfl
  intro w _
  change Fintype.card {c : CubeColors K // c ∘ ⇑(w.val⁻¹⁻¹) = c} = _
  rw [inv_inv,← Nat.card_eq_fintype_card,fixed_colors_count,cube_signs_card]

#print axioms colored_bijective
#print axioms colored_eq
#print axioms color_quotient_bijective
#print axioms kernel_cube_count
#print axioms kernel_cube_burnside

end Effective
end ChebyshevLocal
