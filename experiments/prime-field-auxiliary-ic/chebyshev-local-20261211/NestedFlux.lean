import FluxFamilies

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

variable {q : TargetBlock h U → Prop} [DecidablePred q]

include hc hr hu in
theorem flux_mixed (hb : p b) (hpq : ∀ i, p i → q i) :
    boundaryFlux q * harmonicMeasure p = boundaryFlux p ∧
    (harmonicMeasure p).transpose * boundaryFlux q = boundaryFlux p := by
  have he : boundaryFlux q * harmonicMeasure p = boundaryFlux p := by
    rw [boundaryFlux,Matrix.mul_assoc,(measure_nested hc hr hu hb hpq).2,boundaryFlux]
  refine ⟨he,?_⟩
  have ht := congrArg Matrix.transpose he
  rwa [Matrix.transpose_mul,flux_symmetric hc hr hu (hpq b hb),
    flux_symmetric hc hr hu hb] at ht

include hc hr hu in
theorem flux_gap_factor (hb : p b) (hpq : ∀ i, p i → q i) :
    boundaryFlux q - boundaryFlux p =
      (harmonicMeasure q - harmonicMeasure p).transpose * quotientLap h U *
      (harmonicMeasure q - harmonicMeasure p) := by
  have ht : (harmonicMeasure q).transpose * boundaryFlux p = boundaryFlux p := by
    have he : boundaryFlux p * harmonicMeasure q = boundaryFlux p := by
      rw [boundaryFlux,Matrix.mul_assoc,(measure_nested hc hr hu hb hpq).1]
    have he' := congrArg Matrix.transpose he
    rwa [Matrix.transpose_mul,flux_symmetric hc hr hu hb] at he'
  have hf (r : TargetBlock h U → Prop) [DecidablePred r] (hrb : r b) :
      (harmonicMeasure r).transpose * boundaryFlux r = boundaryFlux r :=
    (flux_mixed hc hr hu hrb (q := r) (fun _ hi => hi)).2
  rw [Matrix.mul_assoc,Matrix.mul_sub,Matrix.transpose_sub]
  change _ = (_ - _) * (boundaryFlux q - boundaryFlux p)
  rw [Matrix.sub_mul,Matrix.mul_sub,Matrix.mul_sub,hf q (hpq b hb),ht,
    (flux_mixed hc hr hu hb hpq).2,hf p hb,sub_self,sub_zero]

include hc hr hu in
theorem flux_gap_semidefinite (hb : p b) (hpq : ∀ i, p i → q i) :
    (boundaryFlux q - boundaryFlux p).PosSemidef := by
  rw [flux_gap_factor hc hr hu hb hpq]
  simpa using (lap_semidefinite hc hr hu).conjTranspose_mul_mul_same
    (harmonicMeasure q - harmonicMeasure p)

#print axioms flux_mixed
#print axioms flux_gap_factor
#print axioms flux_gap_semidefinite

end Effective
end ChebyshevLocal
