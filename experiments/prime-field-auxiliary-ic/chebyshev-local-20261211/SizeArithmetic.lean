import JoinRelations

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {n a b c : ℕ}

theorem gcd_square (ha : a ≠ 0) (hb : b ≠ 0) :
    Nat.gcd (a^2) (b^2) = (Nat.gcd a b)^2 := by
  apply Nat.eq_of_factorization_eq (Nat.gcd_ne_zero_left (pow_ne_zero 2 ha))
    (pow_ne_zero 2 (Nat.gcd_ne_zero_left ha))
  intro p
  rw [Nat.factorization_gcd (pow_ne_zero 2 ha) (pow_ne_zero 2 hb),
    Nat.factorization_pow,Nat.factorization_pow,Nat.factorization_pow,
    Nat.factorization_gcd ha hb]
  simp only [Finsupp.inf_apply,Finsupp.smul_apply,smul_eq_mul]
  omega

theorem lcm_square (ha : a ≠ 0) (hb : b ≠ 0) :
    Nat.lcm (a^2) (b^2) = (Nat.lcm a b)^2 := by
  apply Nat.eq_of_factorization_eq (Nat.lcm_ne_zero (pow_ne_zero 2 ha) (pow_ne_zero 2 hb))
    (pow_ne_zero 2 (Nat.lcm_ne_zero ha hb))
  intro p
  rw [Nat.factorization_lcm (pow_ne_zero 2 ha) (pow_ne_zero 2 hb),
    Nat.factorization_pow,Nat.factorization_pow,Nat.factorization_pow,
    Nat.factorization_lcm ha hb]
  simp only [Finsupp.sup_apply,Finsupp.smul_apply,smul_eq_mul]
  omega

theorem gcd_distributes (ha : a ≠ 0) (hb : b ≠ 0) (hc : c ≠ 0) :
    Nat.gcd a (Nat.lcm b c) = Nat.lcm (Nat.gcd a b) (Nat.gcd a c) := by
  apply Nat.eq_of_factorization_eq (Nat.gcd_ne_zero_left ha)
    (Nat.lcm_ne_zero (Nat.gcd_ne_zero_left ha) (Nat.gcd_ne_zero_left ha))
  intro p
  rw [Nat.factorization_gcd ha (Nat.lcm_ne_zero hb hc),
    Nat.factorization_lcm (Nat.gcd_ne_zero_left ha) (Nat.gcd_ne_zero_left ha),
    Nat.factorization_lcm hb hc,Nat.factorization_gcd ha hb,Nat.factorization_gcd ha hc]
  simp only [Finsupp.sup_apply,Finsupp.inf_apply,inf_sup_left]

theorem lcm_distributes (ha : a ≠ 0) (hb : b ≠ 0) (hc : c ≠ 0) :
    Nat.lcm a (Nat.gcd b c) = Nat.gcd (Nat.lcm a b) (Nat.lcm a c) := by
  apply Nat.eq_of_factorization_eq (Nat.lcm_ne_zero ha (Nat.gcd_ne_zero_left hb))
    (Nat.gcd_ne_zero_left (Nat.lcm_ne_zero ha hb))
  intro p
  rw [Nat.factorization_lcm ha (Nat.gcd_ne_zero_left hb),
    Nat.factorization_gcd (Nat.lcm_ne_zero ha hb) (Nat.lcm_ne_zero ha hc),
    Nat.factorization_gcd hb hc,Nat.factorization_lcm ha hb,Nat.factorization_lcm ha hc]
  simp only [Finsupp.sup_apply,Finsupp.inf_apply,sup_inf_left]

theorem size_bounds (hn : n ≠ 0) :
    AdmissibleSize n a ↔ a ∣ n^2 ∧ ∃ d : ℕ, d ≠ 0 ∧ d^2 ∣ a ∧ a ∣ 3*d^2 := by
  constructor
  · rintro (⟨d,hd,rfl⟩|⟨d,hd,rfl⟩)
    · exact ⟨pow_dvd_pow_of_dvd hd 2,d,ne_zero_of_dvd_ne_zero hn hd,dvd_refl _,dvd_mul_left _ _⟩
    · have he : 3*d^2 ∣ (3*d)^2 := by
        rw [mul_pow,sq 3,mul_assoc]
        exact dvd_mul_left _ _
      exact ⟨he.trans (pow_dvd_pow_of_dvd hd 2),d,
        ne_zero_of_dvd_ne_zero hn ((dvd_mul_left _ _).trans hd),dvd_mul_left _ _,dvd_refl _⟩
  · rintro ⟨ha,d,hd,⟨m,rfl⟩,hm⟩
    rw [mul_comm 3] at hm
    have h := Nat.dvd_of_mul_dvd_mul_left (pow_pos (Nat.pos_of_ne_zero hd) 2) hm
    rcases Nat.prime_def.mp Nat.prime_three |>.2 m h with rfl|rfl
    · rw [mul_one] at ha ⊢
      exact Or.inl ⟨d,(Nat.pow_dvd_pow_iff (by decide : 2 ≠ 0)).mp ha,rfl⟩
    · rw [mul_comm _ 3] at ha ⊢
      exact Or.inr ⟨d,triple_square_dvd (Nat.pos_of_ne_zero hd) ha,rfl⟩

#print axioms gcd_square
#print axioms lcm_square
#print axioms gcd_distributes
#print axioms lcm_distributes
#print axioms size_bounds

end Effective
end ChebyshevLocal
