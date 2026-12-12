import ECDLP.L49_Dil
import Mathlib.FieldTheory.RatFunc.AsPolynomial

/-!
Checked interfaces for the two corrected coverage statements:

* the coverage skeleton needs only the forward Semaev implication for actual
  ground-field points; the converse is used separately to prove tuple
  nondegeneracy after adjoining chosen square roots;
* constant torsion is needed only through algebraicity of the x-coordinate,
  which contradicts an x-coordinate `s*t` with `s` transcendental and
  nonzero constant `t`.

The external Semaev theorem and the algebro-geometric constant-torsion theorem
are deliberately exposed as hypotheses rather than asserted here.
-/

namespace KaarelsonSemaevTorsionRepairBridge

open Finset Polynomial ECDLP.L40 ECDLP.L43 ECDLP.L46

section SemaevForward

variable {K : Type*} [Field K] [Fintype K] [DecidableEq K]

/-- Correct forward statement: actual `K`-rational affine points summing to
zero force vanishing. No ground-field converse is present. -/
def ForwardVanishing (m : ℕ) (T : Finset K)
    (f : (Fin (2 * m) → K) → MvPolynomial (Fin 2) K) : Prop :=
  ∀ A B : K, disc A B ≠ 0 → ∀ P : Fin (2 * m) → (shortW A B).Point,
    (∀ i, P i ≠ 0 ∧ xco _ (P i) ∈ T) → ∑ i, P i = 0 →
      MvPolynomial.eval ![A, B] (f (fun i => xco _ (P i))) = 0

/-- The distinct nondegeneracy input proved using the converse only after
passing to the radical splitting field. -/
def TupleNondeg (m : ℕ) (T : Finset K)
    (f : (Fin (2 * m) → K) → MvPolynomial (Fin 2) K) : Prop :=
  ∀ t, (∀ i, t i ∈ T) → ¬ TrivL (List.ofFn t) → f t ≠ 0

/-- The existing coverage hypothesis is assembled from degree, corrected
forward vanishing, and the separately established radical-field
nondegeneracy. Thus the false ground-field converse is not consumed by the
checked coverage chain. -/
theorem semaevNondeg_of_corrected_parts
    (m D : ℕ) (T : Finset K)
    (f : (Fin (2 * m) → K) → MvPolynomial (Fin 2) K)
    (hdeg : ∀ t, (f t).totalDegree ≤ D)
    (hforward : ForwardVanishing m T f)
    (hnondeg : TupleNondeg m T f) :
    SemaevNondeg m T D := by
  exact ⟨f, hdeg, hforward, hnondeg⟩

end SemaevForward

section DilationRootCount

variable {K : Type*} [Field K] [Fintype K] [DecidableEq K]

