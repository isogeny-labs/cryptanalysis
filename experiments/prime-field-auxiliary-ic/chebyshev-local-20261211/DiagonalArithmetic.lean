import QuotientSignLaw

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def diagonalTest (d L g : ℕ) :=
  g = 1 ∧ (L ≤ 2 ∨ (L = 3 ∧ d ≤ 4) ∨ ((L = 4 ∨ L = 5) ∧ d = 1))

def diagonalPolynomial (d L g : ℕ) : ℤ :=
  ((L : ℤ)*d - 1) * (3*d + 3 - (L : ℤ)*d) - 2*(g : ℤ)*d^2

theorem large_index_negative {d L g : ℕ} (hd : 0 < d) (hg : 0 < g) (hl : 6 ≤ L) :
    diagonalPolynomial d L g < 0 := by
  have ha : (6 : ℤ)*d ≤ (L : ℤ)*d := by exact_mod_cast Nat.mul_le_mul_right d hl
  have hb : 0 ≤ (L : ℤ)*d - 1 := by omega
  have he : 3*(d : ℤ) + 3 - (L : ℤ)*d ≤ 0 := by omega
  unfold diagonalPolynomial
  exact sub_neg.mpr (lt_of_le_of_lt (mul_nonpos_of_nonneg_of_nonpos hb he) (by positivity))

theorem diagonal_arithmetic {d L g : ℕ} (hd : 0 < d) (hl : 0 < L) (hn : 4 ≤ L*d)
    (hg : g = 1 ∨ g = Nat.gcd L 3) :
    (diagonalTest d L g ∧ 0 < diagonalPolynomial d L g) ∨
    (¬ diagonalTest d L g ∧ diagonalPolynomial d L g < 0) := by
  by_cases h6 : 6 ≤ L
  · have hp : 0 < g := by
      rcases hg with rfl|rfl
      · decide
      · exact Nat.gcd_pos_of_pos_left 3 hl
    exact Or.inr ⟨by unfold diagonalTest; omega,large_index_negative hd hp h6⟩
  have hd' : (1 : ℤ) ≤ d := by omega
  have he : L = 1 ∨ L = 2 ∨ L = 3 ∨ L = 4 ∨ L = 5 := by omega
  rcases he with rfl|rfl|rfl|rfl|rfl
  · have : g = 1 := by norm_num at hg; omega
    subst g
    have h4 : (4 : ℤ) ≤ d := by omega
    exact Or.inl ⟨by unfold diagonalTest; omega,by norm_num [diagonalPolynomial]; nlinarith⟩
  · have : g = 1 := by norm_num at hg; omega
    subst g
    exact Or.inl ⟨by unfold diagonalTest; omega,by norm_num [diagonalPolynomial]; nlinarith⟩
  · have h2 : 2 ≤ (d : ℤ) := by omega
    have : g = 1 ∨ g = 3 := by norm_num at hg; omega
    rcases this with rfl|rfl
    · by_cases h4 : d ≤ 4
      · left
        refine ⟨by unfold diagonalTest; omega,?_⟩
        interval_cases d <;> norm_num [diagonalPolynomial]
      · right
        have h5 : 5 ≤ (d : ℤ) := by omega
        exact ⟨by unfold diagonalTest; omega,by norm_num [diagonalPolynomial]; nlinarith⟩
    · exact Or.inr ⟨by unfold diagonalTest; omega,by norm_num [diagonalPolynomial]; nlinarith⟩
  · have : g = 1 := by norm_num at hg; omega
    subst g
    by_cases he : d = 1
    · subst d
      exact Or.inl ⟨by unfold diagonalTest; omega,by norm_num [diagonalPolynomial]⟩
    have h2 : 2 ≤ (d : ℤ) := by omega
    exact Or.inr ⟨by unfold diagonalTest; omega,by norm_num [diagonalPolynomial]; nlinarith⟩
  · have : g = 1 := by norm_num at hg; omega
    subst g
    by_cases he : d = 1
    · subst d
      exact Or.inl ⟨by unfold diagonalTest; omega,by norm_num [diagonalPolynomial]⟩
    have h2 : 2 ≤ (d : ℤ) := by omega
    exact Or.inr ⟨by unfold diagonalTest; omega,by norm_num [diagonalPolynomial]; nlinarith⟩

#print axioms large_index_negative
#print axioms diagonal_arithmetic

end Effective
end ChebyshevLocal
