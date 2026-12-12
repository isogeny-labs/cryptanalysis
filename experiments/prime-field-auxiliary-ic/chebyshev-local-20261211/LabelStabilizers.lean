import VariablePerms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def fixes (x : Labels K) (s : ThreePerm) := relabel s x = x
def cyclicLabel (x : Labels K) := x.2 = x.1^2 ∧ x.1^3 = 1

theorem trans_first (x y : Kˣ) : fixes (x,y) (permList 1) ↔ x = 1 := by
  change ((1/x,y/x) : Labels K) = (x,y) ↔ _
  rw [Prod.mk.injEq,div_eq_iff_eq_mul,div_eq_iff_eq_mul]
  exact ⟨fun h => mul_left_cancel ((mul_one y).trans h.2).symm,by rintro rfl; simp⟩

theorem trans_last (x y : Kˣ) : fixes (x,y) (permList 2) ↔ y = 1 := by
  change ((x/y,1/y) : Labels K) = (x,y) ↔ _
  rw [Prod.mk.injEq,div_eq_iff_eq_mul,div_eq_iff_eq_mul]
  exact ⟨fun h => mul_left_cancel ((mul_one x).trans h.1).symm,by rintro rfl; simp⟩

theorem trans_outer (x y : Kˣ) : fixes (x,y) (permList 3) ↔ x = y := by
  change ((y/1,x/1) : Labels K) = (x,y) ↔ _
  simp; tauto

theorem fixed_cycle (x y : Kˣ) : fixes (x,y) (permList 5) ↔ cyclicLabel (x,y) := by
  change ((y/x,1/x) : Labels K) = (x,y) ↔ y = x^2 ∧ x^3 = 1
  rw [Prod.mk.injEq,div_eq_iff_eq_mul,div_eq_iff_eq_mul,pow_succ x 2,pow_two]
  constructor
  · rintro ⟨rfl,h⟩; exact ⟨rfl,h.symm⟩
  · rintro ⟨rfl,h⟩; exact ⟨rfl,h.symm⟩

theorem fixed_inverse (z : Labels K) (s : ThreePerm) :
    fixes z s → fixes z s⁻¹ := by
  intro h
  unfold fixes at *
  calc
    relabel s⁻¹ z = relabel s⁻¹ (relabel s z) := by rw [h]
    _ = z := by rw [relabel_mul,mul_inv_cancel,relabel_one]

theorem fixed_other_cycle (x y : Kˣ) : fixes (x,y) (permList 4) ↔ cyclicLabel (x,y) := by
  rw [← fixed_cycle]
  have he : permList 4 = (permList 5)⁻¹ := by
    ext i; fin_cases i <;> rfl
  rw [he]
  exact ⟨fun h => by simpa using fixed_inverse _ _ h, fixed_inverse _ _⟩

theorem stabilizer_formula (x y : Kˣ) :
    tally (fixes (x,y)) =
    1 + tick (x=1) + tick (y=1) + tick (x=y) + 2*tick (cyclicLabel (x,y)) := by
  let e := Equiv.ofBijective permList perm_bijective
  unfold tally
  rw [← Equiv.sum_comp e (fun s => tick (fixes (x,y) s))]
  change ∑ i : Fin 6, tick (fixes (x,y) (permList i)) = _
  have h0 : tick (fixes (x,y) (permList 0)) = 1 := ite_eq_left (relabel_one _)
  rw [Fin.sum_univ_succ,Fin.sum_univ_succ,Fin.sum_univ_succ,Fin.sum_univ_succ,
    Fin.sum_univ_succ,Fin.sum_univ_succ]
  simp [h0, trans_first, trans_last, trans_outer, fixed_cycle, fixed_other_cycle]
  ring

