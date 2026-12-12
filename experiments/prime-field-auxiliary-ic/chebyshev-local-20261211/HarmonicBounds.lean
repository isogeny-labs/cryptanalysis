import DirichletMinimum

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

variable {p : TargetBlock h U → Prop}

variable {f u v : QuotientVector h U}

theorem truncate_min (r x y : ℚ) : (min r x - min r y)^2 ≤ (x-y)^2 := by
  rw [sq_le_sq,abs_le]
  simp only [min_def]
  split_ifs <;> constructor <;>
    linarith [le_abs_self (x-y),neg_le_abs (x-y)]

theorem truncate_max (r x y : ℚ) : (max r x - max r y)^2 ≤ (x-y)^2 := by
  rw [sq_le_sq,abs_le]
  simp only [max_def]
  split_ifs <;> constructor <;>
    linarith [le_abs_self (x-y),neg_le_abs (x-y)]

include hc hr hu in
theorem harmonic_contraction (hb : p b) (he : HarmonicExtension p f u)
    (t : ℚ → ℚ) (ht : ∀ x y, (t x - t y)^2 ≤ (x-y)^2)
    (hf : ∀ i, p i → t (f i) = f i) :
    ∀ i, t (u i) = u i := by
  let w : QuotientVector h U := fun i => t (u i)
  have hw : MatchesBoundary p f w := by
    intro i hi
    change t (u i) = _
    rw [he.1 i hi,hf i hi]
  have hle : lapEnergy w ≤ lapEnergy u := by
    rw [lap_energy_identity hc hr hu,lap_energy_identity hc hr hu]
    apply div_le_div_of_nonneg_right _ (by norm_num)
    refine Finset.sum_le_sum fun i _ => Finset.sum_le_sum fun j _ => ?_
    exact mul_le_mul_of_nonneg_left (ht _ _) (Nat.cast_nonneg _)
  have hwu := (dirichlet_equality hc hr hu hb he hw).mp
    (le_antisymm hle (dirichlet_minimum hc hr hu he hw))
  exact congrFun hwu

include hc hr hu in
theorem harmonic_upper (hb : p b) (he : HarmonicExtension p f u)
    (r : ℚ) (hf : ∀ i, p i → f i ≤ r) : ∀ i, u i ≤ r := by
  intro i
  have ht := harmonic_contraction hc hr hu hb he (min r) (truncate_min r)
    (fun j hj => min_eq_right (hf j hj)) i
  exact ht ▸ min_le_left r (u i)

include hc hr hu in
theorem harmonic_lower (hb : p b) (he : HarmonicExtension p f u)
    (r : ℚ) (hf : ∀ i, p i → r ≤ f i) : ∀ i, r ≤ u i := by
  intro i
  have ht := harmonic_contraction hc hr hu hb he (max r) (truncate_max r)
    (fun j hj => max_eq_right (hf j hj)) i
  exact ht ▸ le_max_left r (u i)

include hc hr hu in
theorem singleton_harmonic (hb : p b) (hs : ∀ i, p i → i = b)
    (he : HarmonicExtension p f u) : ∀ i, u i = f b := by
  have hfix (i) (hi : p i) : f i = f b := congrArg f (hs i hi)
  exact fun i => le_antisymm (harmonic_upper hc hr hu hb he _ (fun j hj => (hfix j hj).le) i)
    (harmonic_lower hc hr hu hb he _ (fun j hj => (hfix j hj).ge) i)

theorem full_harmonic (hall : ∀ i, p i) (he : HarmonicExtension p f u) : u = f :=
  funext fun i => he.1 i (hall i)

#print axioms truncate_min
#print axioms truncate_max
#print axioms harmonic_contraction
#print axioms harmonic_upper
#print axioms harmonic_lower
#print axioms singleton_harmonic
#print axioms full_harmonic

end Effective
end ChebyshevLocal
