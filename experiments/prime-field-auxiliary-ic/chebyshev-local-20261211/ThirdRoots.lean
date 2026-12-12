import RankCounts
import Mathlib.GroupTheory.Perm.Cycle.Type

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def third (r : K) := r^2+r+1
def rootCount (K : Type*) [Field K] [Fintype K] := tally (fun r : K => third r = 0)

theorem third_nonzero (r : K) (hr : third r = 0) : r ≠ 0 ∧ r ≠ -1 := by
  constructor <;> intro h <;> subst r <;> norm_num [third] at hr

theorem third_cube (r : K) : r^3-1 = (r-1)*third r := by unfold third; ring

variable [Fintype K]

theorem third_exists (h₃ : (3 : K) ≠ 0) :
    (∃ r : K, third r = 0) ↔ 3 ∣ Fintype.card K - 1 := by
  rw [← Fintype.card_units]
  let _ : Fact (Nat.Prime 3) := ⟨by decide⟩
  constructor
  · rintro ⟨r,hr⟩
    let g : Kˣ := Units.mk0 r (third_nonzero r hr).1
    have hc : g^3 = 1 := by
      apply Units.ext
      change r^3 = (1 : K)
      apply sub_eq_zero.mp
      rw [third_cube,hr,mul_zero]
    have hn : g ≠ 1 := by
      intro he
      have h1 : r = 1 := congrArg Units.val he
      rw [h1, third] at hr
      exact h₃ (by linear_combination hr)
    rw [← orderOf_eq_prime hc hn]
    exact orderOf_dvd_card
  · intro h
    obtain ⟨g,hg⟩ := exists_prime_orderOf_dvd_card 3 h
    have hc := pow_orderOf_eq_one g
    rw [hg] at hc
    have he : (g : K)^3 = 1 := congrArg Units.val hc
    have hn : (g : K) ≠ 1 := by
      intro h1
      have heq : g = 1 := Units.ext h1
      simp [heq] at hg
    exact ⟨g,(mul_eq_zero.mp ((third_cube _).symm.trans (sub_eq_zero.mpr he))).resolve_left
      (sub_ne_zero.mpr hn)⟩

theorem root_cases :
    rootCount K = if (3 : K) = 0 then 1 else if 3 ∣ Fintype.card K - 1 then 2 else 0 := by
  unfold rootCount tally
  by_cases h₃ : (3 : K) = 0
  · have h (r : K) : third r = 0 ↔ r = 1 := by
      have he : third r = (r-1)^2 := by unfold third; linear_combination r*h₃
      rw [he]
      simp [sub_eq_zero]
    simp_rw [h]
    simp [tick, h₃]
  by_cases hd : 3 ∣ Fintype.card K - 1
  · obtain ⟨a,ha⟩ := (third_exists h₃).mpr hd
    have hn : a ≠ -1-a := by
      intro he
      apply h₃
      unfold third at ha
      linear_combination 4*ha - (2*a+1)*he
    have h (r : K) : tick (third r = 0) = tick (r = a) + tick (r = -1-a) := by
      have he : third r = (r-a)*(r-(-1-a)) := by
        unfold third at *
        linear_combination ha
      rw [he, mul_eq_zero, sub_eq_zero, sub_eq_zero]
      unfold tick
      grind
    simp_rw [h, sum_add_distrib]
    simp [tick,h₃,hd]
  · have h := mt (third_exists h₃).mp hd
    push Not at h
    simp [tick,h,h₃,hd]

theorem root_bound : rootCount K ≤ Fintype.card K - 2 := by
  rw [← count_ratio (K := K)]
  exact sum_le_sum fun r _ => by
    by_cases hr : third r = 0
    · simp [tick, hr, third_nonzero r hr]
    · simp [tick, hr]

#print axioms third_nonzero
#print axioms third_cube
#print axioms third_exists
#print axioms root_cases
#print axioms root_bound

end ChebyshevLocal
