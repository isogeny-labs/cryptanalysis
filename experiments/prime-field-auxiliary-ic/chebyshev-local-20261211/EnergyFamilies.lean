import DirichletPositivity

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

def DirichletLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  let L := quotientLap h U
  L.PosSemidef ∧
  (∀ v : QuotientVector h U,
    lapEnergy v = (∑ i, ∑ j, weightMatrix h U i j * (v i - v j)^2) / 2 ∧
    0 ≤ lapEnergy v ∧ (lapEnergy v = 0 ↔ ∃ c : ℚ, ∀ i, v i = c)) ∧
  (∀ (p : TargetBlock h U → Prop) [DecidablePred p] (b : TargetBlock h U), p b →
    let A := principalDeletion L p
    A.PosDef ∧ 0 < A.det ∧ 0 < responseMinor p b ∧ ((∀ i, p i) → A.det = 1))

include hc hr hu in
theorem quotient_dirichlet : DirichletLaw h U :=
  ⟨lap_semidefinite hc hr hu,
    fun v => ⟨lap_energy_identity hc hr hu v,lap_energy_nonneg hc hr hu v,
      lap_energy_zero hc hr hu v⟩,
    fun _ _ _ hb => ⟨deletion_posdef hc hr hu hb,deletion_det_positive hc hr hu hb,
      response_det_positive hc hr hu hb,full_deletion⟩⟩

include hc in
theorem small_dirichlet (D : Subgroup Kˣ) : DirichletLaw h (smallBlock D) :=
  quotient_dirichlet hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_dirichlet (D : Subgroup Kˣ) : DirichletLaw h (largeBlock D) :=
  quotient_dirichlet hc (large_rule D) (large_order D)

#print axioms quotient_dirichlet
#print axioms small_dirichlet
#print axioms large_dirichlet

end Effective
end ChebyshevLocal
