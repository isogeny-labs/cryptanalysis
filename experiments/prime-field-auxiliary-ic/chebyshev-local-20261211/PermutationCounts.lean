import CombinedClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [Fintype K]

theorem tick_unit (x : Kˣ) : ∑ y : Kˣ, tick (y=x) = 1 := by
  rw [sum_eq_single_of_mem x (mem_univ _)]
  · simp [tick]
  · intro y _ hy
    simp [tick,hy]

theorem cube_count :
    ∑ x : Kˣ, tick (x^3=1) = Nat.gcd 3 (Fintype.card K-1) := by
  have h := IsCyclic.card_powMonoidHom_ker (G := Kˣ) 3
  rw [Nat.card_eq_fintype_card (α := Kˣ),Fintype.card_units,Nat.gcd_comm] at h
  rw [← h]
  change tally (fun x : Kˣ => x^3=1) = Nat.card {x : Kˣ // x^3=1}
  rw [Nat.card_eq_fintype_card, tally_card,Fintype.card_subtype]
  congr 1
  ext x
  simp only [mem_filter]

theorem cyclic_count :
    ∑ l : Labels K, tick (cyclicLabel l) = Nat.gcd 3 (Fintype.card K-1) := by
  rw [Fintype.sum_prod_type, ← cube_count (K := K)]
  apply sum_congr rfl
  intro x _
  simp only [cyclicLabel,tick_mul,← sum_mul,tick_unit,one_mul]

theorem equal_count :
    ∑ l : Labels K, tick (l.1=1 ∧ l.2=1) = 1 := by
  rw [Fintype.sum_prod_type]
  simp_rw [tick_mul, ← mul_sum]
  simp only [tick_unit,mul_one]

theorem repeated_count :
    ∑ l : Labels K, (tick (l.1=1) + tick (l.2=1) + tick (l.1=l.2)) =
      3*(Fintype.card K-1) := by
  rw [Fintype.sum_prod_type]
  have hs (x : Kˣ) : ∑ y : Kˣ, tick (x=y) = 1 := by
    simp_rw [@eq_comm _ x]
    exact tick_unit x
  simp only [sum_add_distrib,hs,tick_unit,sum_const,card_univ,smul_eq_mul,← mul_sum,
    mul_one,Fintype.card_units]
  ring

theorem width_equations :
    let t := Fintype.card K-1
    widthCount K 1 = 1 ∧
    widthCount K 1 + 2*widthCount K 2 = Nat.gcd 3 t ∧
    3*widthCount K 1 + 3*widthCount K 3 = 3*t ∧
    widthCount K 1 + 2*widthCount K 2 + 3*widthCount K 3 + 6*widthCount K 6 = t^2 := by
  have h1 := sum_congr (s₁ := univ) rfl (fun l : Labels K => fun _ =>
    (label_partition l.1 l.2).1)
  have h2 := sum_congr (s₁ := univ) rfl (fun l : Labels K => fun _ =>
    (label_partition l.1 l.2).2.1)
  have h3 := sum_congr (s₁ := univ) rfl (fun l : Labels K => fun _ =>
    (label_partition l.1 l.2).2.2.1)
  have h4 := sum_congr (s₁ := univ) rfl (fun l : Labels K => fun _ =>
    (label_partition l.1 l.2).2.2.2)
  rw [repeated_count] at h3
  have hall : ∑ _l : Labels K, (1 : ℕ) = (Fintype.card K-1)^2 := by
    simp [Labels,Fintype.card_units,pow_two]
  simp only [sum_add_distrib,← mul_sum,width_sum,equal_count,cyclic_count,hall,one_mul] at h1 h2 h3 h4
  exact ⟨h1,h2,h3,h4⟩

theorem combined_distribution :
    let t := Fintype.card K-1
    let d := Nat.gcd 3 t
    widthCount K 1 = 1 ∧ widthCount K 2 = (d-1)/2 ∧
    widthCount K 3 = t-1 ∧ widthCount K 6 = (t^2 + 3 - (3*t + d))/6 ∧
    Nat.card (CombinedClasses K) = (t^2+3*t+2*d)/6 := by
  obtain ⟨h1,h2,h3,h4⟩ := width_equations (K := K)
  dsimp only
  rw [width_total]
  omega

#print axioms tick_unit
#print axioms cube_count
#print axioms cyclic_count
#print axioms equal_count
#print axioms repeated_count
#print axioms width_equations
#print axioms combined_distribution

end ChebyshevLocal
