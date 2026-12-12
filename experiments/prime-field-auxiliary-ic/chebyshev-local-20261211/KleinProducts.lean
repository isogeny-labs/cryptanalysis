import KleinMasks

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem turn_product_cycle (q : Six K) :
    turnProducts q ↔ ∃ z : Kˣ, opp q 1 = ↑z * opp q 0 ∧
      opp q 2 = ↑z * opp q 1 ∧ opp q 0 = ↑z * opp q 2 := by
  apply exists_congr
  intro z
  constructor
  · intro h
    exact ⟨h 0,h 1,h 2⟩
  · rintro ⟨h₁,h₂,h₀⟩ i
    fin_cases i
    · exact h₁
    · exact h₂
    · exact h₀

theorem cycle_equations (a b c : K) (ha : a ≠ 0) (hb : b ≠ 0) :
    (∃ z : Kˣ, b = ↑z*a ∧ c = ↑z*b ∧ a = ↑z*c) ↔ b^2 = a*c ∧ a^2 = b*c := by
  constructor
  · rintro ⟨z,h₁,h₂,h₀⟩
    constructor
    · rw [h₂,h₁]; ring
    · calc
        a^2 = a*(↑z*c) := by rw [← h₀,sq]
        _ = b*c := by rw [h₁]; ring
  · rintro ⟨h₁,h₂⟩
    refine ⟨Units.mk0 (b/a) (div_ne_zero hb ha),?_⟩
    simp only [Units.val_mk0,div_mul_eq_mul_div,eq_div_iff ha]
    exact ⟨trivial,by rw [mul_comm c a,← h₁,sq],by rw [← h₂,sq]⟩

theorem cycle_cube_root (a b c : K) (ha : a ≠ 0) :
    (∃ z : Kˣ, b = ↑z*a ∧ c = ↑z*b ∧ a = ↑z*c) ↔
      ∃ z : K, z^3 = 1 ∧ b = z*a ∧ c = z^2*a := by
  constructor
  · rintro ⟨z,h₁,h₂,h₀⟩
    refine ⟨↑z,?_,h₁,by rw [h₂,h₁]; ring⟩
    apply mul_right_cancel₀ ha
    calc
      (z : K)^3*a = ↑z*c := by rw [h₂,h₁]; ring
      _ = 1*a := by rw [one_mul]; exact h₀.symm
  · rintro ⟨z,hz,rfl,rfl⟩
    have hn : z ≠ 0 := by intro h; simp [h] at hz
    refine ⟨Units.mk0 z hn,rfl,?_,?_⟩
    · simp only [Units.val_mk0]; ring
    · change a = z*(z^2*a)
      rw [← mul_assoc,← pow_succ',hz,one_mul]

theorem turn_equations (q : Six K) (hf : (positions q).card = 6) :
    turnProducts q ↔ (opp q 1)^2 = opp q 0 * opp q 2 ∧ (opp q 0)^2 = opp q 1 * opp q 2 := by
  have h := (six_iff_full q).mp hf
  rw [turn_product_cycle]
  exact cycle_equations _ _ _ (mul_ne_zero (h _) (h _)) (mul_ne_zero (h _) (h _))

theorem turn_cube_root (q : Six K) (hf : (positions q).card = 6) :
    turnProducts q ↔ ∃ z : K, z^3 = 1 ∧ opp q 1 = z*opp q 0 ∧ opp q 2 = z^2*opp q 0 := by
  have h := (six_iff_full q).mp hf
  rw [turn_product_cycle]
  exact cycle_cube_root _ _ _ (mul_ne_zero (h _) (h _))

theorem short_turn_products (q : Six K) (h : shortTurnMask (positions q)) :
    turnProducts q := by
  have hk : completePairs (positions q) = 0 := by
    rcases h with h|h
    · rw [card_eq_zero.mp h]; decide
    · exact h.2
  rw [← live_card,card_eq_zero] at hk
  have hz (i : Fin 3) : opp q i = 0 :=
    not_ne_iff.mp (mt (product_live q i).mpr (by simp [hk]))
  exact ⟨1,fun i => by simp [hz]⟩

theorem klein_criterion (q : Six K) :
    staysKlein q ↔ shortTurnMask (positions q) ∨ ((positions q).card = 6 ∧ turnProducts q) := by
  rw [stays_products]
  exact ⟨fun ⟨h,hp⟩ => h.imp_right (fun hf => ⟨hf,hp⟩),
    fun h => h.elim (fun hs => ⟨Or.inl hs,short_turn_products q hs⟩)
      (fun hf => ⟨Or.inr hf.1,hf.2⟩)⟩

#print axioms turn_product_cycle
#print axioms cycle_equations
#print axioms cycle_cube_root
#print axioms turn_equations
#print axioms turn_cube_root
#print axioms short_turn_products
#print axioms klein_criterion

end ChebyshevLocal
