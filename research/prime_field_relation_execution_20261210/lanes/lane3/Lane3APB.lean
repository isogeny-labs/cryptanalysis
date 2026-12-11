import Mathlib

/-!
Lane 3: constructive zero/one-hit lists for the algebraic pair-predicate
batch model APB(w). Lists are functions on `Fin n`; repeated group elements are
allowed, exactly as in the frozen model.
-/

namespace Lane3APB

open scoped BigOperators

lemma exists_not_mem_finset_of_card_lt {α : Type*} [Fintype α] [DecidableEq α]
    (s : Finset α) (h : s.card < Fintype.card α) : ∃ x, x ∉ s := by
  obtain ⟨x, _, hx⟩ := Finset.exists_mem_notMem_of_card_lt_card
    (s := s) (t := Finset.univ) (by simpa using h)
  exact ⟨x, hx⟩

lemma exists_template_parameters {G : Type*} [AddCommGroup G] [Fintype G]
    [DecidableEq G] (T : Finset G) (hT : T.Nonempty)
    (hcard : 2 * T.card + 1 < Fintype.card G) :
    ∃ t aStar a b : G, t ∈ T ∧ aStar ≠ 0 ∧ aStar ≠ t ∧ a ≠ 0 ∧
      t + a - aStar ∉ T ∧ b ≠ 0 ∧ aStar + b ∉ T ∧ a + b ∉ T := by
  classical
  obtain ⟨t, ht⟩ := hT
  have hK : 0 < T.card := Finset.card_pos.mpr ⟨t, ht⟩
  have hNtwo : 2 < Fintype.card G := by omega
  have hstarCard : ({0, t} : Finset G).card ≤ 2 := by
    simpa using Finset.card_insert_le 0 ({t} : Finset G)
  obtain ⟨aStar, haStar⟩ := exists_not_mem_finset_of_card_lt
    ({0, t} : Finset G) (lt_of_le_of_lt hstarCard hNtwo)
  have haStarZero : aStar ≠ 0 := by
    intro h
    subst aStar
    exact haStar (by simp)
  have haStarT : aStar ≠ t := by
    intro h
    subst aStar
    exact haStar (by simp)

  let badA : Finset G := insert 0 (T.image fun τ => τ - t + aStar)
  have hbadAcard : badA.card ≤ T.card + 1 := by
    dsimp [badA]
    calc
      (insert 0 (T.image fun τ => τ - t + aStar)).card
          ≤ (T.image fun τ => τ - t + aStar).card + 1 :=
        Finset.card_insert_le _ _
      _ ≤ T.card + 1 := Nat.add_le_add_right Finset.card_image_le 1
  have hbadAlt : badA.card < Fintype.card G := lt_of_le_of_lt hbadAcard (by omega)
  obtain ⟨a, ha⟩ := exists_not_mem_finset_of_card_lt badA hbadAlt
  have haZero : a ≠ 0 := by
    intro h
    subst a
    exact ha (Finset.mem_insert_self _ _)
  have haT : t + a - aStar ∉ T := by
    intro hmem
    have heq : (t + a - aStar) - t + aStar = a := by abel
    have himage : a ∈ T.image (fun τ => τ - t + aStar) := by
      rw [← heq]
      exact Finset.mem_image.mpr ⟨t + a - aStar, hmem, rfl⟩
    exact ha (Finset.mem_insert_of_mem himage)

  let badB : Finset G := insert 0
    ((T.image fun τ => τ - aStar) ∪ (T.image fun τ => τ - a))
  have hbadBcard : badB.card ≤ 2 * T.card + 1 := by
    dsimp [badB]
    calc
      (insert 0 ((T.image fun τ => τ - aStar) ∪ (T.image fun τ => τ - a))).card
          ≤ ((T.image fun τ => τ - aStar) ∪ (T.image fun τ => τ - a)).card + 1 :=
        Finset.card_insert_le _ _
      _ ≤ ((T.image fun τ => τ - aStar).card +
          (T.image fun τ => τ - a).card) + 1 :=
        Nat.add_le_add_right (Finset.card_union_le _ _) 1
      _ ≤ (T.card + T.card) + 1 :=
        Nat.add_le_add_right (Nat.add_le_add Finset.card_image_le Finset.card_image_le) 1
      _ = 2 * T.card + 1 := by omega
  obtain ⟨b, hb⟩ := exists_not_mem_finset_of_card_lt badB
    (lt_of_le_of_lt hbadBcard hcard)
  have hbZero : b ≠ 0 := by
    intro h
    subst b
    exact hb (Finset.mem_insert_self _ _)
  have hbStar : aStar + b ∉ T := by
    intro hmem
    have heq : (aStar + b) - aStar = b := by abel
    have himage : b ∈ T.image (fun τ => τ - aStar) := by
      rw [← heq]
      exact Finset.mem_image.mpr ⟨aStar + b, hmem, rfl⟩
    exact hb (Finset.mem_insert_of_mem (Finset.mem_union_left _ himage))
  have hba : a + b ∉ T := by
    intro hmem
    have heq : (a + b) - a = b := by abel
    have himage : b ∈ T.image (fun τ => τ - a) := by
      rw [← heq]
      exact Finset.mem_image.mpr ⟨a + b, hmem, rfl⟩
    exact hb (Finset.mem_insert_of_mem (Finset.mem_union_right _ himage))
  exact ⟨t, aStar, a, b, ht, haStarZero, haStarT, haZero, haT, hbZero, hbStar, hba⟩

