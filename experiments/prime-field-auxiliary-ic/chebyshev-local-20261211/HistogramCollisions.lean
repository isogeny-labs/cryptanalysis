import HistogramFormulas

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem sizeHit_pos (n m : ℕ) : 0 < sizeHit n m ↔ n = m := by
  by_cases he : n = m <;> simp [sizeHit,he]

def kleinSizes (Q : ℕ) : List ℕ :=
  let t := Q-1
  let d := t^2 / Nat.gcd 2 t
  (if Q % 2 = 0 then [] else [1,4]) ++ [d]

theorem klein_support [Fintype K] (n : ℕ) :
    0 < involutionHistogram kleinSubgroup K n ↔ n ∈ kleinSizes (Fintype.card K) := by
  rw [klein_distribution]
  have hp : 0 < Nat.gcd 2 (Fintype.card K-1) := Nat.gcd_pos_of_pos_left _ (by decide)
  by_cases he : Fintype.card K % 2 = 0 <;>
    simp [kleinDistribution,kleinSizes,he,sizeHit_pos,pow_pos hp]
  tauto

def matchingSizes (Q : ℕ) : List ℕ :=
  let t := Q-1
  let d := t^2 / Nat.gcd 2 t
  (if Q % 2 = 0 then [] else [1,2,4]) ++ [d,2*d,2*t]

theorem matching_support [Fintype K] (n : ℕ) :
    0 < involutionHistogram matchingSubgroup K n ↔ n ∈ matchingSizes (Fintype.card K) := by
  rw [matching_distribution]
  have hp : 0 < Nat.gcd 2 (Fintype.card K-1) := Nat.gcd_pos_of_pos_left _ (by decide)
  by_cases he : Fintype.card K % 2 = 0 <;>
    simp [matchingDistribution,matchingSizes,he,sizeHit_pos,pow_pos hp] <;> tauto

def fullSizes (Q : ℕ) : List ℕ :=
  let t := Q-1
  let d := t^2 / Nat.gcd 2 t
  (if Q % 2 = 0 then [] else [1,3,4]) ++ [3*d,6*t]

theorem full_support [Fintype K] (n : ℕ) :
    0 < involutionHistogram ⊤ K n ↔ n ∈ fullSizes (Fintype.card K) := by
  rw [full_distribution]
  have hp : 0 < Nat.gcd 2 (Fintype.card K-1) := Nat.gcd_pos_of_pos_left _ (by decide)
  by_cases he : Fintype.card K % 2 = 0 <;>
    simp [fullDistribution,fullSizes,he,sizeHit_pos,pow_pos hp]
  tauto

theorem large_double_size (t : ℕ) (ht : 5 ≤ t) : 2*t < t^2 / Nat.gcd 2 t := by
  have hp : 0 < Nat.gcd 2 t := Nat.gcd_pos_of_pos_left _ (by decide)
  have hd := Nat.le_of_dvd (by decide : 0 < 2) (Nat.gcd_dvd_left 2 t)
  have hs := Nat.mul_le_mul_right t ht
  rw [pow_two]
  have he : Nat.gcd 2 t = 1 ∨ Nat.gcd 2 t = 2 := by omega
  rcases he with he|he <;> rw [he] <;> omega

theorem large_sizes_distinct (Q : ℕ) (hQ : 6 ≤ Q) :
    (kleinSizes Q).Nodup ∧ (matchingSizes Q).Nodup ∧ (fullSizes Q).Nodup := by
  have hd := large_double_size (Q-1) (by omega)
  by_cases he : Q % 2 = 0 <;>
    simp [kleinSizes,matchingSizes,fullSizes,he] <;> omega

theorem size_collisions (Q : ℕ) (hQ : 2 ≤ Q) :
    (kleinSizes Q).Nodup ∧
    (¬(matchingSizes Q).Nodup ↔ Q = 2 ∨ Q = 3 ∨ Q = 5) ∧
    (¬(fullSizes Q).Nodup ↔ Q = 5) := by
  by_cases h : 6 ≤ Q
  · obtain ⟨ha,hb,hc⟩ := large_sizes_distinct Q h
    exact ⟨ha,by simp [hb]; omega,by simp [hc]; omega⟩
  have hs : Q = 2 ∨ Q = 3 ∨ Q = 4 ∨ Q = 5 := by omega
  rcases hs with rfl|rfl|rfl|rfl <;> decide +kernel

theorem exceptional_bins :
    matchingDistribution 2 2 = 2 ∧ matchingDistribution 3 2 = 6 ∧
    matchingDistribution 3 4 = 10 ∧ matchingDistribution 5 8 = 8 ∧
    fullDistribution 5 24 = 8 := by decide +kernel

#print axioms sizeHit_pos
#print axioms klein_support
#print axioms matching_support
#print axioms full_support
#print axioms large_double_size
#print axioms large_sizes_distinct
#print axioms size_collisions
#print axioms exceptional_bins

end Effective
end ChebyshevLocal
