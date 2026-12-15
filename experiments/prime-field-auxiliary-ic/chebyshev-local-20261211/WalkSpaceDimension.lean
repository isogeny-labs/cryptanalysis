import QuotientDecomposition
import Mathlib.LinearAlgebra.Trace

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

def walkSpace (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) (i : WalkMode) :
    Submodule ℚ (QuotientVector h U) :=
  LinearMap.ker ((weightMatrix h U).toLin' - walkRoot K i • LinearMap.id)

theorem walkSpace_mem (i : WalkMode) (v : QuotientVector h U) :
    v ∈ walkSpace h U i ↔ InWalkSpace i v := by
  rw [walkSpace,LinearMap.mem_ker,LinearMap.sub_apply,LinearMap.smul_apply,
    LinearMap.id_apply,Matrix.toLin'_apply,sub_eq_zero]
  rfl

include hc hr hu in
theorem walk_is_projection (i : WalkMode) :
    LinearMap.IsProj (walkSpace h U i) (projector h U i).toLin' where
  map_mem v := (walkSpace_mem i _).mpr (into_walk_space hc hr i v)
  map_id v hv := fix_walk_space hc hr hu ((walkSpace_mem i v).mp hv)

include hc hr hu in
theorem walkSpace_finrank (i : WalkMode) :
    (Module.finrank ℚ (walkSpace h U i) : ℚ) = (projector h U i).trace := by
  rw [← (walk_is_projection hc hr hu i).trace, Matrix.trace_toLin'_eq]

#print axioms walkSpace_mem
#print axioms walk_is_projection
#print axioms walkSpace_finrank

end Effective
end ChebyshevLocal