/-- The exact polynomial witness promised by corrected Semaev converse plus
nondegeneracy: every bad dilation maps to a root of a nonzero polynomial of
degree at most `D'`. -/
def DilationPolynomialWitness
    (A B : K) (m : ℕ) (T : Finset K) (D' : ℕ) : Prop :=
  ∀ t : Fin (2 * m) → K, (∀ i, t i ∈ T) → ¬ TrivL (List.ofFn t) →
    ∃ g : K[X], g ≠ 0 ∧ g.natDegree ≤ D' ∧
      ∀ u : Kˣ,
        (∃ P : Fin (2 * m) → (ECDLP.L49.Eu A B u).Point,
          (∀ i, P i ≠ 0 ∧ xco _ (P i) = t i) ∧ ∑ i, P i = 0) →
        g.IsRoot (((u : K)⁻¹) ^ 2)

/-- The inverse-square map on field units has fibres of cardinality at most
two. This removes the final elementary hypothesis from the root-count
wrapper. -/
theorem invSquare_fiber_card_le_two (s : K) :
    ((univ : Finset Kˣ).filter
      (fun u : Kˣ ↦ (((u : K)⁻¹) ^ 2) = s)).card ≤ 2 := by
  let U : Finset Kˣ := (univ : Finset Kˣ).filter
    (fun u : Kˣ ↦ (((u : K)⁻¹) ^ 2) = s)
  let p : K[X] := X ^ 2 - C s⁻¹
  have hp : p ≠ 0 :=
    (Polynomial.monic_X_pow_sub_C s⁻¹ (by decide : 2 ≠ 0)).ne_zero
  have hmaps : (↑U : Set Kˣ).MapsTo (fun u : Kˣ ↦ (u : K))
      ↑p.roots.toFinset := by
    intro u hu
    have hueq : (((u : K)⁻¹) ^ 2) = s := by
      simpa [U] using hu
    have hsq : (u : K) ^ 2 = s⁻¹ := by
      calc
        (u : K) ^ 2 = ((((u : K)⁻¹) ^ 2)⁻¹) := by simp
        _ = s⁻¹ := congrArg Inv.inv hueq
    change (u : K) ∈ p.roots.toFinset
    rw [Multiset.mem_toFinset, Polynomial.mem_roots hp]
    simpa [p, hsq]
  have hinj : Set.InjOn (fun u : Kˣ ↦ (u : K)) ↑U := by
    intro u _ v _ huv
    exact Units.ext huv
  change U.card ≤ 2
  calc
    U.card ≤ p.roots.toFinset.card :=
      Finset.card_le_card_of_injOn _ hmaps hinj
    _ ≤ p.roots.card := Multiset.toFinset_card_le _
    _ ≤ p.natDegree := Polynomial.card_roots' p
    _ = 2 := by simp [p]

/-- Root counting turns the corrected polynomial witness into the exact
`DilationNondeg` consumed by the coverage theorem. `hfiber` is the elementary
two-to-one property of `u ↦ u⁻²`; all geometric content is in `hpoly`. -/
theorem dilationNondeg_of_polynomial_witness
    (A B : K) (m : ℕ) (T : Finset K) (D' : ℕ)
    (hpoly : DilationPolynomialWitness A B m T D')
    (hfiber : ∀ s : K,
      ((univ : Finset Kˣ).filter
        (fun u : Kˣ ↦ (((u : K)⁻¹) ^ 2) = s)).card ≤ 2) :
    ECDLP.L49.DilationNondeg A B m T D' := by
  intro t ht htr
  rcases hpoly t ht htr with ⟨g, hg, hdeg, hbad⟩
  let S : Finset Kˣ := univ.filter (fun u : Kˣ ↦
    ∃ P : Fin (2 * m) → (ECDLP.L49.Eu A B u).Point,
      (∀ i, P i ≠ 0 ∧ xco _ (P i) = t i) ∧ ∑ i, P i = 0)
  let R : Finset K := g.roots.toFinset
  have hmaps : (↑S : Set Kˣ).MapsTo
      (fun u : Kˣ ↦ (((u : K)⁻¹) ^ 2)) ↑R := by
    intro u hu
    have hu' : ∃ P : Fin (2 * m) → (ECDLP.L49.Eu A B u).Point,
        (∀ i, P i ≠ 0 ∧ xco _ (P i) = t i) ∧ ∑ i, P i = 0 := by
      simpa [S] using hu
    have hr := hbad u hu'
    simpa [R, Polynomial.mem_roots hg] using hr
  change S.card ≤ 2 * D'
  rw [Finset.card_eq_sum_card_fiberwise hmaps]
  calc
    (∑ s ∈ R, (S.filter
      (fun u : Kˣ ↦ (((u : K)⁻¹) ^ 2) = s)).card) ≤
        ∑ _s ∈ R, 2 := by
      apply Finset.sum_le_sum
      intro s hs
      refine (Finset.card_le_card ?_).trans (hfiber s)
      intro u hu
      simp only [Finset.mem_filter, Finset.mem_univ, true_and] at hu ⊢
      exact hu.2
    _ = R.card * 2 := by simp
    _ ≤ D' * 2 := by
      apply Nat.mul_le_mul_right 2
      exact (Multiset.toFinset_card_le g.roots).trans
        ((Polynomial.card_roots' g).trans hdeg)
    _ = 2 * D' := by omega

/-- Fully elementary wrapper: a corrected nonzero dilation-polynomial witness
alone implies the coverage development's `DilationNondeg`. -/
theorem dilationNondeg_of_polynomial_witness'
    (A B : K) (m : ℕ) (T : Finset K) (D' : ℕ)
    (hpoly : DilationPolynomialWitness A B m T D') :
    ECDLP.L49.DilationNondeg A B m T D' :=
  dilationNondeg_of_polynomial_witness A B m T D' hpoly
    invSquare_fiber_card_le_two

end DilationRootCount

section RadicalField

variable {K L Ω ι : Type*}
variable [Field K] [Field L] [Field Ω]
variable [Algebra K L] [Algebra L Ω] [Algebra K Ω]
variable [IsScalarTower K L Ω]

/-- Once one square root has been adjoined, every other root of the same
quadratic is its image or its negative. In particular it is already in the
image of the radical field; no full algebraic closure is needed. -/
theorem square_root_in_radical_range
    (a : K) (y : L) (z : Ω)
    (hy : y ^ 2 = algebraMap K L a)
    (hz : z ^ 2 = algebraMap K Ω a) :
    ∃ w : L, algebraMap L Ω w = z := by
  have hsq : (algebraMap L Ω y) ^ 2 = z ^ 2 := by
    calc
      (algebraMap L Ω y) ^ 2 = algebraMap L Ω (y ^ 2) := by rw [map_pow]
      _ = algebraMap L Ω (algebraMap K L a) := by rw [hy]
      _ = algebraMap K Ω a := (IsScalarTower.algebraMap_apply K L Ω a).symm
      _ = z ^ 2 := hz.symm
  rcases eq_or_eq_neg_of_sq_eq_sq (algebraMap L Ω y) z hsq with h | h
  · exact ⟨y, h⟩
  · exact ⟨-y, by rw [map_neg, h, neg_neg]⟩

/-- Tuple form used in the repaired Semaev converse: adjoining one chosen
square root for each radicand contains every possible sign choice returned by
the algebraic-closure statement. -/
theorem all_square_roots_in_radical_range
    (a : ι → K) (y : ι → L) (z : ι → Ω)
    (hy : ∀ i, y i ^ 2 = algebraMap K L (a i))
    (hz : ∀ i, z i ^ 2 = algebraMap K Ω (a i)) :
    ∀ i, ∃ w : L, algebraMap L Ω w = z i := by
  intro i
  exact square_root_in_radical_range (a i) (y i) (z i) (hy i) (hz i)

end RadicalField

section ConstantTorsion

variable {k F P : Type*} [Field k] [Field F] [Algebra k F]

/-- Multiplying a transcendental function by a nonzero ground-field constant
remains transcendental. This is the exact contradiction needed from the
repaired constant-field conclusion. -/
theorem transcendental_mul_algebraMap
    (s : F) (t : k) (hs : Transcendental k s) (ht : t ≠ 0) :
    Transcendental k (s * algebraMap k F t) := by
  intro hst
  have htalg : IsAlgebraic k (algebraMap k F t) :=
    isIntegral_algebraMap.isAlgebraic
  have hcancel : IsAlgebraic k
      ((s * algebraMap k F t) * (algebraMap k F t)⁻¹) :=
    hst.mul htalg.inv
  apply hs
  simpa [ht] using hcancel

/-- Exact external content of the repaired constant-torsion theorem, stripped
of the false claim that the point must be `k`-rational. -/
def TorsionCoordinatesAlgebraic
    (Torsion : P → Prop) (xcoord : P → F) : Prop :=
  ∀ Q, Torsion Q → IsAlgebraic k (xcoord Q)

/-- Algebraicity, rather than `k`-rationality, is sufficient to rule out the
selected point with transcendental x-coordinate `s*t`. -/
theorem not_torsion_of_xcoord_transcendental_mul
    (Torsion : P → Prop) (xcoord : P → F)
    (hconst : TorsionCoordinatesAlgebraic (k := k) Torsion xcoord)
    (Q : P) (s : F) (t : k)
    (hs : Transcendental k s) (ht : t ≠ 0)
    (hx : xcoord Q = s * algebraMap k F t) :
    ¬ Torsion Q := by
  intro htor
  have halg := hconst Q htor
  rw [hx] at halg
  exact (transcendental_mul_algebraMap (k := k) s t hs ht) halg

end ConstantTorsion

end KaarelsonSemaevTorsionRepairBridge

#print axioms KaarelsonSemaevTorsionRepairBridge.semaevNondeg_of_corrected_parts
#print axioms KaarelsonSemaevTorsionRepairBridge.dilationNondeg_of_polynomial_witness
#print axioms KaarelsonSemaevTorsionRepairBridge.invSquare_fiber_card_le_two
#print axioms KaarelsonSemaevTorsionRepairBridge.dilationNondeg_of_polynomial_witness'
#print axioms KaarelsonSemaevTorsionRepairBridge.square_root_in_radical_range
#print axioms KaarelsonSemaevTorsionRepairBridge.all_square_roots_in_radical_range
#print axioms KaarelsonSemaevTorsionRepairBridge.transcendental_mul_algebraMap
#print axioms KaarelsonSemaevTorsionRepairBridge.not_torsion_of_xcoord_transcendental_mul
