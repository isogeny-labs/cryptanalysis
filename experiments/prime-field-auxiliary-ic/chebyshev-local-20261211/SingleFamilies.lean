import SingleEnergy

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

def SingleUpdateLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  ∀ (p q : TargetBlock h U → Prop) [DecidablePred p] [DecidablePred q]
    (a b : TargetBlock h U), p b → (∀ i, p i → q i) → q a → ¬ p a →
    (∀ i, q i → ¬ p i → i = a) →
    let A := boundaryFlux p
    let B := boundaryFlux q
    let M := harmonicMeasure p
    let N := harmonicMeasure q
    let c := B a a
    let v := fun i => B i a / c
    0 < c ∧
    N - M = Matrix.vecMulVec (fun i => N i a) v ∧
    B - A = Matrix.vecMulVec (fun i => B i a) v ∧
    (N - M).rank = 1 ∧ (B - A).rank = 1 ∧
    ∀ f, dotProduct f (B.mulVec f) - dotProduct f (A.mulVec f) = (B.mulVec f a)^2 / c

include hc hr hu in
theorem quotient_single_update : SingleUpdateLaw h U := by
  intro p q _ _ a b hb hpq ha hn hadd
  exact ⟨flux_pivot_positive hc hr hu hb hpq ha hn,
    measure_single_update hc hr hu hb hpq ha hn hadd,
    flux_single_update hc hr hu hb hpq ha hn hadd,
    measure_single_rank hc hr hu hb hpq ha hn hadd,
    flux_single_rank hc hr hu hb hpq ha hn hadd,
    flux_single_energy hc hr hu hb hpq ha hn hadd⟩

include hc in
theorem small_single_update (D : Subgroup Kˣ) : SingleUpdateLaw h (smallBlock D) :=
  quotient_single_update hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_single_update (D : Subgroup Kˣ) : SingleUpdateLaw h (largeBlock D) :=
  quotient_single_update hc (large_rule D) (large_order D)

#print axioms quotient_single_update
#print axioms small_single_update
#print axioms large_single_update

end Effective
end ChebyshevLocal
