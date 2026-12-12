import Mathlib.RingTheory.Localization.Ideal
import Mathlib.Algebra.Polynomial.Derivative
import Mathlib.Algebra.Polynomial.FieldDivision
import Mathlib.Algebra.MvPolynomial.PDeriv
import Mathlib.LinearAlgebra.FiniteDimensional.Lemmas
import Mathlib.LinearAlgebra.Dimension.RankNullity
import Mathlib.Algebra.Field.ZMod
import Mathlib.Tactic

/-! Local length of four Chebyshev membership equations with one coupling. -/
noncomputable section
namespace ChebyshevLocal
section Tower
open Polynomial

variable {K : Type*} [Field K]

/-- The normalized Chebyshev doubling map. -/
def double (x : K) : K := 2 * x ^ 2 - 1

/-- The composed polynomial before imposing the terminal condition. -/
noncomputable def towerPoly (K : Type*) [Field K] : ℕ → K[X]
  | 0 => X
  | s + 1 => C 2 * towerPoly K s ^ 2 - 1

def towerValue (s : ℕ) (x : K) : K := (double^[s]) x

theorem eval_towerPoly (s : ℕ) (x : K) :
    (towerPoly K s).eval x = towerValue s x := by
  induction s with
  | zero => simp [towerPoly, towerValue]
  | succ s ih =>
    simp [towerPoly, towerValue, Function.iterate_succ_apply', double,
      show (towerPoly K s).eval x = (double^[s]) x from ih]

theorem degree_towerPoly (h₂ : (2 : K) ≠ 0) (s : ℕ) :
    (towerPoly K s).natDegree = 2 ^ s := by
  induction s with
  | zero => simp [towerPoly]
  | succ s ih =>
    have h : (C (2 : K) * towerPoly K s ^ 2).natDegree = 2 * 2 ^ s := by
      rw [natDegree_C_mul_of_isUnit h₂.isUnit, natDegree_pow, ih]
    rw [towerPoly, natDegree_sub_eq_left_of_natDegree_lt, h, pow_succ, Nat.mul_comm]
    rw [h, natDegree_one]
    positivity

/-- Two polynomial identities track ramification through every doubling step.
They hold over the field itself, including at the branch points. -/
theorem tower_derivative_identities (s : ℕ) (x : K) :
    let P := towerPoly K s
    (x ^ 2 - 1) * (derivative P).eval x ^ 2 = 4 ^ s * (P.eval x ^ 2 - 1) ∧
    (x ^ 2 - 1) * (derivative (derivative P)).eval x + x * (derivative P).eval x =
      4 ^ s * P.eval x := by
  induction s with
  | zero => simp [towerPoly]
  | succ s ih =>
    obtain ⟨h₁, h₂⟩ := ih
    simp only [towerPoly, map_sub, derivative_one, sub_zero, derivative_C, zero_mul, zero_add,
      derivative_sq, derivative_mul, eval_mul, eval_C, eval_sub, eval_one, eval_pow,
      eval_add, pow_succ (4 : K) s]
    constructor
    · linear_combination 16 * (towerPoly K s).eval x ^ 2 * h₁
    · linear_combination 4 * h₁ + 4 * (towerPoly K s).eval x * h₂

