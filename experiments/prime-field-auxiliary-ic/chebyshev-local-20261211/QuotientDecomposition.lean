import QuotientEigenspaces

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

def SpectralDecomposition (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  (projector h U constant + projector h U plus + projector h U minus = 1) ∧
  (∀ i, (projector h U i).transpose = projector h U i) ∧
  (∀ i, projector h U i * projector h U i = projector h U i) ∧
  (∀ i j, i ≠ j → projector h U i * projector h U j = 0) ∧
  (∀ i, weightMatrix h U * projector h U i = walkRoot K i • projector h U i) ∧
  (∀ i, projector h U i * weightMatrix h U = walkRoot K i • projector h U i) ∧
  (∀ i, Set.range (projector h U i).mulVec = {v | InWalkSpace i v}) ∧
  (∀ v : QuotientVector h U, ∃! c, Decomposes v c)

include hc hr hu in
theorem spectral_decomposition : SpectralDecomposition h U :=
  ⟨projector_sum h U,projector_symmetric hc hr hu,projector_idempotent hc hr hu,
   fun _ _ hne => projector_disjoint hc hr hu hne,projector_eigen hc hr,projector_right hc hr hu,
   projector_image hc hr hu,unique_walk_split hc hr hu⟩

include hc in
theorem small_spectral (D : Subgroup Kˣ) : SpectralDecomposition h (smallBlock D) :=
  spectral_decomposition hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_spectral (D : Subgroup Kˣ) : SpectralDecomposition h (largeBlock D) :=
  spectral_decomposition hc (large_rule D) (large_order D)

#print axioms spectral_decomposition
#print axioms small_spectral
#print axioms large_spectral

end Effective
end ChebyshevLocal
