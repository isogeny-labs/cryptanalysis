import QuotientMinpoly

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

include hc hr in
theorem annihilator_by_dimension (p : ℚ[X]) :
    aeval (quotientOp h U) p = 0 ↔
      ∀ i, 0 < Module.finrank ℚ (walkSpace h U i) → p.eval (walkRoot K i) = 0 := by
  simp only [quotient_annihilator hc hr, Nat.pos_iff_ne_zero, ne_eq, Submodule.finrank_eq_zero]

def MinpolyLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) (g : ℕ) :=
  let q := D.index / g
  let W := quotientOp h U
  let m := (minpoly ℚ W).natDegree
  (∀ p : ℚ[X], aeval W p = 0 ↔ ∀ i ∈ activeModes q g, p.eval (walkRoot K i) = 0) ∧
    minpoly ℚ W = modeProduct K (activeModes q g) ∧
    (m = 1 ↔ q = 1 ∧ g = 1) ∧
    (m = 2 ↔ (q = 1 ∧ g ≠ 1) ∨ (q = 2 ∧ g = 1)) ∧
    (m = 3 ↔ (q = 2 ∧ g ≠ 1) ∨ 3 ≤ q)

include hc hr hu in
theorem quotient_minpoly_law : MinpolyLaw h U D g :=
  ⟨active_annihilator hc hr hu,quotient_minpoly hc hr hu,quotient_degree_cases hc hr hu⟩

include hc in
theorem small_minpoly_law (D : Subgroup Kˣ) : MinpolyLaw h (smallBlock D) D 1 :=
  quotient_minpoly_law hc (small_rule D) (by rw [one_mul,small_order])

include hc in
theorem large_minpoly_law (D : Subgroup Kˣ) :
    MinpolyLaw h (largeBlock D) D (Nat.gcd D.index 3) :=
  quotient_minpoly_law hc (large_rule D) (large_order D)

#print axioms annihilator_by_dimension
#print axioms quotient_minpoly_law
#print axioms small_minpoly_law
#print axioms large_minpoly_law

end Effective
end ChebyshevLocal