def labelSize (x : Labels K) := Nat.card {y : Labels K // peers x y}

def labelMap (x : Labels K) (s : ThreePerm) : {y : Labels K // peers x y} :=
  ⟨relabel s x,s,rfl⟩

theorem label_fiber (x : Labels K) (y : {y : Labels K // peers x y}) :
    Nat.card {s // labelMap x s = y} = tally (fixes x) := by
  have hc : tally (fixes x) = Nat.card {s // fixes x s} := by
    rw [tally_card,Nat.card_eq_fintype_card,Fintype.card_subtype]
  rw [hc]
  obtain ⟨y,s,rfl⟩ := y
  symm
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (Equiv.mulRight s) ?_
  intro t
  rw [Subtype.ext_iff]
  change relabel t x = x ↔ relabel (t*s) x = relabel s x
  rw [← relabel_mul]
  refine ⟨fun h => by rw [h],fun h => ?_⟩
  have he := congrArg (relabel s⁻¹) h
  simpa only [relabel_mul,mul_assoc,mul_inv_cancel,mul_one,relabel_one] using he

theorem label_size_mul [Fintype K] (x : Labels K) :
    labelSize x * tally (fixes x) = 6 := by
  have h := card_fibers (labelMap x) _ (label_fiber x)
  unfold labelSize
  rw [← h, Nat.card_eq_fintype_card, Fintype.card_perm]
  decide

theorem cycle_shape (x y : Kˣ) (h : cyclicLabel (x,y)) :
    (x=1 ∧ y=1) ∨ (x≠1 ∧ y≠1 ∧ x≠y) := by
  change y = x^2 ∧ x^3 = 1 at h
  obtain ⟨rfl,h⟩ := h
  by_cases hx : x = 1
  · simp [hx]
  right
  refine ⟨hx,fun he => hx ?_,fun he => hx ?_⟩
  · rwa [pow_succ,he,one_mul] at h
  · rw [pow_two] at he
    exact mul_left_cancel ((mul_one x).trans he).symm

variable [Fintype K]

theorem label_partition (x y : Kˣ) :
    let n := labelSize (x,y)
    tick (n=1) = tick (x=1 ∧ y=1) ∧
    tick (n=1) + tick (n=2) = tick (cyclicLabel (x,y)) ∧
    3*tick (n=1) + tick (n=3) = tick (x=1) + tick (y=1) + tick (x=y) ∧
    tick (n=1) + tick (n=2) + tick (n=3) + tick (n=6) = 1 := by
  have hm := label_size_mul (x,y)
  rw [stabilizer_formula] at hm
  dsimp only
  by_cases hc : cyclicLabel (x,y)
  · rcases cycle_shape x y hc with ⟨hx,hy⟩|⟨hx,hy,hz⟩
    · subst x y; simp [tick,hc] at hm ⊢; split_ifs <;> omega
    · simp [tick,hc,hx,hy,hz] at hm ⊢; split_ifs <;> omega
  · have h : ¬(x=1 ∧ y=1) := by rintro ⟨rfl,rfl⟩; exact hc (by simp [cyclicLabel])
    by_cases hx : x=1
    · subst x
      have hy : y ≠ 1 := fun he => h ⟨rfl,he⟩
      simp [tick,hy,Ne.symm hy,hc] at hm ⊢
      split_ifs <;> omega
    by_cases hy : y=1
    · subst y
      simp [tick,hx,hc] at hm ⊢
      split_ifs <;> omega
    by_cases he : x=y
    · subst y
      simp [tick,hx,hc] at hm ⊢
      split_ifs <;> omega
    · simp [tick,hx,hy,he,hc] at hm ⊢
      split_ifs <;> omega

#print axioms trans_first
#print axioms trans_last
#print axioms trans_outer
#print axioms fixed_cycle
#print axioms fixed_inverse
#print axioms fixed_other_cycle
#print axioms stabilizer_formula
#print axioms label_fiber
#print axioms label_size_mul
#print axioms cycle_shape
#print axioms label_partition

end ChebyshevLocal