/-- A zero first derivative occurs precisely above the two critical values,
away from the two endpoints. Its second derivative is always nonzero. -/
theorem tower_critical_points (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : K) :
    let P := towerPoly K s
    ((derivative P).eval x = 0 ↔ P.eval x ^ 2 = 1 ∧ x ^ 2 ≠ 1) ∧
    ((derivative P).eval x = 0 → (derivative (derivative P)).eval x ≠ 0) := by
  let P := towerPoly K s
  have h₄ : (4 : K) ^ s ≠ 0 := pow_ne_zero _ (by
    rw [show (4 : K) = 2 * 2 by ring]
    exact mul_ne_zero h₂ h₂)
  obtain ⟨hfirst, hsecond⟩ := tower_derivative_identities s x
  have necessary (hd : (derivative P).eval x = 0) :
      P.eval x ^ 2 = 1 ∧ x ^ 2 ≠ 1 ∧ (derivative (derivative P)).eval x ≠ 0 := by
    rw [hd, zero_pow (by decide : 2 ≠ 0), mul_zero] at hfirst
    have ht : P.eval x ^ 2 = 1 := sub_eq_zero.mp ((mul_eq_zero.mp hfirst.symm).resolve_left h₄)
    have hn : P.eval x ≠ 0 := by
      intro h
      simp [h] at ht
    rw [hd, mul_zero, add_zero] at hsecond
    have hnz := hsecond.symm ▸ mul_ne_zero h₄ hn
    exact ⟨ht, sub_ne_zero.mp (left_ne_zero_of_mul hnz), right_ne_zero_of_mul hnz⟩
  refine ⟨⟨fun hd => ⟨(necessary hd).1, (necessary hd).2.1⟩, ?_⟩,
    fun hd => (necessary hd).2.2⟩
  rintro ⟨ht, hx⟩
  rw [ht, sub_self, mul_zero] at hfirst
  exact (pow_eq_zero_iff (by decide : 2 ≠ 0)).mp
    ((mul_eq_zero.mp hfirst).resolve_left (sub_ne_zero.mpr hx))

/-- Exact multiplicity of any point in any fiber, in odd characteristic. -/
theorem tower_fiber_multiplicity [DecidableEq K] (h₂ : (2 : K) ≠ 0)
    (s : ℕ) (x t : K) (ht : towerValue s x = t) :
    (towerPoly K s - C t).rootMultiplicity x =
      if t ^ 2 = 1 ∧ x ^ 2 ≠ 1 then 2 else 1 := by
  have hne : towerPoly K s - C t ≠ 0 := by
    intro h
    have hd := degree_towerPoly h₂ s
    rw [sub_eq_zero.mp h, natDegree_C] at hd
    exact (by positivity : (0 : ℕ) < 2 ^ s).ne hd
  have hr : (towerPoly K s - C t).IsRoot x := by
    simp [IsRoot, eval_towerPoly, ht]
  have hp := (rootMultiplicity_pos hne).mpr hr
  obtain ⟨hcrit, hsecond⟩ := tower_critical_points h₂ s x
  rw [eval_towerPoly, ht] at hcrit
  have hgt := one_lt_rootMultiplicity_iff_isRoot (t := x) hne
  rw [and_iff_right hr, map_sub, derivative_C, sub_zero, IsRoot, hcrit] at hgt
  split
  · rename_i h
    have hl := hgt.mpr h
    have hu : ¬ 2 < (towerPoly K s - C t).rootMultiplicity x := by
      intro hbig
      have hz := isRoot_iterate_derivative_of_lt_rootMultiplicity hbig
      apply hsecond (hcrit.mpr h)
      simpa only [Function.iterate_succ_apply, Function.iterate_zero_apply, map_sub,
        derivative_C, sub_zero, IsRoot] using hz
    omega
  · rename_i h
    have hu := mt hgt.mp h
    omega

theorem factor_at_root (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : K)
    (ht : towerValue s x = 1) (hx : x ^ 2 ≠ 1) :
    ∃ h : K[X], towerPoly K s - 1 = (X - C x) ^ 2 * h ∧ h.eval x ≠ 0 := by
  classical
  let P := towerPoly K s - 1
  have hm : P.rootMultiplicity x = 2 := by
    simpa [P, hx] using tower_fiber_multiplicity h₂ s x 1 ht
  have hn : P ≠ 0 := by
    intro e
    rw [e, rootMultiplicity_zero] at hm
    contradiction
  refine ⟨_, ?_, eval_divByMonic_pow_rootMultiplicity_ne_zero x hn⟩
  exact (congrArg (fun n => (X - C x) ^ n * (P /ₘ (X - C x) ^ P.rootMultiplicity x))
    hm.symm).trans (pow_mul_divByMonic_rootMultiplicity_eq P x) |>.symm