/-- The explicit zero/one templates and their exact hit characterization. -/
theorem template_zero_and_single {G : Type*} [AddCommGroup G] [DecidableEq G]
    {n : ℕ} (T : Finset G) (t aStar a b : G)
    (ht : t ∈ T) (haT : t + a - aStar ∉ T)
    (hbStar : aStar + b ∉ T) (hba : a + b ∉ T) (iStar jStar : Fin n) :
    let A : Fin n → G := fun i => if i = iStar then aStar else a
    let B0 : Fin n → G := fun _ => b
    let B1 : Fin n → G := fun j => if j = jStar then t - aStar else b
    (∀ i j, A i + B0 j ∉ T) ∧
      (∀ i j, A i + B1 j ∈ T ↔ i = iStar ∧ j = jStar) := by
  dsimp
  constructor
  · intro i j
    by_cases hi : i = iStar
    · subst i
      simpa using hbStar
    · simpa [hi] using hba
  · intro i j
    by_cases hi : i = iStar
    · subst i
      by_cases hj : j = jStar
      · subst j
        have hsum : aStar + (t - aStar) = t := by abel
        simp [hsum, ht]
      · simp [hj, hbStar]
    · by_cases hj : j = jStar
      · subst j
        have hsum : a + (t - aStar) = t + a - aStar := by abel
        simp [hi, hsum, haT]
      · simp [hi, hj, hba]

/-- For every proper query set there are zero-hit and one-hit list pairs with
nonidentity entries and the same negative answers on every queried cell. -/
theorem exists_zero_one_indistinguishable {G : Type*} [AddCommGroup G] [Fintype G]
    [DecidableEq G] {n : ℕ} (T : Finset G) (hT : T.Nonempty)
    (hcard : 2 * T.card + 1 < Fintype.card G)
    (Q : Finset (Fin n × Fin n)) (hQ : Q.card < n ^ 2) :
    ∃ c : Fin n × Fin n, c ∉ Q ∧
      ∃ A0 B0 A1 B1 : Fin n → G,
        (∀ i, A0 i ≠ 0) ∧ (∀ j, B0 j ≠ 0) ∧
        (∀ i, A1 i ≠ 0) ∧ (∀ j, B1 j ≠ 0) ∧
        (∀ i j, A0 i + B0 j ∉ T) ∧
        (∀ i j, A1 i + B1 j ∈ T ↔ (i, j) = c) ∧
        (∀ cell ∈ Q,
          (A0 cell.1 + B0 cell.2 ∈ T) ↔ (A1 cell.1 + B1 cell.2 ∈ T)) := by
  classical
  have hQ' : Q.card < Fintype.card (Fin n × Fin n) := by
    simpa [pow_two] using hQ
  obtain ⟨c, hc⟩ := exists_not_mem_finset_of_card_lt Q hQ'
  obtain ⟨t, aStar, a, b, ht, haStarZero, haStarT, haZero, haT,
    hbZero, hbStar, hba⟩ := exists_template_parameters T hT hcard
  let A : Fin n → G := fun i => if i = c.1 then aStar else a
  let B0 : Fin n → G := fun _ => b
  let B1 : Fin n → G := fun j => if j = c.2 then t - aStar else b
  have htranslated : t - aStar ≠ 0 := sub_ne_zero.mpr (Ne.symm haStarT)
  have hAzero : ∀ i, A i ≠ 0 := by
    intro i
    dsimp [A]
    split_ifs <;> assumption
  have hBzero : ∀ j, B0 j ≠ 0 := by
    intro j
    exact hbZero
  have hB1zero : ∀ j, B1 j ≠ 0 := by
    intro j
    dsimp [B1]
    split_ifs <;> assumption
  obtain ⟨hzero, hone⟩ := template_zero_and_single T t aStar a b ht haT hbStar hba c.1 c.2
  refine ⟨c, hc, A, B0, A, B1, hAzero, hBzero, hAzero, hB1zero, hzero, ?_, ?_⟩
  · intro i j
    simpa [A, B1, Prod.ext_iff] using hone i j
  · intro cell hcell
    have hne : cell ≠ c := by
      intro heq
      subst cell
      exact hc hcell
    have hzeroCell := hzero cell.1 cell.2
    have honeCell := hone cell.1 cell.2
    constructor
    · intro h
      exact (hzeroCell h).elim
    · intro h
      have hc' : cell = c := Prod.ext_iff.mpr (honeCell.mp h)
      exact (hne hc').elim

#print axioms Lane3APB.exists_template_parameters
#print axioms Lane3APB.template_zero_and_single
#print axioms Lane3APB.exists_zero_one_indistinguishable

end Lane3APB
