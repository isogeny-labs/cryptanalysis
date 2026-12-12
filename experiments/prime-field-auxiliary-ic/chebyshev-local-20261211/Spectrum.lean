import MiddleRank

/-! The attainable local dimensions, for every admissible point. -/
noncomputable section
namespace ChebyshevLocal
open MvPolynomial TrivSqZeroExt
open scoped Classical
universe u
variable {K : Type u} [Field K]

def Allowed (n : Cardinal.{u}) : Prop :=
  n = 6 ∨ n = 7 ∨ n = 8 ∨ n = 10 ∨ n = 11 ∨ n = 12 ∨ n = 14 ∨ n = 15 ∨ n = 16

def Attained (s : ℕ) (x : Idx → K) (n : Cardinal.{u}) : Prop :=
  ∃ g : Pol K, constantCoeff g = 0 ∧ Module.rank K (LocalQuot (membership s x) g) = n

theorem higher_allowed (h₂ : (2 : K) ≠ 0) (q : Six K) (c : Four K) (d : K) :
    Allowed (↑(higherDim q c d) : Cardinal.{u}) := by
  unfold higherDim
  split
  · rename_i hq
    rw [middle_criterion h₂ q hq]
    split_ifs <;> norm_num [Allowed]
  · split_ifs <;> norm_num [Allowed]

theorem bits_ext (m : Idx →₀ ℕ) (a b c d : Bool) :
    m = bits a b c d ↔ m 0 = a.toNat ∧ m 1 = b.toNat ∧ m 2 = c.toNat ∧ m 3 = d.toNat := by
  constructor
  · rintro rfl
    simp [bits]
  · rintro ⟨ha,hb,hc,hd⟩
    ext i
    fin_cases i <;> simp [bits,ha,hb,hc,hd]

