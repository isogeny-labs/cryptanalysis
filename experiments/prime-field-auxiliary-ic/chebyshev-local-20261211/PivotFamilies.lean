import PivotChains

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

def PivotLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  (∀ (p q : TargetBlock h U → Prop) [DecidablePred p] [DecidablePred q]
    (a b : TargetBlock h U), p b → (∀ i, p i → q i) → q a → ¬ p a →
    (∀ i, q i → ¬ p i → i = a) →
    let c := boundaryFlux q a a
    let A := pinRows (quotientLap h U) p
    deletionDet p = c * deletionDet q ∧
    c = deletionDet p / deletionDet q ∧
    (∀ i, A⁻¹ i a = harmonicMeasure q i a / c) ∧
    A⁻¹ a a = 1 / c) ∧
  (∀ (p q : TargetBlock h U → Prop) (b : TargetBlock h U) vs xs, p b →
    PivotChain h U p q vs xs →
    xs.prod * deletionDet q = deletionDet p ∧
    xs.prod = deletionDet p / deletionDet q ∧
    (∀ ws ys, PivotChain h U p q ws ys → xs.prod = ys.prod) ∧
    ((∀ i, q i) → xs.prod = deletionDet p))

include hc hr hu in
theorem quotient_pivot : PivotLaw h U := by
  constructor
  · intro p q _ _ a b hb hpq ha hn hadd
    exact ⟨pivot_determinant hc hr hu hpq ha hn hadd,pivot_ratio hc hr hu hpq ha hn hadd,
      pivot_inverse_column hc hr hu hb hpq ha hn hadd,
      pivot_inverse_diagonal hc hr hu hb hpq ha hn hadd⟩
  · intro p q b vs xs hb path
    exact ⟨pivot_chain_telescope hc hr hu path,pivot_chain_ratio hc hr hu hb path,
      fun _ _ other => pivot_chain_independent hc hr hu hb path other,
      pivot_chain_full hc hr hu path⟩

include hc in
theorem small_pivot (D : Subgroup Kˣ) : PivotLaw h (smallBlock D) :=
  quotient_pivot hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_pivot (D : Subgroup Kˣ) : PivotLaw h (largeBlock D) :=
  quotient_pivot hc (large_rule D) (large_order D)

#print axioms quotient_pivot
#print axioms small_pivot
#print axioms large_pivot

end Effective
end ChebyshevLocal
