import PivotInverse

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

inductive PivotChain (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    (TargetBlock h U → Prop) → (TargetBlock h U → Prop) →
    List (TargetBlock h U) → List ℚ → Prop where
  | nil (p) : PivotChain h U p p [] []
  | cons {p q r : TargetBlock h U → Prop} {a : TargetBlock h U} {vs xs}
      (hpq : ∀ i, p i → q i) (ha : q a) (hn : ¬ p a) (hadd : ∀ i, q i → ¬ p i → i = a)
      (tail : PivotChain h U q r vs xs) :
      PivotChain h U p r (a :: vs) (boundaryFlux q a a :: xs)

variable {p q : TargetBlock h U → Prop} {b : TargetBlock h U}
variable {vs ws : List (TargetBlock h U)} {xs ys : List ℚ}

theorem pivot_chain_subset (path : PivotChain h U p q vs xs) : ∀ i, p i → q i := by
  induction path with
  | nil => exact fun _ hi => hi
  | cons hpq _ _ _ _ ih => exact fun i hi => ih i (hpq i hi)

include hc hr hu in
theorem pivot_chain_telescope (path : PivotChain h U p q vs xs) :
    xs.prod * deletionDet q = deletionDet p := by
  induction path with
  | nil => simp
  | cons hpq ha hn hadd _ ih =>
    rw [List.prod_cons,mul_assoc,ih]
    exact (pivot_determinant hc hr hu hpq ha hn hadd).symm

include hc hr hu in
theorem pivot_chain_ratio (hb : p b) (path : PivotChain h U p q vs xs) :
    xs.prod = deletionDet p / deletionDet q := by
  have hn : deletionDet q ≠ 0 :=
    (deletion_det_positive hc hr hu (pivot_chain_subset path b hb)).ne'
  exact (eq_div_iff hn).mpr (pivot_chain_telescope hc hr hu path)

include hc hr hu in
theorem pivot_chain_independent (hb : p b) (path : PivotChain h U p q vs xs)
    (other : PivotChain h U p q ws ys) : xs.prod = ys.prod :=
  (pivot_chain_ratio hc hr hu hb path).trans (pivot_chain_ratio hc hr hu hb other).symm

include hc hr hu in
theorem pivot_chain_full (path : PivotChain h U p q vs xs) (hall : ∀ i, q i) :
    xs.prod = deletionDet p := by
  have he := pivot_chain_telescope hc hr hu path
  have hd : deletionDet q = 1 := full_deletion hall
  rwa [hd,mul_one] at he

#print axioms pivot_chain_subset
#print axioms pivot_chain_telescope
#print axioms pivot_chain_ratio
#print axioms pivot_chain_independent
#print axioms pivot_chain_full

end Effective
end ChebyshevLocal
