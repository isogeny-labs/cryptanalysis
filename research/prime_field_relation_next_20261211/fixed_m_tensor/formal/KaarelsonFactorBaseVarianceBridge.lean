import ECDLP.L49_Main

/-!
Exact reduction of Kaarelson's `FactorBaseVar` hypothesis to a finite-field
quadratic-character second moment.  This removes the elliptic-curve point-count
interface from the remaining Weil-bound obligation.
-/

namespace KaarelsonFactorBaseVarianceBridge

open Finset ECDLP.L43 ECDLP.L49

variable {K : Type*} [Field K] [Fintype K] [DecidableEq K]

/-- The character-sum deviation of the factor base on the `u`-dilated model. -/
noncomputable def charDeviation (A B : K) (T : Finset K) (u : Kˣ) : ℤ :=
  ∑ x ∈ T, quadraticChar K
    (x ^ 3 + (u : K) ^ 4 * A * x + (u : K) ^ 6 * B)

/-- The exact analytic statement left after converting factor-base cardinality
to quadratic characters. -/
def CharacterVariance (A B : K) (T : Finset K) (c : ℝ) : Prop :=
  ∑ u : Kˣ, ((charDeviation A B T u : ℤ) : ℝ) ^ 2
    ≤ c * T.card * Fintype.card Kˣ

