import Couplings

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
universe u
variable {K : Type u} [Field K]

def weight4 (a : Four K) := ∑ i, tick (a i ≠ 0)

theorem wide_weight (v : CoeffData K) : Wide (coupling v) ↔ 2 < weight4 v.1 := by
  change _ ↔ 2 < tally (fun i => v.1 i ≠ 0)
  rw [tally_card, two_lt_card_iff]
  simp only [Wide, coupling_lin, mem_filter, mem_univ, true_and]
  exact ⟨fun ⟨i,j,k,a,b,c,d,e,f⟩ => ⟨i,j,k,d,e,f,a,b,c⟩,
    fun ⟨i,j,k,a,b,c,d,e,f⟩ => ⟨i,j,k,d,e,f,a,b,c⟩⟩

theorem weight_zero (a : Four K) : weight4 a = 0 ↔ a = 0 := by
  simp [weight4, tick, funext_iff]

theorem weight_order (a : Four K) (e : Equiv.Perm Idx)
    (ha : a (e 0) ≠ 0) (hc : a (e 2) = 0) (hd : a (e 3) = 0) :
    weight4 a = 1 + tick (a (e 1) ≠ 0) := by
  unfold weight4
  rw [← Equiv.sum_comp e (fun i => tick (a i ≠ 0)), Fin.sum_univ_four]
  simp [tick, ha, hc, hd]

variable [Fintype K]

theorem sum_ne_bit (f : ℕ → ℕ) :
    ∑ x : K, f (tick (x ≠ 0)) = f 0 + (Fintype.card K - 1)*f 1 := by
  have h (x : K) : f (tick (x ≠ 0)) = tick (x = 0)*f 0 + tick (x ≠ 0)*f 1 := by
    by_cases hx : x = 0 <;> simp [tick,hx]
  simp_rw [h, sum_add_distrib, ← sum_mul, count_ne]
  simp [tick]

def fourEquiv : (K × K × K × K) ≃ Four K where
  toFun x := ![x.1,x.2.1,x.2.2.1,x.2.2.2]
  invFun a := (a 0,a 1,a 2,a 3)
  left_inv _ := rfl
  right_inv a := by funext i; fin_cases i <;> rfl

theorem sum_weight (f : ℕ → ℕ) :
    ∑ a : Four K, f (weight4 a) =
    let t := Fintype.card K - 1
    f 0 + 4*t*f 1 + 6*t^2*f 2 + 4*t^3*f 3 + t^4*f 4 := by
  rw [← Equiv.sum_comp fourEquiv (fun a => f (weight4 a))]
  have h (x y z w : K) : weight4 (fourEquiv (x,y,z,w)) =
      tick (x ≠ 0) + tick (y ≠ 0) + tick (z ≠ 0) + tick (w ≠ 0) := by
    rw [weight4, Fin.sum_univ_four]
    rfl
  simp only [Fintype.sum_prod_type, h]
  let grow := fun (g : ℕ → ℕ) (n : ℕ) => g n + (Fintype.card K - 1)*g (n+1)
  have expand (g : ℕ → ℕ) (n : ℕ) :
      ∑ x : K, g (n + tick (x ≠ 0)) = grow g n := by
    simpa using sum_ne_bit (K := K) (fun k => g (n+k))
  simp only [expand, sum_ne_bit]
  unfold grow
  norm_num
  ring

omit [Field K] in
theorem sum_entry (r : Fin 6) (f : K → ℕ) :
    ∑ q : Six K, f (q r) = Fintype.card K ^ 5 * ∑ b, f b := by
  let e := Equiv.funSplitAt r K
  rw [← Equiv.sum_comp e.symm (fun q => f (q r)), Fintype.sum_prod_type]
  have h (x : K) (y : {i : Fin 6 // i ≠ r} → K) : e.symm (x,y) r = x := by
    exact congrArg Prod.fst (e.apply_symm_apply (x,y))
  simp [h, Fintype.card_subtype_compl, mul_sum]

#print axioms wide_weight
#print axioms weight_zero
#print axioms weight_order
#print axioms sum_ne_bit
#print axioms sum_weight
#print axioms sum_entry

end ChebyshevLocal
