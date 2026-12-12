import WeightCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
universe u
variable {K : Type u} [Field K]

def localDim (s : ℕ) (x : Four K) (v : CoeffData K) :=
  Module.rank K (LocalQuot (membership s x) (coupling v))

def residual (c : Four K) (d : K) : Cardinal.{u} :=
  if c ≠ 0 then 14 else if d ≠ 0 then 15 else 16

variable [Fintype K]

theorem higher_sum (h₂ : (2 : K) ≠ 0) (f : Cardinal.{u} → ℕ) (c : Four K) (d : K) :
    ∑ q : Six K, f (higherDim q c d) =
      let Q := Fintype.card K
      f (residual c d) + nFour Q*f 10 + nThree Q*f 11 + nTwo Q*f 12 := by
  have h (q : Six K) :
      f (higherDim q c d) = tick (midRank q = 0)*f (residual c d) +
        tick (midRank q = 4)*f 10 + tick (midRank q = 3)*f 11 + tick (midRank q = 2)*f 12 := by
    by_cases hq : q = 0
    · subst q
      rw [midRank_zero]
      rw [higherDim, ite_eq_right (not_not.mpr rfl)]
      unfold residual
      split_ifs <;> norm_num [tick]
    · have hr := middle_criterion h₂ q hq
      rw [higherDim, ite_eq_left hq]
      simp only [midRank, hr]
      split_ifs <;> norm_num [tick]
  simp_rw [h, sum_add_distrib, ← sum_mul]
  obtain ⟨h0,_,h2,h3,h4,_⟩ := rank_distribution h₂
  unfold rankCount tally at h0 h2 h3 h4
  rw [h0,h2,h3,h4,one_mul]

def byWeight (Q : ℕ) (f : Cardinal.{u} → ℕ) (z : Cardinal.{u}) (w : ℕ) : ℕ :=
  if w = 0 then f z + nFour Q*f 10 + nThree Q*f 11 + nTwo Q*f 12
  else if 2 < w then Q^6*f 6
  else if w = 1 then Q^6*f 8
  else Q^5*(f 8 + (Q-1)*f 7)

section Point
variable (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Four K)
  (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
include h₂ ht hx

theorem sparse_total (a : Four K) (c : Four K) (d : K)
    (f : Cardinal.{u} → ℕ) (e : Equiv.Perm Idx)
    (ha : a (e 0) ≠ 0) (hc : a (e 2) = 0) (hd : a (e 3) = 0) :
    ∑ q : Six K, f (localDim s x (a,q,c,d)) =
      byWeight (Fintype.card K) f (residual c d) (weight4 a) := by
  obtain ⟨r,hr⟩ := mix_index (K := K) (e 2) (e 3) (e.injective.ne (by decide))
  have h (q : Six K) : localDim s x (a,q,c,d) =
      if a (e 1)*q r = 0 then 8 else 7 := by
    unfold localDim
    rw [ordered_sparse h₂ s x ht hx _ (coupling_zero _ ) e
      (by rw [coupling_lin]; exact ha) (by rw [coupling_lin]; exact hc)
      (by rw [coupling_lin]; exact hd), coupling_lin, hr]
  simp_rw [h]
  rw [sum_entry r (fun b => f (if a (e 1)*b = 0 then 8 else 7)), weight_order a e ha hc hd]
  by_cases hb : a (e 1) = 0
  · simp [hb, byWeight, tick]
    ring
  · have hh (b : K) : f (if a (e 1)*b = 0 then 8 else 7) =
        (fun k => if k = 0 then f 8 else f 7) (tick (b ≠ 0)) := by
      by_cases hu : b = 0 <;> simp [tick, hb, hu]
    simp_rw [hh]
    rw [sum_ne_bit (K := K) (fun k => if k = 0 then f 8 else f 7)]
    simp [byWeight, tick, hb]

theorem fixed_linear (a : Four K) (c : Four K) (d : K) (f : Cardinal.{u} → ℕ) :
    ∑ q : Six K, f (localDim s x (a,q,c,d)) =
      byWeight (Fintype.card K) f (residual c d) (weight4 a) := by
  by_cases h0 : a = 0
  · subst a
    have h (q : Six K) : localDim s x (0,q,c,d) = ↑(higherDim q c d) := by
      let v : CoeffData K := (0,q,c,d)
      have he := coupling_layers v
      unfold localDim
      rw [zero_linear_classification h₂ s x ht hx _ (coupling_zero _)
        (by intro i; rw [coupling_lin]; rfl)]
      exact congrArg (fun z : Six K × Four K × K =>
        (↑(higherDim z.1 z.2.1 z.2.2) : Cardinal.{u})) he
    simp_rw [h]
    rw [higher_sum h₂, (weight_zero _).mpr rfl, byWeight, ite_eq_left rfl]
  have hn (q : Six K) : ∃ i, lin (coupling (a,q,c,d)) i ≠ 0 := by
    simp only [coupling_lin]
    exact Function.ne_iff.mp h0
  by_cases hw : 2 < weight4 a
  · have h (q : Six K) : localDim s x (a,q,c,d) = 6 := by
      unfold localDim
      rw [linear_classification h₂ s x ht hx _ (coupling_zero _) (hn q),
        ite_eq_left ((wide_weight _).mpr hw)]
    simp [h, byWeight, hw, show weight4 a ≠ 0 by omega, Six]
  · obtain ⟨e,ha,hc,hd⟩ := sparse_order _ (hn 0) (mt (wide_weight _).mp hw)
    simp only [coupling_lin] at ha hc hd
    exact sparse_total h₂ s x ht hx a c d f e ha hc hd

end Point

def bulk (Q : ℕ) (f : Cardinal.{u} → ℕ) :=
  let t := Q-1
  (4*t^3 + t^4)*Q^6*f 6 + 6*t^3*Q^5*f 7 + (4*t*Q^6 + 6*t^2*Q^5)*f 8 +
    nFour Q*f 10 + nThree Q*f 11 + nTwo Q*f 12

theorem fixed_higher (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Four K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
    (c : Four K) (d : K) (f : Cardinal.{u} → ℕ) :
    ∑ a : Four K, ∑ q : Six K, f (localDim s x (a,q,c,d)) =
      bulk (Fintype.card K) f + f (residual c d) := by
  simp_rw [fixed_linear h₂ s x ht hx]
  rw [sum_weight (byWeight (Fintype.card K) f (residual c d))]
  norm_num [bulk, byWeight]
  ring

#print axioms higher_sum
#print axioms sparse_total
#print axioms fixed_linear
#print axioms fixed_higher

end ChebyshevLocal