/-- Correlation attached to a pair of interval abscissas.  Weil's bound is
applied to these terms after the substitution `s=u⁻²`. -/
noncomputable def pairCorrelation (A B : K) (x x' : K) : ℤ :=
  ∑ u : Kˣ,
    quadraticChar K (x ^ 3 + (u : K) ^ 4 * A * x + (u : K) ^ 6 * B) *
    quadraticChar K (x' ^ 3 + (u : K) ^ 4 * A * x' + (u : K) ^ 6 * B)

/-- Pure finite-sum algebra: the integer second moment is exactly the sum of
the pair correlations. -/
theorem sum_charDeviation_sq_eq_pairCorrelation
    (A B : K) (T : Finset K) :
    ∑ u : Kˣ, (charDeviation A B T u) ^ 2 =
      ∑ x ∈ T, ∑ x' ∈ T, pairCorrelation A B x x' := by
  simp only [charDeviation, pairCorrelation, sq, Finset.sum_mul_sum]
  rw [Finset.sum_comm]
  apply Finset.sum_congr rfl
  intro x _
  rw [Finset.sum_comm]

/-- For every dilation, factor-base cardinality minus interval size is exactly
the corresponding quadratic-character sum. -/
theorem fb_deviation_eq_charDeviation
    (hK : ringChar K ≠ 2) (A B : K) (hd : disc A B ≠ 0)
    (T : Finset K) (u : Kˣ) :
    ((fb ((u : K) ^ 4 * A) ((u : K) ^ 6 * B) T).card : ℤ) - T.card =
      charDeviation A B T u := by
  rw [card_fb hK _ _ (disc_dil_ne A B u hd)]
  simp only [fsize, charDeviation, sum_add_distrib]
  simp

/-- `FactorBaseVar` is not an additional geometric assumption: under
nonsingularity it is equivalent to the explicit character-sum variance. -/
theorem factorBaseVar_iff_characterVariance
    (hK : ringChar K ≠ 2) (A B : K) (hd : disc A B ≠ 0)
    (T : Finset K) (c : ℝ) :
    FactorBaseVar A B T c ↔ CharacterVariance A B T c := by
  unfold FactorBaseVar CharacterVariance
  have hsum :
      ∑ u : Kˣ,
          (((fb ((u : K) ^ 4 * A) ((u : K) ^ 6 * B) T).card : ℝ) - T.card) ^ 2 =
        ∑ u : Kˣ, ((charDeviation A B T u : ℤ) : ℝ) ^ 2 := by
    apply Finset.sum_congr rfl
    intro u _
    have h := fb_deviation_eq_charDeviation hK A B hd T u
    have hr :
        ((fb ((u : K) ^ 4 * A) ((u : K) ^ 6 * B) T).card : ℝ) - T.card =
          ((charDeviation A B T u : ℤ) : ℝ) := by
      exact_mod_cast h
    rw [hr]
  rw [hsum]

/-- The remaining analytic obligation can equivalently be stated as one bound
on the sum of pair correlations.  All elliptic-curve geometry and all
second-moment expansion have been eliminated at this interface. -/
theorem characterVariance_iff_pairCorrelationBound
    (A B : K) (T : Finset K) (c : ℝ) :
    CharacterVariance A B T c ↔
      ((↑(∑ x ∈ T, ∑ x' ∈ T, pairCorrelation A B x x') : ℝ) ≤
        c * T.card * Fintype.card Kˣ) := by
  unfold CharacterVariance
  have hcast :
      ∑ u : Kˣ, ((charDeviation A B T u : ℤ) : ℝ) ^ 2 =
        (↑(∑ u : Kˣ, (charDeviation A B T u) ^ 2 : ℤ) : ℝ) := by
    push_cast
    rfl
  rw [hcast, sum_charDeviation_sq_eq_pairCorrelation]

/-! ## Concrete diagonal / exceptional / ordinary charging

This is the exact interface between the ordered-pair correlation above and
the exceptional-orientation analysis.  The only nontrivial analytic input in
the final theorem is the pointwise `hWeil` hypothesis on `ordinaryPairs`.
-/

def diagonalPairs (T : Finset K) : Finset (K × K) :=
  (T.product T).filter (fun z ↦ z.1 = z.2)

def ordinaryPairs (T : Finset K) (E : Finset (K × K)) : Finset (K × K) :=
  (T.product T).filter (fun z ↦ z.1 ≠ z.2 ∧ z ∉ E)

theorem product_eq_diagonal_union_exceptional_union_ordinary
    (T : Finset K) (E : Finset (K × K))
    (hE : E ⊆ T.product T) (_hEoff : ∀ z ∈ E, z.1 ≠ z.2) :
    T.product T = diagonalPairs T ∪ (E ∪ ordinaryPairs T E) := by
  ext z
  simp only [diagonalPairs, ordinaryPairs, mem_union, mem_filter]
  constructor
  · intro hz
    by_cases hd : z.1 = z.2
    · exact Or.inl ⟨hz, hd⟩
    · by_cases he : z ∈ E
      · exact Or.inr (Or.inl he)
      · exact Or.inr (Or.inr ⟨hz, hd, he⟩)
  · rintro (⟨hz, -⟩ | he | ⟨hz, -⟩)
    · exact hz
    · exact hE he
    · exact hz

theorem disjoint_diagonal_exceptional
    (T : Finset K) (E : Finset (K × K))
    (hEoff : ∀ z ∈ E, z.1 ≠ z.2) :
    Disjoint (diagonalPairs T) E := by
  rw [Finset.disjoint_left]
  intro z hzD hzE
  exact (hEoff z hzE) (Finset.mem_filter.mp hzD).2

theorem disjoint_exceptional_ordinary
    (T : Finset K) (E : Finset (K × K)) :
    Disjoint E (ordinaryPairs T E) := by
  rw [Finset.disjoint_left]
  intro z hzE hzO
  exact (Finset.mem_filter.mp hzO).2.2 hzE

theorem disjoint_diagonal_ordinary
    (T : Finset K) (E : Finset (K × K)) :
    Disjoint (diagonalPairs T) (ordinaryPairs T E) := by
  rw [Finset.disjoint_left]
  intro z hzD hzO
  exact (Finset.mem_filter.mp hzO).2.1 (Finset.mem_filter.mp hzD).2

theorem diagonalPairs_eq_image (T : Finset K) :
    diagonalPairs T = T.image (fun x ↦ (x, x)) := by
  ext z
  rw [diagonalPairs, mem_filter, mem_image]
  constructor
  · rintro ⟨hz, heq⟩
    have hz' := Finset.mem_product.mp hz
    refine ⟨z.1, hz'.1, ?_⟩
    apply Prod.ext
    · rfl
    · exact heq
  · rintro ⟨x, hx, hxz⟩
    subst z
    exact ⟨Finset.mem_product.mpr ⟨hx, hx⟩, rfl⟩

theorem card_diagonalPairs (T : Finset K) :
    (diagonalPairs T).card = T.card := by
  rw [diagonalPairs_eq_image]
  exact Finset.card_image_iff.mpr fun a _ b _ h ↦ by
    exact congrArg Prod.fst h

theorem card_ordinaryPairs_le_square (T : Finset K) (E : Finset (K × K)) :
    (ordinaryPairs T E).card ≤ T.card * T.card := by
  calc
    (ordinaryPairs T E).card ≤ (T.product T).card :=
      Finset.card_le_card (Finset.filter_subset _ _)
    _ = T.card * T.card := Finset.card_product T T

/-- The nested ordered-pair sum in `FactorBaseVar` is exactly the sum of the
diagonal, supplied exceptional, and ordinary Weil regions. -/
theorem sum_pairCorrelation_eq_three_charges
    (A B : K) (T : Finset K) (E : Finset (K × K))
    (hE : E ⊆ T.product T) (hEoff : ∀ z ∈ E, z.1 ≠ z.2) :
    ∑ x ∈ T, ∑ x' ∈ T, pairCorrelation A B x x' =
      (∑ z ∈ diagonalPairs T, pairCorrelation A B z.1 z.2) +
      (∑ z ∈ E, pairCorrelation A B z.1 z.2) +
      ∑ z ∈ ordinaryPairs T E, pairCorrelation A B z.1 z.2 := by
  have hprod :
      (∑ x ∈ T, ∑ x' ∈ T, pairCorrelation A B x x') =
        ∑ z ∈ T.product T, pairCorrelation A B z.1 z.2 :=
    (Finset.sum_product T T
      (fun z : K × K ↦ pairCorrelation A B z.1 z.2)).symm
  have hD : Disjoint (diagonalPairs T) (E ∪ ordinaryPairs T E) :=
    Finset.disjoint_union_right.mpr
      ⟨disjoint_diagonal_exceptional T E hEoff,
        disjoint_diagonal_ordinary T E⟩
  rw [hprod, product_eq_diagonal_union_exceptional_union_ordinary T E hE hEoff,
    sum_union hD, sum_union (disjoint_exceptional_ordinary T E)]
  abel

lemma quadraticChar_mul_le_one (a b : K) :
    quadraticChar K a * quadraticChar K b ≤ 1 := by
  by_cases ha : a = 0
  · simp [ha, quadraticChar_zero]
  by_cases hb : b = 0
  · simp [hb, quadraticChar_zero]
  rcases quadraticChar_dichotomy ha with ha1 | ha1 <;>
    rcases quadraticChar_dichotomy hb with hb1 | hb1 <;>
    rw [ha1, hb1] <;> norm_num

/-- Trivial bound used for diagonal and exceptional pairs. -/
theorem pairCorrelation_le_card_units (A B x x' : K) :
    pairCorrelation A B x x' ≤ Fintype.card Kˣ := by
  unfold pairCorrelation
  calc
    (∑ u : Kˣ,
        quadraticChar K (x ^ 3 + (u : K) ^ 4 * A * x + (u : K) ^ 6 * B) *
        quadraticChar K (x' ^ 3 + (u : K) ^ 4 * A * x' + (u : K) ^ 6 * B))
        ≤ ∑ _u : Kˣ, (1 : ℤ) := by
          exact Finset.sum_le_sum fun u _ ↦ quadraticChar_mul_le_one _ _
    _ = Fintype.card Kˣ := by simp

/-- Exact concrete reduction: after the trivial diagonal and exceptional
charges, only `hWeil` contains finite-field analytic content. -/
theorem sum_pairCorrelation_le_of_ordinary_weil
    (A B : K) (T : Finset K) (E : Finset (K × K)) (W : ℤ)
    (hE : E ⊆ T.product T) (hEoff : ∀ z ∈ E, z.1 ≠ z.2)
    (hWeil : ∀ z ∈ ordinaryPairs T E,
      pairCorrelation A B z.1 z.2 ≤ W) :
    ∑ x ∈ T, ∑ x' ∈ T, pairCorrelation A B x x' ≤
      ((diagonalPairs T).card : ℤ) * Fintype.card Kˣ +
      (E.card : ℤ) * Fintype.card Kˣ +
      ((ordinaryPairs T E).card : ℤ) * W := by
  rw [sum_pairCorrelation_eq_three_charges A B T E hE hEoff]
  have hd : (∑ z ∈ diagonalPairs T, pairCorrelation A B z.1 z.2) ≤
      ((diagonalPairs T).card : ℤ) * Fintype.card Kˣ := by
    calc
      _ ≤ ∑ _z ∈ diagonalPairs T, (Fintype.card Kˣ : ℤ) := by
        exact Finset.sum_le_sum fun z _ ↦ pairCorrelation_le_card_units A B z.1 z.2
      _ = _ := by simp
  have he : (∑ z ∈ E, pairCorrelation A B z.1 z.2) ≤
      (E.card : ℤ) * Fintype.card Kˣ := by
    calc
      _ ≤ ∑ _z ∈ E, (Fintype.card Kˣ : ℤ) := by
        exact Finset.sum_le_sum fun z _ ↦ pairCorrelation_le_card_units A B z.1 z.2
      _ = _ := by simp
  have hw : (∑ z ∈ ordinaryPairs T E, pairCorrelation A B z.1 z.2) ≤
      ((ordinaryPairs T E).card : ℤ) * W := by
    calc
      _ ≤ ∑ _z ∈ ordinaryPairs T E, W := by
        exact Finset.sum_le_sum fun z hz ↦ hWeil z hz
      _ = _ := by simp
  linarith

/-- Inserting the checked `A=0` exceptional cardinality (`≤ 2`) leaves one
pointwise ordinary-pair Weil hypothesis and an explicit elementary budget. -/
theorem sum_pairCorrelation_le_of_two_exceptions
    (A B : K) (T : Finset K) (E : Finset (K × K)) (W : ℤ)
    (hE : E ⊆ T.product T) (hEoff : ∀ z ∈ E, z.1 ≠ z.2)
    (hEcard : E.card ≤ 2) (hWnonneg : 0 ≤ W)
    (hWeil : ∀ z ∈ ordinaryPairs T E,
      pairCorrelation A B z.1 z.2 ≤ W) :
    ∑ x ∈ T, ∑ x' ∈ T, pairCorrelation A B x x' ≤
      (T.card : ℤ) * Fintype.card Kˣ +
      2 * Fintype.card Kˣ +
      (T.card * T.card : ℕ) * W := by
  have hbase := sum_pairCorrelation_le_of_ordinary_weil A B T E W
    hE hEoff hWeil
  rw [card_diagonalPairs T] at hbase
  have hEc : (E.card : ℤ) ≤ 2 := by exact_mod_cast hEcard
  have hOc : ((ordinaryPairs T E).card : ℤ) ≤ T.card * T.card := by
    exact_mod_cast card_ordinaryPairs_le_square T E
  have hq : (0 : ℤ) ≤ Fintype.card Kˣ := by positivity
  push_cast
  nlinarith

/-- Final bridge to the original geometric hypothesis.  The budget premise
is elementary real arithmetic once concrete diagonal/exceptional cardinality
and the paper's Weil constant are inserted. -/
theorem factorBaseVar_of_ordinary_weil
    (hK : ringChar K ≠ 2) (A B : K) (hd : disc A B ≠ 0)
    (T : Finset K) (E : Finset (K × K)) (W : ℤ) (c : ℝ)
    (hE : E ⊆ T.product T) (hEoff : ∀ z ∈ E, z.1 ≠ z.2)
    (hWeil : ∀ z ∈ ordinaryPairs T E,
      pairCorrelation A B z.1 z.2 ≤ W)
    (hbudget :
      (((((diagonalPairs T).card : ℤ) * Fintype.card Kˣ +
        (E.card : ℤ) * Fintype.card Kˣ +
        ((ordinaryPairs T E).card : ℤ) * W : ℤ) : ℝ) ≤
          c * T.card * Fintype.card Kˣ)) :
    FactorBaseVar A B T c := by
  apply (factorBaseVar_iff_characterVariance hK A B hd T c).2
  apply (characterVariance_iff_pairCorrelationBound A B T c).2
  have hsum := sum_pairCorrelation_le_of_ordinary_weil A B T E W
    hE hEoff hWeil
  let Q : ℤ :=
    ((diagonalPairs T).card : ℤ) * Fintype.card Kˣ +
    (E.card : ℤ) * Fintype.card Kˣ +
    ((ordinaryPairs T E).card : ℤ) * W
  have hsumQ :
      (∑ x ∈ T, ∑ x' ∈ T, pairCorrelation A B x x') ≤ Q := by
    simpa [Q] using hsum
  have hsumR :
      (↑(∑ x ∈ T, ∑ x' ∈ T, pairCorrelation A B x x') : ℝ) ≤
      (Q : ℝ) := by
    exact_mod_cast hsumQ
  have hbudgetQ : (Q : ℝ) ≤ c * T.card * Fintype.card Kˣ := by
    simpa [Q] using hbudget
  exact hsumR.trans hbudgetQ

end KaarelsonFactorBaseVarianceBridge

#print axioms KaarelsonFactorBaseVarianceBridge.fb_deviation_eq_charDeviation
#print axioms KaarelsonFactorBaseVarianceBridge.factorBaseVar_iff_characterVariance
#print axioms KaarelsonFactorBaseVarianceBridge.sum_charDeviation_sq_eq_pairCorrelation
#print axioms KaarelsonFactorBaseVarianceBridge.characterVariance_iff_pairCorrelationBound
#print axioms KaarelsonFactorBaseVarianceBridge.sum_pairCorrelation_eq_three_charges
#print axioms KaarelsonFactorBaseVarianceBridge.sum_pairCorrelation_le_of_ordinary_weil
#print axioms KaarelsonFactorBaseVarianceBridge.sum_pairCorrelation_le_of_two_exceptions
#print axioms KaarelsonFactorBaseVarianceBridge.factorBaseVar_of_ordinary_weil
