import NestedFluxFamilies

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

include hc hr hu hb hpq ha hn in
theorem flux_pivot_positive : 0 < boundaryFlux q a a := by
  have hlt := flux_strict_coordinate hc hr hu hb hpq ha hn
  simpa [single_dotProduct,Matrix.mulVec_single,flux_row hc hr hu hb hn] using hlt

include hc hr hu hadd in
theorem single_projection_difference (A : QuotientMatrix h U)
    (hs : ∀ j, ¬ q j → ∀ i, A i j = 0) (i k : TargetBlock h U) :
    (A - A * harmonicMeasure p) i k =
      A i a * ((1 : QuotientMatrix h U) a k - harmonicMeasure p a k) := by
  rw [show A - A * harmonicMeasure p = A * (1 - harmonicMeasure p) by
    rw [Matrix.mul_sub,mul_one],Matrix.mul_apply,Finset.sum_eq_single a]
  · rfl
  · intro j _ hj
    by_cases hq : q j
    · have hjp : p j := by
        by_contra h
        exact hj (hadd j hq h)
      rw [Matrix.sub_apply,measure_boundary_row hc hr hu hjp,sub_self,mul_zero]
    · rw [hs j hq,zero_mul]
  · simp

include hc hr hu hb hpq ha hn hadd in
theorem flux_pivot_row (k : TargetBlock h U) :
    (1 : QuotientMatrix h U) a k - harmonicMeasure p a k =
      boundaryFlux q a k / boundaryFlux q a a := by
  have he := single_projection_difference hc hr hu hadd (boundaryFlux q)
    (fun _ hj => flux_column hj) a k
  rw [(flux_mixed hc hr hu hb hpq).1,Matrix.sub_apply,flux_row hc hr hu hb hn,sub_zero] at he
  rw [eq_div_iff (flux_pivot_positive hc hr hu hb hpq ha hn).ne',mul_comm]
  exact he.symm

#print axioms flux_pivot_positive
#print axioms single_projection_difference
#print axioms flux_pivot_row

end Effective
end ChebyshevLocal
