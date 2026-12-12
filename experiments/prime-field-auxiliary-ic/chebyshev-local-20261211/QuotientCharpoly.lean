import WalkEquivalence

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

open Polynomial

theorem mode_charpoly (i : WalkMode) :
    (modeAction h U i).charpoly =
      (X - C (walkRoot K i)) ^ Module.finrank ℚ (walkSpace h U i) := by
  rw [← LinearMap.charpoly_toMatrix _ (Module.finBasis ℚ _),modeAction,map_smul,
    LinearMap.toMatrix_id,Matrix.smul_one_eq_diagonal,Matrix.charpoly_diagonal]
  simp

theorem mode_determinant (i : WalkMode) :
    LinearMap.det (modeAction h U i) =
      walkRoot K i ^ Module.finrank ℚ (walkSpace h U i) := by
  rw [modeAction,LinearMap.det_smul,LinearMap.det_id,mul_one]

include hc hr hu in
theorem quotient_charpoly :
    let q := D.index / g
    let r := 3 * (q - 1)
    (quotientOp h U).charpoly =
      (X - C (joinValency K : ℚ)) * (X - C ((unitNumber K : ℚ) - 3)) ^ r *
        (X + 3) ^ (g * q ^ 2 - 1 - r) := by
  obtain ⟨e,he⟩ := quotient_conjugate hc hr hu
  dsimp only
  rw [← he,LinearEquiv.charpoly_conj,productAction,LinearMap.charpoly_prodMap,
    LinearMap.charpoly_prodMap,mode_charpoly,mode_charpoly,mode_charpoly,
    constant_dimension hc hr hu,plus_dimension hc hr hu,minus_dimension hc hr hu,
    target_factorization hc hr hu,← (rule_factorization hr hu).2.2,mul_comm _ g]
  norm_num [walkRoot,map_ofNat]

include hc hr hu in
theorem quotient_determinant :
    let q := D.index / g
    let r := 3 * (q - 1)
    LinearMap.det (quotientOp h U) =
      (joinValency K : ℚ) * ((unitNumber K : ℚ) - 3) ^ r *
        (-3) ^ (g * q ^ 2 - 1 - r) := by
  obtain ⟨e,he⟩ := quotient_conjugate hc hr hu
  have hd : LinearMap.det (quotientOp h U) = LinearMap.det (productAction h U) := by
    rw [← he]
    rw [LinearEquiv.conj_apply]
    exact LinearMap.det_conj (productAction h U) e
  dsimp only
  rw [hd,productAction,LinearMap.det_prodMap,LinearMap.det_prodMap,
    mode_determinant,mode_determinant,mode_determinant,constant_dimension hc hr hu,
    plus_dimension hc hr hu,minus_dimension hc hr hu,target_factorization hc hr hu,
    ← (rule_factorization hr hu).2.2,mul_comm _ g,pow_one]
  rfl

#print axioms mode_charpoly
#print axioms mode_determinant
#print axioms quotient_charpoly
#print axioms quotient_determinant

end Effective
end ChebyshevLocal