end Tower

open MvPolynomial
abbrev Idx := Fin 4
abbrev Pol (K : Type*) [Field K] := MvPolynomial Idx K
variable {K : Type*} [Field K]

def translate (x : K) (i : Idx) : Polynomial K →ₐ[K] Pol K := Polynomial.aeval (C x + X i : Pol K)

theorem at_origin (x : K) (i : Idx) (h : Polynomial K) :
    constantCoeff (translate x i h) = h.eval x := by
  induction h using Polynomial.induction_on' with
  | add p q hp hq => simp [hp, hq]
  | monomial n a =>
    rw [← Polynomial.C_mul_X_pow_eq_monomial]
    simp [translate, Polynomial.aeval_C]

def membership (s : ℕ) (x : Idx → K) (i : Idx) : Pol K :=
  translate (x i) i (towerPoly K s - 1)

theorem translated_factor (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Idx → K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1) (i : Idx) :
    ∃ h : Pol K, membership s x i = X i ^ 2 * h ∧ constantCoeff h ≠ 0 := by
  obtain ⟨h, he, hn⟩ := factor_at_root h₂ s (x i) (ht i) (hx i)
  refine ⟨translate (x i) i h, ?_, by rwa [at_origin]⟩
  rw [membership, he]
  simp [translate, Polynomial.aeval_C, algebraMap_eq]