section Fiber
variable (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Idx → K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
include h₂ ht hx

theorem necessary {n : Cardinal.{u}} (h : Attained s x n) : Allowed n := by
  obtain ⟨g,hg,rfl⟩ := h
  by_cases hlin : ∃ i, lin g i ≠ 0
  · rw [linear_classification h₂ s x ht hx g hg hlin]
    split_ifs <;> norm_num [Allowed]
  · push Not at hlin
    rw [zero_linear_classification h₂ s x ht hx g hg hlin]
    exact higher_allowed h₂ _ _ _

theorem realize_six : Attained s x 6 := by
  let g : Pol K := X 0 + X 1 + X 2
  have hg : constantCoeff g = 0 := by simp [g]
  refine ⟨g,hg,(chebyshev_sharp h₂ s x ht hx g hg).mpr ?_⟩
  refine ⟨0,1,2,by decide,by decide,by decide,?_⟩
  simp [lin,g]

theorem realize_seven : Attained s x 7 := by
  let g : Pol K := X 0 + X 1 + X 2*X 3
  have hg : constantCoeff g = 0 := by simp [g]
  refine ⟨g,hg,?_⟩
  rw [ordered_sparse h₂ s x ht hx g hg (Equiv.refl _)] <;>
    simp [g,lin,mix,smul_eq_mul]

theorem realize_eight : Attained s x 8 := by
  let g : Pol K := X 0
  have hg : constantCoeff g = 0 := by simp [g]
  refine ⟨g,hg,?_⟩
  rw [ordered_sparse h₂ s x ht hx g hg (Equiv.refl _)] <;> simp [g,lin]

theorem realize_from_layers (g : Pol K) (q : Six K) (c : Four K) (d : K)
    (n : Cardinal.{u}) (hg : constantCoeff g = 0)
    (h : layers (ev K (Equiv.refl Idx) g) = (0,0,q,c,d))
    (hn : (↑(higherDim q c d) : Cardinal.{u}) = n) : Attained s x n := by
  refine ⟨g,hg,?_⟩
  unfold LocalQuot
  rw [local_squares _ g (translated_factor h₂ s x ht hx)]
  exact (box_rank g (Equiv.refl Idx)).trans ((congrArg Nat.cast
    (higher_nullity _ _ _ _ h)).trans hn)

set_option maxHeartbeats 550000

theorem realize_ten : Attained s x 10 := by
  let q : Six K := ![1,0,0,0,0,1]
  apply realize_from_layers h₂ s x ht hx (X 0 * X 1 + X 2 * X 3) q 0 0 10 (by simp)
  · rw [layer_coefficients _ (by simp) (by intro i; simp [lin,smul_eq_mul])]
    refine Prod.ext rfl (Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [bits_ext,quadPart,cubicPart,quarticPart,q, X,monomial_mul_monomial,coeff_monomial]
  · have hq : q ≠ 0 := fun e => one_ne_zero (congrFun e 0 : (1 : K) = 0)
    have hd : discriminant q ≠ 0 := by simp [discriminant,q]
    simp [higherDim,hq,middle_criterion h₂ q hq,hd]

theorem realize_eleven : Attained s x 11 := by
  let q : Six K := ![0,0,1,0,1,1]
  apply realize_from_layers h₂ s x ht hx (X 0*X 3 + X 1*X 3 + X 2*X 3) q 0 0 11 (by simp)
  · rw [layer_coefficients _ (by simp) (by intro i; simp [lin,smul_eq_mul])]
    refine Prod.ext rfl (Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [bits_ext,quadPart,cubicPart,quarticPart,q, X,monomial_mul_monomial,coeff_monomial]
  · have hq : q ≠ 0 := fun e => one_ne_zero (congrFun e 5 : (1 : K) = 0)
    have hd : discriminant q = 0 := by simp [discriminant,q]
    have hp : Triangle (midMatrix q) := ⟨0,1,2,one_ne_zero,one_ne_zero,one_ne_zero⟩
    simp [higherDim,hq,middle_criterion h₂ q hq,hd,hp]

theorem realize_twelve : Attained s x 12 := by
  let q : Six K := ![0,0,0,0,0,1]
  apply realize_from_layers h₂ s x ht hx (X 2 * X 3) q 0 0 12 (by simp)
  · rw [layer_coefficients _ (by simp) (by intro i; simp [lin,smul_eq_mul])]
    refine Prod.ext rfl (Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [bits_ext,quadPart,cubicPart,quarticPart,q, X,monomial_mul_monomial,coeff_monomial]
  · have hq : q ≠ 0 := fun e => one_ne_zero (congrFun e 5 : (1 : K) = 0)
    have hd : discriminant q = 0 := by simp [discriminant,q]
    have edge (i j : Idx) (h : midMatrix q i j ≠ 0) :
        (i = 0 ∧ j = 1) ∨ (i = 1 ∧ j = 0) := by
      fin_cases i <;> fin_cases j <;> simp_all [midMatrix,hollow,q]
    have hp : ¬ Triangle (midMatrix q) := by
      rintro ⟨i,j,k,a,b,c⟩
      have := edge i j a
      have := edge i k b
      have := edge j k c
      grind
    simp [higherDim,hq,middle_criterion h₂ q hq,hd,hp]


theorem realize_fourteen : Attained s x 14 := by
  let c : Four K := ![1,0,0,0]
  apply realize_from_layers h₂ s x ht hx (X 1*X 2*X 3) 0 c 0 14 (by simp)
  · rw [layer_coefficients _ (by simp) (by intro i; simp [lin,smul_eq_mul])]
    refine Prod.ext rfl (Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [bits_ext,quadPart,cubicPart,quarticPart,c, X,monomial_mul_monomial,coeff_monomial]
  · have hc : c ≠ 0 := fun e => one_ne_zero (congrFun e 0 : (1 : K) = 0)
    simp [higherDim,hc]

theorem realize_fifteen : Attained s x 15 := by
  apply realize_from_layers h₂ s x ht hx (X 0*X 1*X 2*X 3) 0 0 1 15 (by simp)
  · rw [layer_coefficients _ (by simp) (by intro i; simp [lin,smul_eq_mul])]
    refine Prod.ext rfl (Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [bits_ext,quadPart,cubicPart,quarticPart, X,monomial_mul_monomial,coeff_monomial]
  · simp [higherDim]

theorem realize_sixteen : Attained s x 16 := by
  apply realize_from_layers h₂ s x ht hx (X 0 ^ 2) 0 0 0 16 (by simp)
  · rw [layer_coefficients _ (by simp) (by intro i; simp [lin,sq,smul_eq_mul])]
    refine Prod.ext rfl (Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [bits_ext,quadPart,cubicPart,quarticPart,sq,X,monomial_mul_monomial,coeff_monomial]
  · simp [higherDim]

theorem spectrum (n : Cardinal.{u}) : Attained s x n ↔ Allowed n := by
  refine ⟨necessary h₂ s x ht hx, ?_⟩
  rintro (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl)
  · exact realize_six h₂ s x ht hx
  · exact realize_seven h₂ s x ht hx
  · exact realize_eight h₂ s x ht hx
  · exact realize_ten h₂ s x ht hx
  · exact realize_eleven h₂ s x ht hx
  · exact realize_twelve h₂ s x ht hx
  · exact realize_fourteen h₂ s x ht hx
  · exact realize_fifteen h₂ s x ht hx
  · exact realize_sixteen h₂ s x ht hx

theorem gaps : ¬Attained s x 9 ∧ ¬Attained s x 13 := by
  rw [spectrum h₂ s x ht hx, spectrum h₂ s x ht hx]
  norm_num [Allowed]

end Fiber

local instance : Fact (Nat.Prime 3) := ⟨by decide⟩

theorem spectrum_three (n : Cardinal.{0}) :
    Attained 2 (fun _ => (0 : ZMod 3)) n ↔ Allowed n := by
  apply spectrum (K := ZMod 3) (by decide)
  · intro i
    decide
  · intro i
    decide

#print axioms higher_allowed
#print axioms bits_ext
#print axioms necessary
#print axioms realize_six
#print axioms realize_seven
#print axioms realize_eight
#print axioms realize_from_layers
#print axioms realize_ten
#print axioms realize_eleven
#print axioms realize_twelve
#print axioms realize_fourteen
#print axioms realize_fifteen
#print axioms realize_sixteen
#print axioms spectrum
#print axioms gaps
#print axioms spectrum_three

end ChebyshevLocal
