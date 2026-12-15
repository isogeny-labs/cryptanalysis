import SinglePivot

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

variable (hb : p b) (hpq : ∀ i, p i → q i) (ha : q a) (hn : ¬ p a)
variable (hadd : ∀ i, q i → ¬ p i → i = a)

include hc hr hu hb hpq ha hn hadd in
theorem measure_single_update :
    harmonicMeasure q - harmonicMeasure p =
      Matrix.vecMulVec (fun i => harmonicMeasure q i a)
        (fun k => boundaryFlux q k a / boundaryFlux q a a) := by
  ext i k
  have he := single_projection_difference hc hr hu hadd (harmonicMeasure q)
    (fun _ hj => measure_outside hj) i k
  have hs : boundaryFlux q a k = boundaryFlux q k a :=
    congrArg (fun A => A k a) (flux_symmetric hc hr hu ha)
  rw [(measure_nested hc hr hu hb hpq).2,flux_pivot_row hc hr hu hb hpq ha hn hadd,hs] at he
  exact he

include hc hr hu hb hpq ha hn hadd in
theorem flux_single_update :
    boundaryFlux q - boundaryFlux p =
      Matrix.vecMulVec (fun i => boundaryFlux q i a)
        (fun k => boundaryFlux q k a / boundaryFlux q a a) := by
  ext i k
  have he := single_projection_difference hc hr hu hadd (boundaryFlux q)
    (fun _ hj => flux_column hj) i k
  have hs : boundaryFlux q a k = boundaryFlux q k a :=
    congrArg (fun A => A k a) (flux_symmetric hc hr hu ha)
  rw [(flux_mixed hc hr hu hb hpq).1,flux_pivot_row hc hr hu hb hpq ha hn hadd,hs] at he
  exact he

#print axioms measure_single_update
#print axioms flux_single_update

end Effective
end ChebyshevLocal
