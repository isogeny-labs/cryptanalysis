import BoundaryFlux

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

variable {a b : TargetBlock h U}

variable {p : TargetBlock h U → Prop} [DecidablePred p]

include hc hr hu in
theorem flux_semidefinite (hb : p b) :
    (boundaryFlux p).PosSemidef := by
  rw [flux_factor hc hr hu hb]
  simpa using (lap_semidefinite hc hr hu).conjTranspose_mul_mul_same (harmonicMeasure p)

include hc hr hu in
theorem flux_symmetric (hb : p b) :
    (boundaryFlux p).transpose = boundaryFlux p := by
  simpa [Matrix.IsHermitian] using (flux_semidefinite hc hr hu hb).isHermitian

include hc hr hu in
theorem flux_energy (hb : p b) (f : QuotientVector h U) :
    dotProduct f ((boundaryFlux p).mulVec f) =
      lapEnergy ((harmonicMeasure p).mulVec f) := by
  rw [flux_factor hc hr hu hb,Matrix.mul_assoc,← Matrix.mulVec_mulVec,
    Matrix.dotProduct_mulVec,Matrix.vecMul_transpose,← Matrix.mulVec_mulVec,lapEnergy]

include hc hr hu in
theorem flux_energy_zero (hb : p b) (f : QuotientVector h U) :
    dotProduct f ((boundaryFlux p).mulVec f) = 0 ↔ ∃ c : ℚ, ∀ i, p i → f i = c := by
  rw [flux_energy hc hr hu hb,lap_energy_zero hc hr hu]
  have he := measure_harmonic hc hr hu hb f
  constructor
  · rintro ⟨c,hcst⟩
    exact ⟨c,fun i hi => (he.1 i hi).symm.trans (hcst i)⟩
  · rintro ⟨c,hcst⟩
    exact ⟨c,fun i => le_antisymm
      (harmonic_upper hc hr hu hb he c (fun j hj => (hcst j hj).le) i)
      (harmonic_lower hc hr hu hb he c (fun j hj => (hcst j hj).ge) i)⟩

#print axioms flux_semidefinite
#print axioms flux_symmetric
#print axioms flux_energy
#print axioms flux_energy_zero

end Effective
end ChebyshevLocal
