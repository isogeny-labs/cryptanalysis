import Lean

-- Core Lean has no `ℚ` notation (it is Mathlib's); bind it to `Rat` locally and refuse
-- silently auto-bound identifiers.
set_option autoImplicit false
local notation "ℚ" => Rat

/-!
# The sampling bound of `PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214`

Core Lean 4 (`leanprover/lean4:v4.35.0`), zero external dependencies, no `sorry`, no
custom axioms. Lead brief `LEAD-EXO-weak-class-instrument-calibration`, Lean obligation.

## What is proved and what is assumed

The lead brief asks for "the sampling bound used in the reading — for a statistic that is
an average of a `[−1,1]`-valued function over `T` independent uniform samples of two
distributions with mean gap `delta`, the one-sided detection power at level `alpha` is at
most `Phi(delta * sqrt(T) / 2 − z_{1−alpha})` (Hoeffding/Chebyshev form; prove the
variance/second-moment step exactly and state the normal approximation as the unproved
part)". This file splits that into three layers.

1. **Exact, proved** (`var_avg`, `var_avg_le`, `second_moment_*`): for `T` identically
   distributed, pairwise-uncorrelated samples of a statistic with values in `[−1,1]`, the
   sample average has variance `Var(X) / T ≤ 1 / T`; for a `±1`-valued statistic
   `Var(X) = 1 − mean(X)²` exactly.
2. **Exact, proved** (`level_chebyshev`, `power_chebyshev`): the Hoeffding/Chebyshev form
   with no approximation at all. A threshold `m₀ + ε` has level at most `1/(ε²T)` and, if
   the mean gap is `δ ≥ ε + κ`, power at least `1 − 1/(κ²T)`.
3. **Conditional on the normal approximation, stated as hypotheses and NOT proved**
   (`power_exact_normal`, `sampling_bound_normal`, `sampling_bound_avg_normal`,
   `brief_bound_conservative`, `brief_bound_tight`): if the standardized statistic has the
   standard normal CDF `Φ` under both laws, the level-`(1 − Φ z)` test has power
   `Φ(δ/s − z)` when `s` is a rational majorant of the standard deviation. The brief's
   constant is the conservative majorant `s = 2/√T`; the tight one is `s = 1/√T`.

Everything lives over the rationals because core Lean has no real numbers; `Φ` is an
arbitrary nondecreasing function with `Φ(−x) = 1 − Φ(x)`, which is all the proof uses.
The real-number reading is the usual one: `Φ` the standard normal CDF, `z_{1−α}` with
`Φ z = 1 − α`.

## Direction of the bound

The brief states the bound as "power **at most** `Φ(δ√T/2 − z_{1−α})`". In the normal
model the power of the level-`α` test is `Φ(δ/s − z) **exactly**` when the standard
deviation equals its majorant `s` (`power_exact_normal`), and it is **at least**
`Φ(δ/s − z)` for every smaller standard deviation (`sampling_bound_normal`). A sampling
bound is used as a guarantee ("with `δ√T/2 ≥ z_{1−α} + z_{1−β}` the power is at least
`1 − β`"), so this file states and proves the `≥` direction. The `≤` direction of the
brief's sentence is false for a statistic whose variance is below its bound.

## Out of scope (cited, not proved)

The trace identity behind the P3 control of the report, `#E(F_p) = p + 1 + Σ_x χ(x³ + ax + b)`
for a nonsingular short Weierstrass curve, equivalently `Σ_x χ(f(x)) = −t`, together with
the Weil bound `|Σ_x χ(f(x))| ≤ (deg f − 1)·√p = 2√p` for a squarefree cubic `f`, which
gives Hasse's theorem `|t| ≤ 2√p`. References: C. F. Gauss / A. Weil, *Sur les courbes
algébriques et les variétés abéliennes* (1948), and K. Ireland, M. Rosen, *A Classical
Introduction to Modern Number Theory*, 2nd ed., Springer GTM 84, Chapter 19 (character
sums and the Weil conjectures for curves); J. H. Silverman, *The Arithmetic of Elliptic
Curves*, GTM 106, Theorem V.1.1 (Hasse). The identity is verified numerically on all
3600 frozen curves by `weakclass analyse` (`fullcount-control.csv`, 0 mismatches); it is
not formalized here.

## Recorded gaps

* Independence of the `T` samples enters as the hypothesis `PairwiseUncorrelated` (each
  sample's statistic is uncorrelated with every later one). The `T`-fold product law that
  satisfies it is not constructed in this file.
* The normal approximation is not proved and cannot be: for a statistic with rational
  second moments it is an idealization. It appears only as the hypotheses `hn₀`, `hn₁`.
* `√T` is available only for perfect squares `T = k²`; the general case uses a rational
  majorant `s` with `s² ≥ 1/T`.
-/

namespace WeakClassPower

-- ---------------------------------------------------------------- rational helpers

theorem sq_nonneg (x : ℚ) : 0 ≤ x * x := by
  rcases Rat.le_total (a := x) (b := 0) with h | h
  · have h' : 0 ≤ -x := by simpa using Rat.neg_le_neg h
    have := Rat.mul_nonneg h' h'
    rwa [Rat.neg_mul, Rat.mul_neg, Rat.neg_neg] at this
  · exact Rat.mul_nonneg h h

theorem sq_le_one {x : ℚ} (h1 : -1 ≤ x) (h2 : x ≤ 1) : x * x ≤ 1 := by
  rcases Rat.le_total (a := 0) (b := x) with h | h
  · have a : x * x ≤ 1 * x := Rat.mul_le_mul_of_nonneg_right h2 h
    rw [Rat.one_mul] at a
    exact Rat.le_trans a h2
  · have hn : 0 ≤ -x := by simpa using Rat.neg_le_neg h
    have hx1 : -x ≤ 1 := by simpa using Rat.neg_le_neg h1
    have b : (-x) * (-x) ≤ 1 * (-x) := Rat.mul_le_mul_of_nonneg_right hx1 hn
    have c : 1 * (-x) ≤ 1 * 1 := Rat.mul_le_mul_of_nonneg_left hx1 (by decide : (0:ℚ) ≤ 1)
    simp only [Rat.one_mul] at b c
    have a : (-x) * (-x) ≤ 1 := Rat.le_trans b c
    rwa [Rat.neg_mul, Rat.mul_neg, Rat.neg_neg] at a

theorem le_add_of_nonneg_right {a c : ℚ} (h : 0 ≤ c) : a ≤ a + c := by
  rw [Rat.le_iff_sub_nonneg]
  have e : a + c - a = c := by grind
  rw [e]
  exact h

theorem ne_of_pos {a : ℚ} (h : 0 < a) : a ≠ 0 := fun e => Rat.lt_irrefl (e ▸ h)

/-- `a / s ≤ b / s` for a positive denominator. -/
theorem div_le_div_of_pos {a b s : ℚ} (hs : 0 < s) (h : a ≤ b) : a / s ≤ b / s := by
  rw [Rat.div_def, Rat.div_def]
  exact Rat.mul_le_mul_of_nonneg_right h (Rat.le_of_lt (Rat.inv_pos.mpr hs))

/-- `a ≤ b / c ↔ a * c ≤ b` for a positive divisor (the `≤` form of `Rat.lt_div_iff`). -/
theorem le_div_iff_mul_le {a b c : ℚ} (hc : 0 < c) : a ≤ b / c ↔ a * c ≤ b := by
  constructor
  · intro h
    have h2 : a * c ≤ b / c * c := Rat.mul_le_mul_of_nonneg_right h (Rat.le_of_lt hc)
    rw [Rat.div_mul_cancel (ne_of_pos hc)] at h2
    exact h2
  · intro h
    have e : a * c / c = a := Rat.mul_div_cancel (ne_of_pos hc)
    calc a = a * c / c := e.symm
      _ ≤ b / c := div_le_div_of_pos hc h

/-- A smaller positive denominator makes a nonnegative numerator larger. -/
theorem div_le_div_of_le_den {b s t : ℚ} (hb : 0 ≤ b) (ht : 0 < t) (h : t ≤ s) : b / s ≤ b / t := by
  have hs : 0 < s := by grind
  have hsi : 0 ≤ s⁻¹ := Rat.le_of_lt (Rat.inv_pos.mpr hs)
  have step1 : t * s⁻¹ ≤ s * s⁻¹ := Rat.mul_le_mul_of_nonneg_right h hsi
  rw [Rat.mul_comm s s⁻¹, Rat.inv_mul_cancel _ (ne_of_pos hs)] at step1
  have htt : t * t⁻¹ = 1 := by rw [Rat.mul_comm, Rat.inv_mul_cancel _ (ne_of_pos ht)]
  have step2 : t * s⁻¹ ≤ t * t⁻¹ := by rw [htt]; exact step1
  have inv : s⁻¹ ≤ t⁻¹ := Rat.le_of_mul_le_mul_left step2 ht
  rw [Rat.div_def, Rat.div_def]
  exact Rat.mul_le_mul_of_nonneg_left inv hb

/-- The algebraic core of the sampling bound: with standard deviations majorized by `s`,
a mean gap of at least `z·s` and a threshold one `z`-majorant above the null mean, the
alternative's `z`-score of the threshold is at least `δ / s − z`. -/
theorem key_inequality {δ z s₀ s₁ s : ℚ} (hs₁ : 0 < s₁) (hs : 0 < s)
    (hs₁le : s₁ ≤ s) (hs₀le : s₀ ≤ s) (hz : 0 ≤ z) (hδ : z * s ≤ δ) :
    δ / s - z ≤ (δ - z * s₀) / s₁ := by
  have nonneg : 0 ≤ δ - z * s := (Rat.le_iff_sub_nonneg (z * s) δ).mp hδ
  -- (δ - z·s) / s = δ / s - z
  have e : (δ - z * s) / s = δ / s - z := by
    rw [Rat.div_def, Rat.div_def]
    have hinv : s⁻¹ * s = 1 := Rat.inv_mul_cancel _ (ne_of_pos hs)
    grind
  -- (δ - z·s) / s ≤ (δ - z·s) / s₁
  have step1 : (δ - z * s) / s ≤ (δ - z * s) / s₁ := div_le_div_of_le_den nonneg hs₁ hs₁le
  -- δ - z·s ≤ δ - z·s₀
  have step2 : δ - z * s ≤ δ - z * s₀ := by
    have m : z * s₀ ≤ z * s := Rat.mul_le_mul_of_nonneg_left hs₀le hz
    have e : (δ - z * s₀) - (δ - z * s) = z * s - z * s₀ := by grind
    have h3 : 0 ≤ (δ - z * s₀) - (δ - z * s) := by
      rw [e]
      exact (Rat.le_iff_sub_nonneg (z * s₀) (z * s)).mp m
    exact (Rat.le_iff_sub_nonneg (δ - z * s) (δ - z * s₀)).mpr h3
  have step3 : (δ - z * s) / s₁ ≤ (δ - z * s₀) / s₁ := div_le_div_of_pos hs₁ step2
  rw [← e]
  exact Rat.le_trans step1 step3

-- ---------------------------------------------------------------- probability

/-- A probability law on `Ω` as an expectation functional on rational-valued random
variables: nonnegative on nonnegative functions, additive, homogeneous and normalized.
These are the Daniell axioms of a positive linear functional of norm one. -/
structure Prob (Ω : Type) where
  E : (Ω → ℚ) → ℚ
  E_nonneg : ∀ f : Ω → ℚ, (∀ ω, 0 ≤ f ω) → 0 ≤ E f
  E_add : ∀ f g : Ω → ℚ, E (fun ω => f ω + g ω) = E f + E g
  E_const : ∀ c : ℚ, E (fun _ => c) = c
  E_smul : ∀ (c : ℚ) (f : Ω → ℚ), E (fun ω => c * f ω) = c * E f

namespace Prob

variable {Ω : Type} (P : Prob Ω)

theorem E_congr {f g : Ω → ℚ} (h : ∀ ω, f ω = g ω) : P.E f = P.E g :=
  congrArg P.E (funext h)

theorem E_le {f g : Ω → ℚ} (h : ∀ ω, f ω ≤ g ω) : P.E f ≤ P.E g := by
  have e : P.E g = P.E f + P.E (fun ω => g ω - f ω) := by
    rw [P.E_congr (f := g) (g := fun ω => f ω + (g ω - f ω))
      (fun ω => by rw [Rat.add_comm, Rat.sub_add_cancel]), P.E_add]
  rw [e]
  exact le_add_of_nonneg_right (P.E_nonneg _ (fun ω => (Rat.le_iff_sub_nonneg (f ω) (g ω)).mp (h ω)))

theorem E_linear (a b c : ℚ) (f g : Ω → ℚ) :
    P.E (fun ω => a * f ω + b * g ω + c) = a * P.E f + b * P.E g + c := by
  rw [P.E_congr (f := fun ω => a * f ω + b * g ω + c)
      (g := fun ω => (fun ω => a * f ω + b * g ω) ω + (fun _ => c) ω)
      (fun ω => by grind), P.E_add, P.E_add, P.E_smul, P.E_smul, P.E_const]

theorem E_neg (X : Ω → ℚ) : P.E (fun ω => -X ω) = -P.E X := by
  rw [show (fun ω => -X ω) = fun ω => (-1) * X ω from funext (fun ω => by grind), P.E_smul]
  grind

/-- Probability of an event `A` with a decidable statement. -/
def prob (A : Ω → Prop) [DecidablePred A] : ℚ := P.E (fun ω => if A ω then 1 else 0)

theorem prob_nonneg (A : Ω → Prop) [DecidablePred A] : 0 ≤ P.prob A :=
  P.E_nonneg _ (fun ω => by by_cases h : A ω <;> simp only [h, ite_true, ite_false] <;> decide)

theorem prob_le_one (A : Ω → Prop) [DecidablePred A] : P.prob A ≤ 1 := by
  have : P.prob A ≤ P.E (fun _ : Ω => 1) :=
    P.E_le (f := fun ω => if A ω then 1 else 0) (g := fun _ => 1)
      (fun ω => by by_cases h : A ω <;> simp only [h, ite_true, ite_false] <;> decide)
  rwa [P.E_const] at this

theorem prob_mono (A B : Ω → Prop) [DecidablePred A] [DecidablePred B]
    (h : ∀ ω, A ω → B ω) : P.prob A ≤ P.prob B :=
  P.E_le (f := fun ω => if A ω then 1 else 0) (g := fun ω => if B ω then 1 else 0)
    (fun ω => by
      by_cases hx : A ω
      · have hy : B ω := h ω hx
        simp only [hx, hy, ite_true, Rat.le_refl]
      · by_cases hy : B ω
        · simp only [hx, hy, ite_false, ite_true]
          decide
        · simp only [hx, hy, ite_false, Rat.le_refl])

/-- Pointwise equivalent decidable events have the same probability. -/
theorem prob_congr (A B : Ω → Prop) [DecidablePred A] [DecidablePred B]
    (h : ∀ ω, A ω ↔ B ω) : P.prob A = P.prob B :=
  P.E_congr (f := fun ω => if A ω then 1 else 0) (g := fun ω => if B ω then 1 else 0)
    (fun ω => by
      by_cases hx : A ω
      · have hy : B ω := (h ω).mp hx
        simp only [hx, hy, ite_true]
      · have hy : ¬ B ω := fun e => hx ((h ω).mpr e)
        simp only [hx, hy, ite_false])

theorem prob_compl (A : Ω → Prop) [DecidablePred A] :
    P.prob A + P.prob (fun ω => ¬A ω) = 1 := by
  have h : P.prob A + P.prob (fun ω => ¬A ω) =
      P.E (fun ω => (if A ω then 1 else 0) + (if ¬A ω then 1 else 0)) := by
    unfold prob
    show (P.E fun ω => if A ω then 1 else 0) + P.E (fun ω => if ¬A ω then 1 else 0) = _
    rw [P.E_add]
  rw [h, P.E_congr (f := fun ω => (if A ω then 1 else 0) + (if ¬A ω then 1 else 0))
      (g := fun _ => 1) (fun ω => by
    by_cases hx : A ω <;> simp [hx, Rat.add_zero, Rat.zero_add]),
    P.E_const]

/-- The mean of a random variable. -/
def mean (X : Ω → ℚ) : ℚ := P.E X

/-- The variance of a random variable, as the second moment minus the squared mean. -/
def var (X : Ω → ℚ) : ℚ := P.E (fun ω => X ω * X ω) - P.E X * P.E X

theorem var_eq (X : Ω → ℚ) :
    P.var X = P.E (fun ω => (X ω - P.E X) * (X ω - P.E X)) := by
  unfold var
  rw [P.E_congr (f := fun ω => (X ω - P.E X) * (X ω - P.E X))
      (g := fun ω => 1 * (X ω * X ω) + (-2 * P.E X) * X ω + (P.E X * P.E X))
      (fun ω => by grind), P.E_linear, Rat.one_mul]
  grind

theorem var_nonneg (X : Ω → ℚ) : 0 ≤ P.var X := by
  rw [P.var_eq]
  exact P.E_nonneg _ (fun ω => sq_nonneg _)

theorem var_neg (X : Ω → ℚ) : P.var (fun ω => -X ω) = P.var X := by
  unfold var
  rw [P.E_congr (f := fun ω => -X ω * -X ω) (g := fun ω => X ω * X ω) (fun ω => by grind),
    P.E_neg]
  grind

/-- **Second-moment step for a bounded statistic.** A statistic with values in `[−1,1]`
has second moment at most `1` and variance at most `1`. -/
theorem second_moment_le_one (X : Ω → ℚ) (hX : ∀ ω, -1 ≤ X ω ∧ X ω ≤ 1) :
    P.E (fun ω => X ω * X ω) ≤ 1 := by
  have := P.E_le (f := fun ω => X ω * X ω) (g := fun _ => 1)
    (fun ω => sq_le_one (hX ω).1 (hX ω).2)
  rwa [P.E_const] at this

theorem var_le_one (X : Ω → ℚ) (hX : ∀ ω, -1 ≤ X ω ∧ X ω ≤ 1) : P.var X ≤ 1 := by
  have h1 := P.second_moment_le_one X hX
  have h2 := sq_nonneg (P.E X)
  unfold var
  grind

/-- **Second-moment step for a `±1`-valued statistic** (a quadratic character): the second
moment is exactly `1` and the variance exactly `1 − mean²`. -/
theorem second_moment_pm_one (X : Ω → ℚ) (hX : ∀ ω, X ω = 1 ∨ X ω = -1) :
    P.E (fun ω => X ω * X ω) = 1 := by
  rw [P.E_congr (f := fun ω => X ω * X ω) (g := fun _ => 1)
      (fun ω => by rcases hX ω with h | h <;> rw [h] <;> grind)]
  exact P.E_const 1

theorem var_pm_one (X : Ω → ℚ) (hX : ∀ ω, X ω = 1 ∨ X ω = -1) :
    P.var X = 1 - P.E X * P.E X := by
  have := P.second_moment_pm_one X hX
  unfold var
  grind

/-- **Chebyshev's inequality, one-sided, exact.** `P(X ≥ E X + ε) ≤ Var(X) / ε²`. -/
theorem chebyshev_one_sided (X : Ω → ℚ) (ε : ℚ) (hε : 0 < ε) :
    ε * ε * P.prob (fun ω => P.E X + ε ≤ X ω) ≤ P.var X := by
  have pointwise : ∀ ω,
      ε * ε * (if P.E X + ε ≤ X ω then 1 else 0) ≤ (X ω - P.E X) * (X ω - P.E X) := by
    intro ω
    by_cases h : P.E X + ε ≤ X ω
    · simp only [h, ite_true, Rat.mul_one]
      have hx : ε ≤ X ω - P.E X := by rw [Rat.le_sub_iff, Rat.add_comm]; exact h
      have hx0 : 0 ≤ X ω - P.E X := Rat.le_trans (Rat.le_of_lt hε) hx
      calc ε * ε ≤ (X ω - P.E X) * ε := Rat.mul_le_mul_of_nonneg_right hx (Rat.le_of_lt hε)
        _ ≤ (X ω - P.E X) * (X ω - P.E X) := Rat.mul_le_mul_of_nonneg_left hx hx0
    · simp [h, sq_nonneg]
  have := P.E_le (f := fun ω => ε * ε * (if P.E X + ε ≤ X ω then 1 else 0))
      (g := fun ω => (X ω - P.E X) * (X ω - P.E X)) pointwise
  unfold prob
  rw [P.E_smul, ← P.var_eq] at this
  exact this

end Prob

-- ---------------------------------------------------------------- samples

variable {Ω : Type}

/-- Pointwise sum of a list of random variables. -/
def sumRV : List (Ω → ℚ) → Ω → ℚ
  | [], _ => 0
  | X :: r, ω => X ω + sumRV r ω

theorem sumRV_nil : sumRV [] = fun _ : Ω => 0 := rfl
theorem sumRV_cons (X : Ω → ℚ) (r : List (Ω → ℚ)) :
    sumRV (X :: r) = fun ω => X ω + sumRV r ω := rfl

/-- Length of a list as a rational, so that no `Nat` cast is needed anywhere. -/
def lenQ {α : Type} : List α → ℚ
  | [] => 0
  | _ :: r => lenQ r + 1

/-- The sample average of a nonempty list of random variables. -/
def avgRV (r : List (Ω → ℚ)) : Ω → ℚ := fun ω => sumRV r ω / lenQ r

/-- Each sample's statistic is uncorrelated with every later one: the exact form of
independence the second-moment step consumes. -/
def PairwiseUncorrelated (P : Prob Ω) : List (Ω → ℚ) → Prop
  | [] => True
  | X :: r => (∀ Y ∈ r, P.E (fun ω => X ω * Y ω) = P.E X * P.E Y) ∧ PairwiseUncorrelated P r

/-- Each sample's statistic is uncorrelated with the sum of all later ones. -/
def TailUncorrelated (P : Prob Ω) : List (Ω → ℚ) → Prop
  | [] => True
  | X :: r => P.E (fun ω => X ω * sumRV r ω) = P.E X * P.E (sumRV r) ∧ TailUncorrelated P r

theorem lenQ_nonneg {α : Type} : ∀ l : List α, 0 ≤ lenQ l
  | [] => Rat.le_refl
  | _ :: t => Rat.le_trans (lenQ_nonneg t) (by show lenQ t ≤ lenQ t + 1; grind)

theorem lenQ_pos {α : Type} {r : List α} (h : r ≠ []) : 0 < lenQ r := by
  cases r with
  | nil => exact absurd rfl h
  | cons _ t => have := lenQ_nonneg t; show 0 < lenQ t + 1; grind

theorem E_sumRV (P : Prob Ω) (X : Ω → ℚ) (r : List (Ω → ℚ)) :
    P.E (sumRV (X :: r)) = P.E X + P.E (sumRV r) := by
  rw [sumRV_cons, P.E_add]

theorem E_mul_sumRV (P : Prob Ω) (X : Ω → ℚ) :
    ∀ r : List (Ω → ℚ), (∀ Y ∈ r, P.E (fun ω => X ω * Y ω) = P.E X * P.E Y) →
      P.E (fun ω => X ω * sumRV r ω) = P.E X * P.E (sumRV r)
  | [], _ => by
    rw [P.E_congr (f := fun ω => X ω * sumRV [] ω) (g := fun _ => 0)
        (fun ω => by rw [sumRV_nil]; grind), P.E_const, sumRV_nil, P.E_const, Rat.mul_zero]
  | Y :: t, h => by
    have ih := E_mul_sumRV P X t (fun Z hZ => h Z (List.mem_cons_of_mem Y hZ))
    have e : (fun ω => X ω * sumRV (Y :: t) ω) =
        fun ω => (fun ω => X ω * Y ω) ω + (fun ω => X ω * sumRV t ω) ω :=
      funext (fun ω => by rw [sumRV_cons]; grind)
    rw [e, P.E_add, h Y List.mem_cons_self, ih, ← Rat.mul_add, E_sumRV]

theorem E_sumRV_mean (P : Prob Ω) (m : ℚ) :
    ∀ r : List (Ω → ℚ), (∀ Y ∈ r, P.E Y = m) → P.E (sumRV r) = lenQ r * m
  | [], _ => by rw [sumRV_nil, P.E_const, show lenQ ([] : List (Ω → ℚ)) = 0 from rfl]; grind
  | X :: t, h => by
    rw [E_sumRV, h X List.mem_cons_self, E_sumRV_mean P m t
      (fun Z hZ => h Z (List.mem_cons_of_mem X hZ)), show lenQ (X :: t) = lenQ t + 1 from rfl]
    grind

/-- Pairwise uncorrelatedness implies the tail form used by the second-moment step. -/
theorem pairwise_tail (P : Prob Ω) :
    ∀ r : List (Ω → ℚ), PairwiseUncorrelated P r → TailUncorrelated P r
  | [], _ => trivial
  | X :: t, h => by
    refine ⟨?_, pairwise_tail P t h.2⟩
    exact E_mul_sumRV P X t h.1

/-- **Second-moment step, exact.** For identically distributed, tail-uncorrelated samples
with common mean `m` and common second moment `q`, the sum has second moment
`T·q + (T² − T)·m²`, i.e. the diagonal carries `q` and every off-diagonal pair `m²`. -/
theorem second_moment_sum (P : Prob Ω) (m q : ℚ) :
    ∀ r : List (Ω → ℚ), TailUncorrelated P r → (∀ Y ∈ r, P.E Y = m) →
      (∀ Y ∈ r, P.E (fun ω => Y ω * Y ω) = q) →
      P.E (fun ω => sumRV r ω * sumRV r ω) = lenQ r * q + (lenQ r * lenQ r - lenQ r) * (m * m)
  | [], _, _, _ => by
    rw [P.E_congr (f := fun ω => sumRV [] ω * sumRV [] ω) (g := fun _ => 0)
        (fun ω => by rw [sumRV_nil]; grind), P.E_const,
      show lenQ ([] : List (Ω → ℚ)) = 0 from rfl]
    grind
  | X :: t, hunc, hm, hq => by
    have ih := second_moment_sum P m q t hunc.2 (fun Z hZ => hm Z (List.mem_cons_of_mem X hZ))
      (fun Z hZ => hq Z (List.mem_cons_of_mem X hZ))
    have hs : P.E (sumRV t) = lenQ t * m :=
      E_sumRV_mean P m t (fun Z hZ => hm Z (List.mem_cons_of_mem X hZ))
    have hmX : P.E X = m := hm X List.mem_cons_self
    have e1 : (fun ω => sumRV (X :: t) ω * sumRV (X :: t) ω) =
        fun ω => (fun ω => X ω * X ω) ω +
          (fun ω => (2 : ℚ) * (fun ω => X ω * sumRV t ω) ω + sumRV t ω * sumRV t ω) ω :=
      funext (fun ω => by rw [sumRV_cons]; grind)
    have e2 : (fun ω => (2 : ℚ) * (fun ω => X ω * sumRV t ω) ω + sumRV t ω * sumRV t ω) =
        fun ω => (2 : ℚ) * (fun ω => X ω * sumRV t ω) ω +
          1 * (fun ω => sumRV t ω * sumRV t ω) ω + 0 :=
      funext (fun ω => by grind)
    rw [e1, P.E_add, e2, P.E_linear, hunc.1, hq X List.mem_cons_self, ih, hs, Rat.one_mul,
      show lenQ (X :: t) = lenQ t + 1 from rfl]
    grind

/-- **Variance of the sample average, exact:** `Var(avg) = (q − m²) / T`. -/
theorem var_avg (P : Prob Ω) (r : List (Ω → ℚ)) (hne : r ≠ []) (m q : ℚ)
    (hunc : TailUncorrelated P r) (hm : ∀ Y ∈ r, P.E Y = m)
    (hq : ∀ Y ∈ r, P.E (fun ω => Y ω * Y ω) = q) :
    P.var (avgRV r) = (q - m * m) / lenQ r := by
  have hl := lenQ_pos hne
  have hinv : (lenQ r)⁻¹ * lenQ r = 1 := Rat.inv_mul_cancel _ (ne_of_pos hl)
  have hsm := second_moment_sum P m q r hunc hm hq
  have hmean := E_sumRV_mean P m r hm
  -- the average is `lenQ r ⁻¹ • sumRV r`
  have eavg : avgRV r = fun ω => (lenQ r)⁻¹ * sumRV r ω :=
    funext (fun ω => by simp only [avgRV, Rat.div_def]; grind)
  have esq : (fun ω => avgRV r ω * avgRV r ω) =
      fun ω => ((lenQ r)⁻¹ * (lenQ r)⁻¹) * (sumRV r ω * sumRV r ω) := by
    funext ω
    simp only [avgRV, Rat.div_def]
    grind
  unfold Prob.var
  rw [esq, P.E_smul, hsm, eavg, P.E_smul, hmean, Rat.div_def]
  grind

/-- Mean of the sample average. -/
theorem mean_avg (P : Prob Ω) (r : List (Ω → ℚ)) (hne : r ≠ []) (m : ℚ)
    (hm : ∀ Y ∈ r, P.E Y = m) : P.E (avgRV r) = m := by
  have hl := lenQ_pos hne
  have hinv : (lenQ r)⁻¹ * lenQ r = 1 := Rat.inv_mul_cancel _ (ne_of_pos hl)
  have eavg : avgRV r = fun ω => (lenQ r)⁻¹ * sumRV r ω :=
    funext (fun ω => by simp only [avgRV, Rat.div_def]; grind)
  rw [eavg, P.E_smul, E_sumRV_mean P m r hm]
  grind

/-- **The variance bound used in the reading:** for a `[−1,1]`-valued statistic,
`Var(avg) ≤ 1 / T`. -/
theorem var_avg_le (P : Prob Ω) (r : List (Ω → ℚ)) (hne : r ≠ []) (m q : ℚ)
    (hunc : TailUncorrelated P r) (hm : ∀ Y ∈ r, P.E Y = m)
    (hq : ∀ Y ∈ r, P.E (fun ω => Y ω * Y ω) = q)
    (hb : ∀ Y ∈ r, ∀ ω, -1 ≤ Y ω ∧ Y ω ≤ 1) :
    P.var (avgRV r) ≤ 1 / lenQ r := by
  have hl := lenQ_pos hne
  cases r with
  | nil => exact absurd rfl hne
  | cons X t =>
    have hq1 : q ≤ 1 := by
      have := P.second_moment_le_one X (hb X List.mem_cons_self)
      rwa [hq X List.mem_cons_self] at this
    have h2 := sq_nonneg m
    rw [var_avg P (X :: t) hne m q hunc hm hq]
    exact div_le_div_of_pos hl (by grind)

/-- Any rational `s` with `s² ≥ 1 / T` majorizes the variance of the average. -/
theorem var_avg_le_majorant (P : Prob Ω) (r : List (Ω → ℚ)) (hne : r ≠ []) (m q s : ℚ)
    (hsm : 1 ≤ s * s * lenQ r)
    (hunc : TailUncorrelated P r) (hm : ∀ Y ∈ r, P.E Y = m)
    (hq : ∀ Y ∈ r, P.E (fun ω => Y ω * Y ω) = q)
    (hb : ∀ Y ∈ r, ∀ ω, -1 ≤ Y ω ∧ Y ω ≤ 1) :
    P.var (avgRV r) ≤ s * s := by
  have hl := lenQ_pos hne
  have h1 : 1 / lenQ r ≤ s * s := by
    have key : (1 / lenQ r) * lenQ r ≤ s * s * lenQ r := by
      rw [Rat.div_mul_cancel (ne_of_pos hl)]
      exact hsm
    exact Rat.le_of_mul_le_mul_right key hl
  exact Rat.le_trans (var_avg_le P r hne m q hunc hm hq hb) h1

-- ---------------------------------------------------------------- list sums and the uniform law

/-- Sum of a list of rationals (core Lean's `List.sum` has too few lemmas to use here). -/
def lsum : List ℚ → ℚ
  | [] => 0
  | a :: r => a + lsum r

theorem lsum_map_nonneg {α : Type} (f : α → ℚ) :
    ∀ l : List α, (∀ a ∈ l, 0 ≤ f a) → 0 ≤ lsum (l.map f)
  | [], _ => Rat.le_refl
  | a :: r, h => by
    have h1 := h a List.mem_cons_self
    have h2 := lsum_map_nonneg f r (fun b hb => h b (List.mem_cons_of_mem a hb))
    show 0 ≤ f a + lsum (r.map f)
    grind

theorem lsum_map_add {α : Type} (f g : α → ℚ) :
    ∀ l : List α, lsum (l.map fun a => f a + g a) = lsum (l.map f) + lsum (l.map g)
  | [] => by simp [lsum, Rat.add_zero]
  | a :: r => by
    show f a + g a + lsum (r.map fun a => f a + g a) = (f a + lsum (r.map f)) + (g a + lsum (r.map g))
    rw [lsum_map_add f g r]
    grind

theorem lsum_map_const {α : Type} (c : ℚ) :
    ∀ l : List α, lsum (l.map fun _ => c) = lenQ l * c
  | [] => by simp [lsum, lenQ, Rat.zero_mul]
  | _ :: r => by
    show c + lsum (r.map fun _ => c) = (lenQ r + 1) * c
    rw [lsum_map_const c r]
    grind

theorem lsum_map_smul {α : Type} (c : ℚ) (f : α → ℚ) :
    ∀ l : List α, lsum (l.map fun a => c * f a) = c * lsum (l.map f)
  | [] => by simp [lsum, Rat.mul_zero]
  | a :: r => by
    show c * f a + lsum (r.map fun a => c * f a) = c * (f a + lsum (r.map f))
    rw [lsum_map_smul c f r]
    grind

/-- `(1 / a) / b = 1 / (a * b)` for positive `a`, `b`. -/
theorem one_div_mul (a b : ℚ) (ha : 0 < a) (hb : 0 < b) : (1 / a) / b = 1 / (a * b) := by
  rw [Rat.div_def, Rat.div_def, Rat.div_def]
  have h1 : a⁻¹ * a = 1 := Rat.inv_mul_cancel _ (ne_of_pos ha)
  have h2 : b⁻¹ * b = 1 := Rat.inv_mul_cancel _ (ne_of_pos hb)
  have h3 : (a * b)⁻¹ * (a * b) = 1 := Rat.inv_mul_cancel _ (ne_of_pos (Rat.mul_pos ha hb))
  grind

/-- **The uniform law on a nonempty finite population** (the "uniform sample" of the
brief, for instance over the abscissae of a subgroup), as a `Prob`. -/
def uniformProb {α : Type} (l : List α) (hne : l ≠ []) : Prob α where
  E f := lsum (l.map f) / lenQ l
  E_nonneg f hf := by
    have hl := lenQ_pos (α := α) hne
    exact (le_div_iff_mul_le hl).mpr (by rw [Rat.zero_mul]; exact lsum_map_nonneg f l (fun a _ => hf a))
  E_add f g := by
    have hl := lenQ_pos (α := α) hne
    rw [lsum_map_add, Rat.div_def, Rat.div_def, Rat.div_def, Rat.add_mul]
  E_const c := by
    have hl := lenQ_pos (α := α) hne
    rw [lsum_map_const, Rat.mul_comm, Rat.mul_div_cancel (ne_of_pos hl)]
  E_smul c f := by
    have hl := lenQ_pos (α := α) hne
    rw [lsum_map_smul, Rat.div_def, Rat.div_def, Rat.mul_assoc]

-- ---------------------------------------------------------------- the exact, Chebyshev-form sampling bound

section ChebyshevForm
variable {Ω : Type}

/-- Chebyshev's one-sided inequality with the division carried out. -/
theorem chebyshev_div (Q : Prob Ω) (X : Ω → ℚ) (ε : ℚ) (hε : 0 < ε) :
    Q.prob (fun ω => Q.E X + ε ≤ X ω) ≤ Q.var X / (ε * ε) := by
  have h := Q.chebyshev_one_sided X ε hε
  have hee : 0 < ε * ε := Rat.mul_pos hε hε
  rw [Rat.mul_comm] at h
  exact (le_div_iff_mul_le hee).mpr h

variable (Q₀ Q₁ : Prob Ω) (r : List (Ω → ℚ)) (hne : r ≠ []) (m₀ m₁ q₀ q₁ ε κ : ℚ)

include hne

/-- **Level, exact.** Under the null law `Q₀` the test "average ≥ `m₀ + ε`" rejects with
probability at most `1 / (ε² T)`. No approximation is involved. -/
theorem level_chebyshev (hε : 0 < ε)
    (hunc : TailUncorrelated Q₀ r) (hm : ∀ Y ∈ r, Q₀.E Y = m₀)
    (hq : ∀ Y ∈ r, Q₀.E (fun ω => Y ω * Y ω) = q₀)
    (hb : ∀ Y ∈ r, ∀ ω, -1 ≤ Y ω ∧ Y ω ≤ 1) :
    Q₀.prob (fun ω => m₀ + ε ≤ avgRV r ω) ≤ 1 / (ε * ε * lenQ r) := by
  have hl := lenQ_pos hne
  have hee : 0 < ε * ε := Rat.mul_pos hε hε
  have hmean : Q₀.E (avgRV r) = m₀ := mean_avg Q₀ r hne m₀ hm
  have c := chebyshev_div Q₀ (avgRV r) ε hε
  rw [hmean] at c
  have h1 : Q₀.prob (fun ω => m₀ + ε ≤ avgRV r ω) ≤ (1 / lenQ r) / (ε * ε) :=
    Rat.le_trans c (div_le_div_of_pos hee (var_avg_le Q₀ r hne m₀ q₀ hunc hm hq hb))
  have e : 1 / (ε * ε * lenQ r) = (1 / lenQ r) / (ε * ε) := by
    rw [Rat.mul_comm, one_div_mul (lenQ r) (ε * ε) hl hee]
  rw [e]
  exact h1

include hne

/-- **Power, exact.** Under the alternative law `Q₁`, whose mean exceeds `m₀ + ε` by at
least `κ`, the same test rejects with probability at least `1 − 1 / (κ² T)`. -/
theorem power_chebyshev (hκ : 0 < κ) (hδ : ε + κ ≤ m₁ - m₀)
    (hunc : TailUncorrelated Q₁ r) (hm : ∀ Y ∈ r, Q₁.E Y = m₁)
    (hq : ∀ Y ∈ r, Q₁.E (fun ω => Y ω * Y ω) = q₁)
    (hb : ∀ Y ∈ r, ∀ ω, -1 ≤ Y ω ∧ Y ω ≤ 1) :
    1 - 1 / (κ * κ * lenQ r) ≤ Q₁.prob (fun ω => m₀ + ε < avgRV r ω) := by
  have hl := lenQ_pos hne
  have hkk : 0 < κ * κ := Rat.mul_pos hκ hκ
  have hmean : Q₁.E (avgRV r) = m₁ := mean_avg Q₁ r hne m₁ hm
  -- Chebyshev on the negated average: `P(-m₁ + κ ≤ -avg) ≤ Var / κ²`
  have neg : Q₁.E (fun ω => -avgRV r ω) = -m₁ := by rw [Q₁.E_neg, hmean]
  have c := chebyshev_div Q₁ (fun ω => -avgRV r ω) κ hκ
  rw [neg, Q₁.var_neg] at c
  have e : 1 / (κ * κ * lenQ r) = (1 / lenQ r) / (κ * κ) := by
    rw [Rat.mul_comm, one_div_mul (lenQ r) (κ * κ) hl hkk]
  have c2 : Q₁.prob (fun ω => -m₁ + κ ≤ -avgRV r ω) ≤ 1 / (κ * κ * lenQ r) := by
    rw [e]
    exact Rat.le_trans c (div_le_div_of_pos hkk (var_avg_le Q₁ r hne m₁ q₁ hunc hm hq hb))
  -- the event `{avg ≤ m₀ + ε}` is contained in `{avg ≤ m₁ − κ} = {-m₁ + κ ≤ -avg}`
  have sub : Q₁.prob (fun ω => avgRV r ω ≤ m₀ + ε) ≤ Q₁.prob (fun ω => -m₁ + κ ≤ -avgRV r ω) := by
    apply Q₁.prob_mono
    intro ω hle
    have en : -m₁ + κ = -(m₁ - κ) := by grind
    rw [en, Rat.neg_le_neg_iff]
    grind
  have compl : Q₁.prob (fun ω => avgRV r ω ≤ m₀ + ε) +
      Q₁.prob (fun ω => m₀ + ε < avgRV r ω) = 1 := by
    have h := Q₁.prob_compl (fun ω => avgRV r ω ≤ m₀ + ε)
    try dsimp only at h
    rw [Q₁.prob_congr (fun ω => ¬avgRV r ω ≤ m₀ + ε) (fun ω => m₀ + ε < avgRV r ω)
      (fun ω => by rw [Rat.not_le])] at h
    exact h
  have h2 : Q₁.prob (fun ω => avgRV r ω ≤ m₀ + ε) ≤ 1 / (κ * κ * lenQ r) := Rat.le_trans sub c2
  have h4 : 1 - Q₁.prob (fun ω => avgRV r ω ≤ m₀ + ε) = Q₁.prob (fun ω => m₀ + ε < avgRV r ω) := by
    rw [← compl]
    grind
  rw [← h4]
  grind

include hne

/-- **The sampling bound in Hoeffding/Chebyshev form, fully proved.** With `T` samples,
a `[−1,1]`-valued statistic, a threshold `ε` above the null mean and a mean gap of at
least `ε + κ`: level `≤ 1/(ε²T)` and power `≥ 1 − 1/(κ²T)`. So a gap
`δ ≥ 1/√(αT) + 1/√(βT)` is detectable at level `α` with power `1 − β`. -/
theorem sampling_bound_chebyshev (hε : 0 < ε) (hκ : 0 < κ) (hδ : ε + κ ≤ m₁ - m₀)
    (h₀unc : TailUncorrelated Q₀ r) (h₀m : ∀ Y ∈ r, Q₀.E Y = m₀)
    (h₀q : ∀ Y ∈ r, Q₀.E (fun ω => Y ω * Y ω) = q₀)
    (h₁unc : TailUncorrelated Q₁ r) (h₁m : ∀ Y ∈ r, Q₁.E Y = m₁)
    (h₁q : ∀ Y ∈ r, Q₁.E (fun ω => Y ω * Y ω) = q₁)
    (hb : ∀ Y ∈ r, ∀ ω, -1 ≤ Y ω ∧ Y ω ≤ 1) :
    Q₀.prob (fun ω => m₀ + ε ≤ avgRV r ω) ≤ 1 / (ε * ε * lenQ r) ∧
      1 - 1 / (κ * κ * lenQ r) ≤ Q₁.prob (fun ω => m₀ + ε < avgRV r ω) :=
  ⟨level_chebyshev Q₀ r hne m₀ q₀ ε hε h₀unc h₀m h₀q hb,
    power_chebyshev Q₁ r hne m₀ m₁ q₁ ε κ hκ hδ h₁unc h₁m h₁q hb⟩

end ChebyshevForm

-- ---------------------------------------------------------------- the normal-approximation form

section NormalForm
variable {Ω : Type}

/-- In the normal model the level-`(1 − Φ z)` test has power **exactly**
`Φ((δ − z·s₀)/s₁)`. The normal approximation is the hypothesis `hn₁`. -/
theorem power_exact_normal (Q₁ : Prob Ω) (S : Ω → ℚ) (Φ : ℚ → ℚ)
    (hΦsymm : ∀ a, Φ (-a) = 1 - Φ a)
    (m₀ δ s₀ s₁ z : ℚ) (hs₁ : 0 < s₁)
    (_hmean₁ : Q₁.E S = m₀ + δ)
    (hn₁ : ∀ c, Q₁.prob (fun ω => m₀ + δ + c * s₁ < S ω) = 1 - Φ c) :
    Q₁.prob (fun ω => m₀ + z * s₀ < S ω) = Φ ((δ - z * s₀) / s₁) := by
  have e : m₀ + δ + ((z * s₀ - δ) / s₁) * s₁ = m₀ + z * s₀ := by
    rw [Rat.div_def]
    have hi : s₁⁻¹ * s₁ = 1 := Rat.inv_mul_cancel _ (ne_of_pos hs₁)
    grind
  have keyiff : ∀ ω, m₀ + z * s₀ < S ω ↔ m₀ + δ + ((z * s₀ - δ) / s₁) * s₁ < S ω := by
    intro ω
    rw [e]
  have e2 : (z * s₀ - δ) / s₁ = -((δ - z * s₀) / s₁) := by
    rw [Rat.div_def, Rat.div_def]
    grind
  rw [Q₁.prob_congr _ _ keyiff, hn₁, e2, hΦsymm]
  grind

/-- **The sampling bound, normal-approximation form.** `s₀`, `s₁` are the statistic's
standard deviations under the null and the alternative, majorized by `s`. The normal
approximation is the hypothesis `hn₁` and is NOT proved; everything else is. -/
theorem sampling_bound_normal (Q₁ : Prob Ω) (S : Ω → ℚ) (Φ : ℚ → ℚ)
    (hΦmono : ∀ a b, a ≤ b → Φ a ≤ Φ b) (hΦsymm : ∀ a, Φ (-a) = 1 - Φ a)
    (m₀ δ s₀ s₁ s z : ℚ) (hs₁ : 0 < s₁) (hs : 0 < s) (hs₁le : s₁ ≤ s) (hs₀le : s₀ ≤ s)
    (hz : 0 ≤ z) (hδ : z * s ≤ δ)
    (_hmean₁ : Q₁.E S = m₀ + δ)
    (hn₁ : ∀ c, Q₁.prob (fun ω => m₀ + δ + c * s₁ < S ω) = 1 - Φ c) :
    Φ (δ / s - z) ≤ Q₁.prob (fun ω => m₀ + z * s₀ < S ω) := by
  rw [power_exact_normal Q₁ S Φ hΦsymm m₀ δ s₀ s₁ z hs₁ _hmean₁ hn₁]
  exact hΦmono _ _ (key_inequality hs₁ hs hs₁le hs₀le hz hδ)

/-- The bound for a `T`-sample average of a `[−1,1]`-valued statistic, with `s` any
rational majorant of `1/√T`. The exact parts are the two variance bounds; the test's
level under the null and its power under the alternative are the normal approximation. -/
theorem sampling_bound_avg_normal (Q₀ Q₁ : Prob Ω) (Φ : ℚ → ℚ)
    (hΦmono : ∀ a b, a ≤ b → Φ a ≤ Φ b) (hΦsymm : ∀ a, Φ (-a) = 1 - Φ a)
    (r : List (Ω → ℚ)) (hne : r ≠ []) (m₀ m₁ q₀ q₁ s z : ℚ)
    (hs : 0 < s) (hsm : 1 ≤ s * s * lenQ r)
    (h₀unc : TailUncorrelated Q₀ r) (h₀m : ∀ Y ∈ r, Q₀.E Y = m₀)
    (h₀q : ∀ Y ∈ r, Q₀.E (fun ω => Y ω * Y ω) = q₀)
    (h₁unc : TailUncorrelated Q₁ r) (h₁m : ∀ Y ∈ r, Q₁.E Y = m₁)
    (h₁q : ∀ Y ∈ r, Q₁.E (fun ω => Y ω * Y ω) = q₁)
    (hb : ∀ Y ∈ r, ∀ ω, -1 ≤ Y ω ∧ Y ω ≤ 1)
    (hz : 0 ≤ z) (hδ : z * s ≤ m₁ - m₀)
    (hn₀ : ∀ c, Q₀.prob (fun ω => m₀ + c * s < avgRV r ω) = 1 - Φ c)
    (hn₁ : ∀ c, Q₁.prob (fun ω => m₁ + c * s < avgRV r ω) = 1 - Φ c) :
    Φ ((m₁ - m₀) / s - z) ≤ Q₁.prob (fun ω => m₀ + z * s < avgRV r ω) ∧
      Q₀.prob (fun ω => m₀ + z * s < avgRV r ω) = 1 - Φ z ∧
      Q₀.var (avgRV r) ≤ s * s ∧ Q₁.var (avgRV r) ≤ s * s := by
  refine ⟨?_, hn₀ z,
    var_avg_le_majorant Q₀ r hne m₀ q₀ s hsm h₀unc h₀m h₀q hb,
    var_avg_le_majorant Q₁ r hne m₁ q₁ s hsm h₁unc h₁m h₁q hb⟩
  have hm1 : Q₁.E (avgRV r) = m₀ + (m₁ - m₀) := by
    rw [mean_avg Q₁ r hne m₁ h₁m]
    grind
  have hn₁' : ∀ c, Q₁.prob (fun ω => m₀ + (m₁ - m₀) + c * s < avgRV r ω) = 1 - Φ c := by
    intro c
    have h := hn₁ c
    rw [show m₁ = m₀ + (m₁ - m₀) by grind] at h
    exact h
  exact sampling_bound_normal Q₁ (avgRV r) Φ hΦmono hΦsymm m₀ (m₁ - m₀) s s s z hs hs
    Rat.le_refl Rat.le_refl hz hδ hm1 hn₁'

/-- For `T = k²` samples the standard-deviation majorant `c / k` satisfies
`(c/k)² · T = c²`. -/
theorem majorant_square {k : ℚ} (hk : 0 < k) {n : ℚ} (hn : n = k * k) (c : ℚ) :
    (c / k) * (c / k) * n = c * c := by
  have hc : c / k * k = c := by
    rw [Rat.div_def]
    have hi := Rat.inv_mul_cancel _ (ne_of_pos hk)
    grind
  rw [hn]
  grind

theorem eq_of_mul_eq_mul_right {a b c : ℚ} (hc : 0 < c) (h : a * c = b * c) : a = b :=
  Rat.le_antisymm (Rat.le_of_mul_le_mul_right (by rw [h]; exact Rat.le_refl) hc)
    (Rat.le_of_mul_le_mul_right (by rw [← h]; exact Rat.le_refl) hc)

theorem pos_div {k c : ℚ} (hk : 0 < k) (hc : 0 < c) : 0 < c / k := by
  rw [Rat.lt_div_iff hk, Rat.zero_mul]
  exact hc

theorem div_majorant {k d c : ℚ} (hk : 0 < k) (hc : 0 < c) : d / (c / k) = d * k / c := by
  have hpos := pos_div hk hc
  apply eq_of_mul_eq_mul_right hpos
  rw [Rat.div_mul_cancel (ne_of_pos hpos)]
  simp only [Rat.div_def]
  have hic : c⁻¹ * c = 1 := Rat.inv_mul_cancel _ (ne_of_pos hc)
  have hik : k⁻¹ * k = 1 := Rat.inv_mul_cancel _ (ne_of_pos hk)
  grind

theorem div_one {d : ℚ} : d / 1 = d := by
  rw [Rat.div_def]
  have h1 : (1 : ℚ)⁻¹ * 1 = 1 := Rat.inv_mul_cancel _ (by decide)
  grind

/-- **The lead brief's bound**, for `T = k²` samples: with the conservative
standard-deviation majorant `2/k` (twice the true bound `1/√T`), the level-`(1 − Φ z)`
test has power at least `Φ(δ·√T / 2 − z)`. -/
theorem brief_bound_conservative {Ω : Type} (Q₀ Q₁ : Prob Ω) (Φ : ℚ → ℚ)
    (hΦmono : ∀ a b, a ≤ b → Φ a ≤ Φ b) (hΦsymm : ∀ a, Φ (-a) = 1 - Φ a)
    (r : List (Ω → ℚ)) (hne : r ≠ []) (m₀ m₁ q₀ q₁ k z : ℚ) (hk : 0 < k) (hkT : lenQ r = k * k)
    (h₀unc : TailUncorrelated Q₀ r) (h₀m : ∀ Y ∈ r, Q₀.E Y = m₀)
    (h₀q : ∀ Y ∈ r, Q₀.E (fun ω => Y ω * Y ω) = q₀)
    (h₁unc : TailUncorrelated Q₁ r) (h₁m : ∀ Y ∈ r, Q₁.E Y = m₁)
    (h₁q : ∀ Y ∈ r, Q₁.E (fun ω => Y ω * Y ω) = q₁)
    (hb : ∀ Y ∈ r, ∀ ω, -1 ≤ Y ω ∧ Y ω ≤ 1)
    (hz : 0 ≤ z) (hδ : z * (2 / k) ≤ m₁ - m₀)
    (hn₀ : ∀ c, Q₀.prob (fun ω => m₀ + c * (2 / k) < avgRV r ω) = 1 - Φ c)
    (hn₁ : ∀ c, Q₁.prob (fun ω => m₁ + c * (2 / k) < avgRV r ω) = 1 - Φ c) :
    Φ ((m₁ - m₀) * k / 2 - z) ≤ Q₁.prob (fun ω => m₀ + z * (2 / k) < avgRV r ω) := by
  have hs : 0 < 2 / k := pos_div hk (by decide : (0:ℚ) < 2)
  have hsm : 1 ≤ (2 / k) * (2 / k) * lenQ r := by
    rw [majorant_square hk hkT 2]
    grind
  have h := (sampling_bound_avg_normal Q₀ Q₁ Φ hΦmono hΦsymm r hne m₀ m₁ q₀ q₁ (2 / k) z hs hsm
    h₀unc h₀m h₀q h₁unc h₁m h₁q hb hz hδ hn₀ hn₁).1
  rw [div_majorant hk (by decide : (0:ℚ) < 2)] at h
  exact h

/-- **The tight constant**, for `T = k²` samples: with the true standard-deviation bound
`1/k = 1/√T`, the power is at least `Φ(δ·√T − z)`. -/
theorem brief_bound_tight {Ω : Type} (Q₀ Q₁ : Prob Ω) (Φ : ℚ → ℚ)
    (hΦmono : ∀ a b, a ≤ b → Φ a ≤ Φ b) (hΦsymm : ∀ a, Φ (-a) = 1 - Φ a)
    (r : List (Ω → ℚ)) (hne : r ≠ []) (m₀ m₁ q₀ q₁ k z : ℚ) (hk : 0 < k) (hkT : lenQ r = k * k)
    (h₀unc : TailUncorrelated Q₀ r) (h₀m : ∀ Y ∈ r, Q₀.E Y = m₀)
    (h₀q : ∀ Y ∈ r, Q₀.E (fun ω => Y ω * Y ω) = q₀)
    (h₁unc : TailUncorrelated Q₁ r) (h₁m : ∀ Y ∈ r, Q₁.E Y = m₁)
    (h₁q : ∀ Y ∈ r, Q₁.E (fun ω => Y ω * Y ω) = q₁)
    (hb : ∀ Y ∈ r, ∀ ω, -1 ≤ Y ω ∧ Y ω ≤ 1)
    (hz : 0 ≤ z) (hδ : z * (1 / k) ≤ m₁ - m₀)
    (hn₀ : ∀ c, Q₀.prob (fun ω => m₀ + c * (1 / k) < avgRV r ω) = 1 - Φ c)
    (hn₁ : ∀ c, Q₁.prob (fun ω => m₁ + c * (1 / k) < avgRV r ω) = 1 - Φ c) :
    Φ ((m₁ - m₀) * k - z) ≤ Q₁.prob (fun ω => m₀ + z * (1 / k) < avgRV r ω) := by
  have hs : 0 < 1 / k := pos_div hk (by decide : (0:ℚ) < 1)
  have hsm : 1 ≤ (1 / k) * (1 / k) * lenQ r := by
    rw [majorant_square hk hkT 1]
    grind
  have h := (sampling_bound_avg_normal Q₀ Q₁ Φ hΦmono hΦsymm r hne m₀ m₁ q₀ q₁ (1 / k) z hs hsm
    h₀unc h₀m h₀q h₁unc h₁m h₁q hb hz hδ hn₀ hn₁).1
  rw [div_majorant hk (by decide : (0:ℚ) < 1)] at h
  have e : (m₁ - m₀) * k / 1 = (m₁ - m₀) * k := div_one
  rwa [e] at h

end NormalForm

end WeakClassPower

-- ---------------------------------------------------------------- axioms receipt

#print axioms WeakClassPower.sq_nonneg
#print axioms WeakClassPower.key_inequality
#print axioms WeakClassPower.Prob.chebyshev_one_sided
#print axioms WeakClassPower.Prob.var_pm_one
#print axioms WeakClassPower.Prob.var_le_one
#print axioms WeakClassPower.second_moment_sum
#print axioms WeakClassPower.var_avg
#print axioms WeakClassPower.var_avg_le
#print axioms WeakClassPower.var_avg_le_majorant
#print axioms WeakClassPower.uniformProb
#print axioms WeakClassPower.level_chebyshev
#print axioms WeakClassPower.power_chebyshev
#print axioms WeakClassPower.sampling_bound_chebyshev
#print axioms WeakClassPower.power_exact_normal
#print axioms WeakClassPower.sampling_bound_normal
#print axioms WeakClassPower.sampling_bound_avg_normal
#print axioms WeakClassPower.brief_bound_conservative
#print axioms WeakClassPower.brief_bound_tight
