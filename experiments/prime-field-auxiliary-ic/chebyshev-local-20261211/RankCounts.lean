import TriangleCounts
import Mathlib.FieldTheory.Finite.Basic

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def midRank (q : Six K) := Module.finrank K (plane q)

theorem midRank_zero : midRank (0 : Six K) = 0 := by
  apply Submodule.finrank_eq_zero.mpr
  unfold plane
  rw [middle_zero, LinearMap.range_zero]

theorem rank_partition (h₂ : (2 : K) ≠ 0) (w : Edges K) :
    let q := packEdges w
    tick (midRank q = 0) = tick (q = 0) ∧
    tick (midRank q = 1) = 0 ∧
    tick (midRank q = 2) + tick (q = 0) = tick (lowEdges w) ∧
    tick (midRank q = 3) + tick (lowEdges w) = tick (singularEdges w) ∧
    tick (midRank q = 4) + tick (singularEdges w) = 1 := by
  dsimp only
  by_cases hq : packEdges w = 0
  · have hw : w = ((0,0),(0,0),(0,0)) := by
      rw [← packEdges.symm_apply_apply w, hq]
      rfl
    have hz := midRank_zero (K := K)
    rw [hq, hz, hw]
    simp [tick, lowEdges, singularEdges, triEdges, conic, ep]
  · have hr := middle_criterion h₂ _ hq
    rw [conic_pack, triangle_pack] at hr
    change midRank (packEdges w) =
      (if ¬ singularEdges w then 4 else if triEdges w then 3 else 2) at hr
    rw [hr]
    by_cases hs : singularEdges w <;> by_cases ht : triEdges w <;>
      simp [tick, lowEdges, hs, ht, hq]

def nTwo (Q : ℕ) :=
  let t := Q-1
  6*t + 12*t^2 + 7*t^3
def nThree (Q : ℕ) := (Q-1)^3 * Q * (Q+3)
def nFour (Q : ℕ) := Q^6 - (1 + nTwo Q + nThree Q)

theorem singular_split (Q : ℕ) (hq : 2 ≤ Q) :
    singularTotal Q = 1 + nTwo Q + nThree Q := by
  obtain ⟨m,rfl⟩ := Nat.exists_eq_add_of_le hq
  unfold singularTotal nTwo nThree
  rw [show 2 + m - 1 = m + 1 by omega, show 2 + m - 2 = m by omega]
  ring

variable [Fintype K]

def rankCount (K : Type*) [Field K] [Fintype K] (r : ℕ) :=
  tally (fun q : Six K => midRank q = r)

theorem sum_rank (r : ℕ) :
    ∑ w : Edges K, tick (midRank (packEdges w) = r) = rankCount K r :=
  Equiv.sum_comp packEdges (fun q : Six K => tick (midRank q = r))

theorem rank_distribution (h₂ : (2 : K) ≠ 0) :
    let Q := Fintype.card K
    rankCount K 0 = 1 ∧ rankCount K 1 = 0 ∧ rankCount K 2 = nTwo Q ∧
    rankCount K 3 = nThree Q ∧ rankCount K 4 = nFour Q ∧
    1 + nTwo Q + nThree Q + nFour Q = Q^6 := by
  have h := rank_partition h₂
  have h0 := sum_congr (s₁ := univ) rfl (fun w _ => (h w).1)
  have h1 := sum_congr (s₁ := univ) rfl (fun w _ => (h w).2.1)
  have h2 := sum_congr (s₁ := univ) rfl (fun w _ => (h w).2.2.1)
  have h3 := sum_congr (s₁ := univ) rfl (fun w _ => (h w).2.2.2.1)
  have h4 := sum_congr (s₁ := univ) rfl (fun w _ => (h w).2.2.2.2)
  have hz : ∑ w : Edges K, tick (packEdges w = 0) = 1 := by
    rw [Equiv.sum_comp packEdges (fun q : Six K => tick (q = 0))]
    rw [sum_eq_single (0 : Six K)]
    · simp [tick]
    · intro q _ hq; simp [tick, hq]
    · simp
  have hall : ∑ _w : Edges K, (1 : ℕ) = (Fintype.card K)^6 := by
    simp [Edges, EdgePair]
    ring
  simp only [sum_add_distrib, sum_rank, hz, hall, sum_const_zero] at h0 h1 h2 h3 h4
  have hl := low_count (K := K)
  have hs := singular_count h₂
  rw [singular_split _ (by exact Fintype.one_lt_card)] at hs
  have he : (1 + 2*(Fintype.card K - 1))^3 =
      1 + nTwo (Fintype.card K) + (Fintype.card K - 1)^3 := by
    unfold nTwo; ring
  rw [he] at hl
  unfold tally at hl hs
  dsimp only [nFour]
  omega

theorem odd_two (hQ : Odd (Fintype.card K)) : (2 : K) ≠ 0 := by
  apply Ring.two_ne_zero
  intro h
  have he := FiniteField.even_card_of_char_two h
  obtain ⟨k,hk⟩ := hQ
  omega

theorem quadratic_frequencies (hQ : Odd (Fintype.card K)) (c : Four K) (d : K) :
    let Q := Fintype.card K
    let count := fun n => tally (fun q : Six K => q ≠ 0 ∧ higherDim q c d = n)
    count 10 = nFour Q ∧ count 11 = nThree Q ∧ count 12 = nTwo Q := by
  have h₂ := odd_two hQ
  have hr (r : ℕ) (hl : 2 ≤ r) (hu : r ≤ 4) :
      tally (fun q : Six K => q ≠ 0 ∧ higherDim q c d = 14-r) = rankCount K r := by
    unfold rankCount tally
    apply sum_congr rfl
    intro q _
    by_cases hq : q = 0
    · have hz := midRank_zero (K := K)
      simp [tick, hq, hz, show 0 ≠ r by omega]
    · simp only [higherDim, hq, ne_eq, not_false_eq_true, ite_true, true_and, midRank]
      congr 1
      apply propext
      omega
  obtain ⟨_,_,h2,h3,h4,_⟩ := rank_distribution h₂
  exact ⟨(hr 4 (by decide) le_rfl).trans h4,
    (hr 3 (by decide) (by decide)).trans h3, (hr 2 le_rfl (by decide)).trans h2⟩

#print axioms midRank_zero
#print axioms rank_partition
#print axioms singular_split
#print axioms sum_rank
#print axioms rank_distribution
#print axioms odd_two
#print axioms quadratic_frequencies

end ChebyshevLocal
