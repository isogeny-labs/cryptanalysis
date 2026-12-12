import DualModel

/-! Classification for a nonzero linear part, including arbitrary higher terms. -/
noncomputable section
namespace ChebyshevLocal
open MvPolynomial
open scoped Classical
variable {K : Type*} [Field K]

/-- Two active linear coordinates with nonzero mixed coefficient on the rest. -/
def Complementary (g : Pol K) : Prop :=
  ∃ e : Equiv.Perm Idx, lin g (e 0) ≠ 0 ∧ lin g (e 1) ≠ 0 ∧
    lin g (e 2) = 0 ∧ lin g (e 3) = 0 ∧ mix g (e 2) (e 3) ≠ 0

theorem order_pair (i j : Idx) (h : i ≠ j) :
    ∃ e : Equiv.Perm Idx, e 0 = i ∧ e 1 = j := by
  let a := Equiv.swap (0 : Idx) i
  have ha : a 0 = i := Equiv.swap_apply_left _ _
  have hn : a 1 ≠ i := by
    rw [← ha]
    exact a.injective.ne (by decide)
  refine ⟨a.trans (Equiv.swap (a 1) j), ?_, ?_⟩
  · rw [Equiv.trans_apply,ha,Equiv.swap_apply_of_ne_of_ne hn.symm h]
  · rw [Equiv.trans_apply,Equiv.swap_apply_left]

theorem sparse_order (g : Pol K) (hn : ∃ i, lin g i ≠ 0) (hw : ¬Wide g) :
    ∃ e : Equiv.Perm Idx, lin g (e 0) ≠ 0 ∧ lin g (e 2) = 0 ∧ lin g (e 3) = 0 := by
  obtain ⟨i,hi⟩ := hn
  by_cases hj : ∃ j, i ≠ j ∧ lin g j ≠ 0
  · obtain ⟨j,hij,hj⟩ := hj
    obtain ⟨e,h0,h1⟩ := order_pair i j hij
    have h (k : Idx) (ha : (0 : Idx) ≠ k) (hb : (1 : Idx) ≠ k) : lin g (e k) = 0 := by
      by_contra hk
      exact hw ⟨i,j,e k,hij,h0 ▸ e.injective.ne ha,h1 ▸ e.injective.ne hb,hi,hj,hk⟩
    exact ⟨e,by rwa [h0],h _ (by decide) (by decide),h _ (by decide) (by decide)⟩
  · let e := Equiv.swap (0 : Idx) i
    have h0 : e 0 = i := Equiv.swap_apply_left _ _
    have h (k : Idx) (ha : (0 : Idx) ≠ k) : lin g (e k) = 0 := by
      by_contra hk
      exact hj ⟨e k,h0 ▸ e.injective.ne ha,hk⟩
    exact ⟨e,by rwa [h0],h _ (by decide),h _ (by decide)⟩

theorem linear_classification (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Idx → K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
    (g : Pol K) (hg : constantCoeff g = 0) (hn : ∃ i, lin g i ≠ 0) :
    Module.rank K (LocalQuot (membership s x) g) =
      if Wide g then 6 else if Complementary g then 7 else 8 := by
  unfold LocalQuot
  rw [local_squares _ g (translated_factor h₂ s x ht hx)]
  split
  · exact sharp_rank g hg h₂ ‹_›
  · rename_i hw
    change Module.rank K (SqQ g) = _
    split
    · rename_i hp
      obtain ⟨e,ha,hb,hc,hd,hm⟩ := hp
      rw [sparse_rank g hg h₂ e ha hc hd, ite_eq_right (mul_ne_zero hb hm)]
    · rename_i hp
      obtain ⟨e,ha,hc,hd⟩ := sparse_order g hn hw
      have h : lin g (e 1) * mix g (e 2) (e 3) = 0 := by
        by_contra he
        exact hp ⟨e,ha,left_ne_zero_of_mul he,hc,hd,right_ne_zero_of_mul he⟩
      rw [sparse_rank g hg h₂ e ha hc hd, ite_eq_left h]

theorem ordered_sparse [DecidableEq K] (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Idx → K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
    (g : Pol K) (hg : constantCoeff g = 0) (e : Equiv.Perm Idx)
    (ha : lin g (e 0) ≠ 0) (hc : lin g (e 2) = 0) (hd : lin g (e 3) = 0) :
    Module.rank K (LocalQuot (membership s x) g) =
      if lin g (e 1) * mix g (e 2) (e 3) = 0 then 8 else 7 := by
  unfold LocalQuot
  rw [local_squares _ g (translated_factor h₂ s x ht hx)]
  exact sparse_rank g hg h₂ e ha hc hd

local instance : Fact (Nat.Prime 7) := ⟨by decide⟩

theorem at_point7 (g : Pol (ZMod 7)) (hg : constantCoeff g = 0)
    (ha : lin g 0 ≠ 0) (hc : lin g 2 = 0) (hd : lin g 3 = 0) :
    Module.rank (ZMod 7) (LocalQuot (membership 3 point7) g) =
      if lin g 1 * mix g 2 3 = 0 then 8 else 7 :=
  ordered_sparse (K := ZMod 7) (by decide) 3 point7
    (by intro i; fin_cases i <;> decide) (by intro i; fin_cases i <;> decide)
    g hg (Equiv.refl _) ha hc hd

def single7 : Pol (ZMod 7) := X 0 + X 2 * X 3 + X 0 * X 1 * X 3
def paired7 : Pol (ZMod 7) := X 0 + X 1 + X 1 * X 2 + X 1 * X 2 * X 3

theorem strict7_exact :
    Module.rank (ZMod 7) (LocalQuot (membership 3 point7) sparse7) = 7 := by
  rw [at_point7] <;> simp [lin, mix, sparse7, smul_eq_mul]

theorem single7_exact :
    Module.rank (ZMod 7) (LocalQuot (membership 3 point7) single7) = 8 := by
  rw [at_point7] <;> simp [lin, mix, single7, smul_eq_mul]

theorem paired7_exact :
    Module.rank (ZMod 7) (LocalQuot (membership 3 point7) paired7) = 8 := by
  rw [at_point7] <;> simp [lin, mix, paired7, smul_eq_mul]

#print axioms order_pair
#print axioms sparse_order
#print axioms linear_classification
#print axioms ordered_sparse
#print axioms at_point7
#print axioms strict7_exact
#print axioms single7_exact
#print axioms paired7_exact

end ChebyshevLocal