/-- Square-free coefficients of degrees zero through two. -/
abbrev PairIdx := {ij : Idx × Idx // ij.1 < ij.2}
abbrev Slot := Option Idx ⊕ PairIdx
abbrev Jet (K : Type*) := Slot → K

def sample (p : Pol K) : Jet K
  | .inl none => constantCoeff p
  | .inl (some i) => constantCoeff (pderiv i p)
  | .inr ⟨(i,j), _⟩ => constantCoeff (pderiv i (pderiv j p))

def jet : Pol K →ₗ[K] Jet K where
  toFun := sample
  map_add' p q := by
    funext t
    rcases t with (_ | i) | ⟨⟨i,j⟩, h⟩ <;> simp [sample]
  map_smul' a p := by
    funext t
    rcases t with (_ | i) | ⟨⟨i,j⟩, h⟩ <;>
      simp [sample, smul_eq_C_mul]

def basisPoly (K : Type*) [Field K] : Slot → Pol K
  | .inl none => 1
  | .inl (some i) => X i
  | .inr ⟨(i,j), _⟩ => X i * X j

theorem jet_basis (t u : Slot) :
    jet (basisPoly K t) u = if t = u then 1 else 0 := by
  rcases t with (_ | i) | ⟨⟨i,j⟩, hij⟩ <;>
    rcases u with (_ | k) | ⟨⟨k,l⟩, hkl⟩ <;>
    simp [jet, sample, basisPoly, Pi.single_apply, smul_eq_mul,
      Subtype.ext_iff, Prod.mk.injEq] <;>
    split_ifs <;> simp_all [Pi.single_apply]
  exact (lt_trans hkl hij).ne'

theorem jet_surjective : Function.Surjective (jet (K := K)) := by
  intro v
  refine ⟨∑ t, v t • basisPoly K t, ?_⟩
  funext u
  rw [map_sum, Finset.sum_apply, Finset.sum_eq_single u]
  · simp [jet_basis]
  · intro b _ hb
    simp [jet_basis, hb]
  · simp

theorem jet_dim : Module.finrank K (Jet K) = 11 := by
  rw [Module.finrank_fintype_fun_eq_card]
  decide

/-- Only the constant and four linear coefficients of a multiplier matter. -/
abbrev Low (K : Type*) := K × (Idx → K)
def low (p : Pol K) : Low K := (constantCoeff p, fun i => constantCoeff (pderiv i p))

def actionValue (g : Pol K) (v : Low K) : Jet K
  | .inl none => 0
  | .inl (some i) => constantCoeff (pderiv i g) * v.1
  | .inr ⟨(i,j), _⟩ =>
      constantCoeff (pderiv i (pderiv j g)) * v.1 +
      constantCoeff (pderiv j g) * v.2 i + constantCoeff (pderiv i g) * v.2 j

def action (g : Pol K) : Low K →ₗ[K] Jet K where
  toFun := actionValue g
  map_add' a b := by
    funext t
    rcases t with (_ | i) | ⟨⟨i,j⟩, h⟩ <;> simp [actionValue] <;> ring
  map_smul' a b := by
    funext t
    rcases t with (_ | i) | ⟨⟨i,j⟩, h⟩ <;> simp [actionValue] <;> ring

theorem jet_mul (g q : Pol K) (hg : constantCoeff g = 0) :
    jet (g * q) = action g (low q) := by
  funext t
  rcases t with (_ | i) | ⟨⟨i,j⟩, h⟩ <;>
    simp [jet, sample, action, actionValue, low, hg, smul_eq_mul] <;> ring

theorem jet_square (i : Idx) (p : Pol K) : jet (X i ^ 2 * p) = 0 := by
  funext t
  rcases t with (_ | k) | ⟨⟨k,l⟩, hkl⟩ <;>
    simp [jet, sample, sq, smul_eq_mul, Pi.single_apply] <;>
    split_ifs <;> simp_all

/-- The third power of the maximal ideal is invisible to this projection. -/
theorem jet_cube (v p : Pol K) (hv : constantCoeff v = 0) : jet (v ^ 3 * p) = 0 := by
  rw [show v ^ 3 * p = v * (v * (v * p)) by ring, jet_mul _ _ hv]
  have h : low (v * (v * p)) = 0 := by
    ext <;> simp [low, hv, smul_eq_mul]
  rw [h, map_zero]

theorem invert_jet (s p : Pol K) (hs : constantCoeff s ≠ 0) :
    ∃ b : Pol K, jet (b * (s * p)) = jet p := by
  let a : Pol K := C (constantCoeff s)⁻¹
  let v := 1 - a * s
  have hv : constantCoeff v = 0 := by simp [v, a, hs]
  refine ⟨(1 + v + v ^ 2) * a, ?_⟩
  rw [show (1 + v + v ^ 2) * a * (s * p) = p - v ^ 3 * p by unfold v; ring,
    map_sub, jet_cube v p hv, sub_zero]

abbrev Target (g : Pol K) := Jet K ⧸ LinearMap.range (action g)

theorem target_bound (g : Pol K) : 6 ≤ Module.finrank K (Target g) := by
  have hr := LinearMap.finrank_range_le (action g)
  have ht := (LinearMap.range (action g)).finrank_quotient_add_finrank
  rw [jet_dim] at ht
  have h : Module.finrank K (Low K) = 5 := by
    simp [Low, Module.finrank_prod, Module.finrank_fintype_fun_eq_card, Idx]
  rw [h] at hr
  unfold Target
  omega

def denoms (K : Type*) [Field K] : Submonoid (Pol K) where
  carrier := {p | constantCoeff p ≠ 0}
  one_mem' := by simp
  mul_mem' := by
    intro a b ha hb
    change constantCoeff (a * b) ≠ 0
    rw [map_mul]
    exact mul_ne_zero ha hb

abbrev AtPoint (K : Type*) [Field K] := Localization (denoms K)

def equations (m : Idx → Pol K) (g : Pol K) : Ideal (Pol K) :=
  Ideal.span (insert g (Set.range m))

def localIdeal (m : Idx → Pol K) (g : Pol K) : Ideal (AtPoint K) :=
  (equations m g).map (algebraMap (Pol K) (AtPoint K))

abbrev LocalQuot (m : Idx → Pol K) (g : Pol K) := AtPoint K ⧸ localIdeal m g

def toLocal (m : Idx → Pol K) (g : Pol K) : Pol K →ₗ[K] LocalQuot m g :=
  (IsScalarTower.toAlgHom K (Pol K) (LocalQuot m g)).toLinearMap

def squares (K : Type*) [Field K] (i : Idx) : Pol K := X i ^ 2

theorem local_squares (m : Idx → Pol K) (g : Pol K)
    (hm : ∀ i, ∃ h : Pol K, m i = X i ^ 2 * h ∧ constantCoeff h ≠ 0) :
    localIdeal m g = localIdeal (squares K) g := by
  let f := algebraMap (Pol K) (AtPoint K)
  have gen (a : Idx → Pol K) (i : Idx) : f (a i) ∈ localIdeal a g :=
    Ideal.mem_map_of_mem f (Ideal.subset_span (Set.mem_insert_of_mem _ (Set.mem_range_self i)))
  have coup (a : Idx → Pol K) : f g ∈ localIdeal a g :=
    Ideal.mem_map_of_mem f (Ideal.subset_span (Set.mem_insert g _))
  apply le_antisymm <;> apply Ideal.map_le_iff_le_comap.mpr <;> apply Ideal.span_le.mpr
  · rintro p (rfl | ⟨i, rfl⟩)
    · exact coup _
    obtain ⟨h, he, _⟩ := hm i
    change f (m i) ∈ localIdeal (squares K) g
    rw [he, map_mul, mul_comm]
    exact Ideal.mul_mem_left _ _ (gen (squares K) i)
  · rintro p (rfl | ⟨i, rfl⟩)
    · exact coup _
    obtain ⟨h, he, hn⟩ := hm i
    have hu : IsUnit (f h) := IsLocalization.map_units (AtPoint K) (⟨h, hn⟩ : denoms K)
    have hp := gen m i
    rw [he, map_mul, mul_comm] at hp
    exact (Ideal.unit_mul_mem_iff_mem _ hu).mp hp

theorem jet_equations (g : Pol K) (hg : constantCoeff g = 0) (p : Pol K)
    (hp : p ∈ equations (squares K) g) (b : Pol K) :
    jet (b * p) ∈ LinearMap.range (action g) := by
  induction hp using Submodule.span_induction generalizing b with
  | mem x h =>
    rcases h with rfl | ⟨i, rfl⟩
    · rw [mul_comm, jet_mul _ _ hg]
      exact LinearMap.mem_range_self _ _
    · rw [mul_comm, squares, jet_square]
      exact Submodule.zero_mem _
  | zero => simp
  | add x y _ _ hx hy =>
    rw [mul_add, map_add]
    exact Submodule.add_mem _ (hx _) (hy _)
  | smul a x _ hx =>
    rw [smul_eq_mul, ← mul_assoc]
    exact hx _

def projection (g : Pol K) : Pol K →ₗ[K] Target g :=
  (LinearMap.range (action g)).mkQ.comp jet

theorem local_kernel (g : Pol K) (hg : constantCoeff g = 0) :
    LinearMap.ker (toLocal (squares K) g) ≤ LinearMap.ker (projection g) := by
  intro p hp
  change Ideal.Quotient.mk (localIdeal (squares K) g)
    (algebraMap (Pol K) (AtPoint K) p) = 0 at hp
  have hi := Ideal.Quotient.eq_zero_iff_mem.mp hp
  obtain ⟨s, hs, hsp⟩ :=
    (IsLocalization.algebraMap_mem_map_algebraMap_iff (denoms K) (AtPoint K)
      (equations (squares K) g) p).mp hi
  obtain ⟨b, hb⟩ := invert_jet s p hs
  apply (Submodule.Quotient.mk_eq_zero (LinearMap.range (action g))).mpr
  rw [← hb]
  exact jet_equations g hg _ hsp b

/-- Factor a surjection through any linear map whose kernel it kills. -/
theorem descend {V W U : Type*} [AddCommGroup V] [Module K V]
    [AddCommGroup W] [Module K W] [AddCommGroup U] [Module K U]
    (f : V →ₗ[K] W) (q : V →ₗ[K] U) (hq : Function.Surjective q)
    (h : LinearMap.ker f ≤ LinearMap.ker q) :
    ∃ F : W →ₗ[K] U, Function.Surjective F ∧ F.comp f = q := by
  let a := (LinearMap.ker f).liftQ q h
  let b := a.comp f.quotKerEquivRange.symm.toLinearMap
  obtain ⟨F, hF⟩ := b.exists_extend
  have hc : F.comp f = q := by
    ext x
    change (F.comp (LinearMap.range f).subtype) (f.rangeRestrict x) = q x
    rw [hF]
    change a (f.quotKerEquivRange.symm (f.quotKerEquivRange (Submodule.Quotient.mk x))) = q x
    rw [LinearEquiv.symm_apply_apply]
    rfl
  refine ⟨F, ?_, hc⟩
  intro y
  obtain ⟨x, rfl⟩ := hq y
  exact ⟨f x, DFunLike.congr_fun hc x⟩

theorem square_surjection (g : Pol K) (hg : constantCoeff g = 0) :
    ∃ F : LocalQuot (squares K) g →ₗ[K] Target g,
      Function.Surjective F ∧ F.comp (toLocal (squares K) g) = projection g :=
  descend _ _ ((Submodule.mkQ_surjective _).comp jet_surjective) (local_kernel g hg)

theorem square_rank (g : Pol K) (hg : constantCoeff g = 0) :
    6 ≤ Module.rank K (LocalQuot (squares K) g) := by
  obtain ⟨F, hf, _⟩ := square_surjection g hg
  apply le_trans _ (LinearMap.rank_le_of_surjective F hf)
  rw [← Module.finrank_eq_rank]
  exact_mod_cast target_bound g

/-- At a point on the four non-endpoint fibers, every single vanishing
coupling leaves a local algebra of dimension at least six. -/
theorem chebyshev_local_rank (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Idx → K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
    (g : Pol K) (hg : constantCoeff g = 0) :
    6 ≤ Module.rank K (LocalQuot (membership s x) g) := by
  unfold LocalQuot
  rw [local_squares _ g (translated_factor h₂ s x ht hx)]
  exact square_rank g hg

local instance : Fact (Nat.Prime 7) := ⟨by decide⟩

def point7 : Idx → ZMod 7 := ![0, 2, 5, 0]
def coupling7 : Pol (ZMod 7) := X 0 + X 1 + X 2 + X 3 + X 0 * X 1

theorem example7 :
    6 ≤ Module.rank (ZMod 7) (LocalQuot (membership 3 point7) coupling7) := by
  apply chebyshev_local_rank (K := ZMod 7) (by decide)
  · intro i
    fin_cases i <;> decide
  · intro i
    fin_cases i <;> decide
  · simp [coupling7]

#print axioms eval_towerPoly
#print axioms degree_towerPoly
#print axioms tower_derivative_identities
#print axioms tower_critical_points
#print axioms tower_fiber_multiplicity
#print axioms factor_at_root
#print axioms at_origin
#print axioms translated_factor
#print axioms jet_basis
#print axioms jet_surjective
#print axioms jet_dim
#print axioms jet_mul
#print axioms jet_square
#print axioms jet_cube
#print axioms invert_jet
#print axioms target_bound
#print axioms local_squares
#print axioms jet_equations
#print axioms local_kernel
#print axioms descend
#print axioms square_surjection
#print axioms square_rank
#print axioms chebyshev_local_rank
#print axioms example7

end ChebyshevLocal
