import SupportGraphs

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def inversePair (x y : Kˣ) := y = x ∨ y = x⁻¹

theorem inverse_equiv : Equivalence (inversePair (K := K)) := by
  refine ⟨fun x => Or.inl rfl,?_,?_⟩
  · rintro x _ (rfl|rfl)
    · exact Or.inl rfl
    · exact Or.inr (inv_inv x).symm
  · rintro x _ _ (rfl|rfl) (rfl|rfl) <;> simp [inversePair]

def inverseSetoid (K : Type*) [Field K] : Setoid Kˣ := ⟨inversePair,inverse_equiv⟩
abbrev InverseClasses (K : Type*) [Field K] := Quotient (inverseSetoid K)
def invClass (x : Kˣ) : InverseClasses K := Quotient.mk _ x

theorem invClass_eq (x y : Kˣ) : invClass x = invClass y ↔ inversePair x y :=
  Quotient.eq

variable [Fintype K]

theorem square_unit_count :
    ∑ x : Kˣ, tick (x^2=1) = Nat.gcd 2 (Fintype.card K-1) := by
  have h := IsCyclic.card_powMonoidHom_ker (G := Kˣ) 2
  rw [Nat.card_eq_fintype_card (α := Kˣ),Fintype.card_units,Nat.gcd_comm] at h
  rw [← h]
  change tally (fun x : Kˣ => x^2=1) = Nat.card {x : Kˣ // x^2=1}
  rw [Nat.card_eq_fintype_card, tally_card,Fintype.card_subtype]
  congr 1
  ext x
  simp only [mem_filter]

-- Each element has weight one plus an extra copy for a fixed point.
theorem inverse_weight (z : InverseClasses K) :
    ∑ y : Kˣ, tick (invClass y = z) * (1 + tick (y^2=1)) = 2 := by
  induction z using Quotient.inductionOn with
  | _ x =>
    have he (y : Kˣ) :
        tick (invClass y = invClass x) * (1 + tick (y^2=1)) =
        tick (y=x) + tick (y=x⁻¹) := by
      have hi : invClass y = invClass x ↔ y=x ∨ y=x⁻¹ := by
        rw [eq_comm,invClass_eq]; rfl
      by_cases h : y=x
      · subst y
        have ht : x=x⁻¹ ↔ x^2=1 := by rw [eq_comm,inv_eq_iff_mul_eq_one,pow_two]
        simp [tick,ht]
      by_cases k : y=x⁻¹
      · subst y
        have hn : x^2 ≠ 1 := by
          rw [ne_eq,pow_two,← inv_eq_iff_mul_eq_one]
          exact h
        simp [tick,h,hn,hi]
      simp [tick,hi,h,k]
    change ∑ y : Kˣ, tick (invClass y = invClass x) * (1 + tick (y^2=1)) = 2
    simp only [he,sum_add_distrib,tick_unit]

theorem inverse_count :
    let t := Fintype.card K-1
    Nat.card (InverseClasses K) = (t + Nat.gcd 2 t)/2 := by
  have hz (y : Kˣ) : ∑ z : InverseClasses K, tick (invClass y = z) = 1 := by
    rw [sum_eq_single_of_mem (invClass y) (mem_univ _)]
    · simp [tick]
    · intro z _ h; simp [tick,Ne.symm h]
  have h := sum_congr (s₁ := univ) rfl (fun z : InverseClasses K => fun _ => inverse_weight z)
  rw [sum_comm] at h
  simp only [← sum_mul,hz,one_mul,sum_add_distrib,square_unit_count,sum_const,
    card_univ,smul_eq_mul,mul_one,Fintype.card_units] at h
  dsimp only
  rw [Nat.card_eq_fintype_card]
  omega

#print axioms inverse_equiv
#print axioms invClass_eq
#print axioms square_unit_count
#print axioms inverse_weight
#print axioms inverse_count

end ChebyshevLocal
