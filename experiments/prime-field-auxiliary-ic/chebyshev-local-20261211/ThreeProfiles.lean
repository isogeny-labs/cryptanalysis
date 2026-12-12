import ThreeElementCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

-- Entries are (elements, classes), in Klein, matching and full order.
def threeProfile (K : Type*) [Field K] :=
  ((Nat.card (AllThreeElements kleinSubgroup K), Nat.card (AllThrees kleinSubgroup K)),
   (Nat.card (AllThreeElements matchingSubgroup K), Nat.card (AllThrees matchingSubgroup K)),
   (Nat.card (AllThreeElements ⊤ K), Nat.card (AllThrees ⊤ K)))

variable [Fintype K]

theorem three_profile (g : ℕ) (hg : Nat.gcd 3 (Fintype.card K-1) = g) :
    threeProfile K = ((g^4-1,(g^4 + 3*g^2)/4-1),
      (g^4-1,(g^4 + 2*g^3 + 3*g^2 + 2*g)/8-1),
      (g^4-1+g*(8*(Fintype.card K-1)^2),Nat.choose (g+3) 4-1+g)) := by
  rw [threeProfile,(klein_three_counts (K := K)).1,(klein_three_counts (K := K)).2,
    (matching_three_counts (K := K)).1,(matching_three_counts (K := K)).2,
    (full_three_counts (K := K)).1,(full_three_counts (K := K)).2,hg]

theorem three_no_extra_roots (hg : Nat.gcd 3 (Fintype.card K-1) = 1) :
    threeProfile K = ((0,0),(0,0),(8*(Fintype.card K-1)^2,1)) := by
  rw [three_profile 1 hg]
  norm_num [Nat.choose]

theorem three_extra_roots (hd : 3 ∣ Fintype.card K-1) :
    threeProfile K = ((80,26),(80,20),(80+24*(Fintype.card K-1)^2,17)) := by
  rw [three_profile 3 (Nat.gcd_eq_left hd)]
  norm_num [Nat.choose,← mul_assoc]

theorem three_char_three (hc : ringChar K = 3) :
    threeProfile K = ((0,0),(0,0),(8*(Fintype.card K-1)^2,1)) := by
  apply three_no_extra_roots
  rw [← full_three_classes,full_three_char_three hc]

theorem three_binary (hq : Fintype.card K = 2) :
    threeProfile K = ((0,0),(0,0),(8,1)) := by
  rw [three_no_extra_roots (K := K) (by rw [hq]; decide),hq]
  rfl

theorem three_power_two (n : ℕ) (hn : Fintype.card K = 2^n) :
    threeProfile K = if n%2 = 0 then
      ((80,26),(80,20),(80+24*(Fintype.card K-1)^2,17))
      else ((0,0),(0,0),(8*(Fintype.card K-1)^2,1)) := by
  have h := full_three_power_two n hn
  rw [full_three_classes] at h
  split at h
  · rw [ite_eq_left (by assumption)]
    exact three_extra_roots (Nat.gcd_eq_left_iff_dvd.mp h)
  · rw [ite_eq_right (by assumption)]
    exact three_no_extra_roots h

#print axioms three_profile
#print axioms three_no_extra_roots
#print axioms three_extra_roots
#print axioms three_char_three
#print axioms three_binary
#print axioms three_power_two

end Effective
end ChebyshevLocal
