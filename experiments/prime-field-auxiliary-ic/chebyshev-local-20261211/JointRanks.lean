import PlaneCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [Fintype K]

def joint (c : Four K) (d : K) (r : ℕ) :=
  tally (fun q : Six K => couplingOp q c d ^ 2 = 0 ∧ midRank q = r)

def complementCount (c : Four K) (d : K) (r : ℕ) :=
  tally (fun q : Six K => couplingOp q c d ^ 2 ≠ 0 ∧ midRank q = r)

theorem joint_complement (c : Four K) (d : K) (r : ℕ) :
    complementCount c d r = rankCount K r - joint c d r := by
  suffices complementCount c d r + joint c d r = rankCount K r by omega
  unfold complementCount joint rankCount tally
  rw [← sum_add_distrib]
  apply sum_congr rfl
  intro q _
  by_cases h : couplingOp q c d ^ 2 = 0 <;> simp [tick,h]

theorem joint_sum (h₂ : (2 : K) ≠ 0) (c : Four K) (d : K) (r : ℕ) :
    ∑ w : Edges K, tick (balanced w)*tick (midRank (packEdges w) = r) = joint c d r := by
  unfold joint tally
  rw [← Equiv.sum_comp packEdges (fun q : Six K => tick (couplingOp q c d ^ 2 = 0 ∧ midRank q = r))]
  apply sum_congr rfl
  intro w _
  rw [tick_mul, (coupling_powers h₂ _ _ _).1, cross_pack]
  rfl

theorem balanced_zero :
    ∑ w : Edges K, tick (balanced w)*tick (packEdges w = 0) = 1 := by
  have h (w : Edges K) : tick (balanced w)*tick (packEdges w = 0) = tick (packEdges w = 0) := by
    by_cases hw : packEdges w = 0
    · have hb : balanced w := by
        unfold balanced
        rw [← cross_pack, hw]
        simp [crossSum]
      simp [tick,hb]
    · simp [tick,hw]
  simp_rw [h]
  rw [Equiv.sum_comp packEdges (fun q : Six K => tick (q = 0)), sum_eq_single (0 : Six K)]
  · simp [tick]
  · intro q _ hq; simp [tick,hq]
  · simp

theorem joint_partition (h₂ : (2 : K) ≠ 0) (c : Four K) (d : K) :
    let Q := Fintype.card K
    let t := Q-1
    let z := 1+2*t
    joint c d 0 = 1 ∧ joint c d 1 = 0 ∧
    joint c d 2 + 1 + 4*t^3 = z^3 ∧
    joint c d 3 = 4*t^3 + rootCount K*t^4 ∧
    joint c d 4 + (z^3 + rootCount K*t^4) = singularTotal Q ∧
    joint c d 0 + joint c d 1 + joint c d 2 + joint c d 3 + joint c d 4 =
      tally (@singularEdges K _) := by
  have h := rank_partition h₂
  have h0 := sum_congr (s₁ := univ) rfl (fun w _ =>
    congrArg (tick (balanced w) * ·) (h w).1)
  have h1 := sum_congr (s₁ := univ) rfl (fun w _ =>
    congrArg (tick (balanced w) * ·) (h w).2.1)
  have h2 := sum_congr (s₁ := univ) rfl (fun w _ =>
    congrArg (tick (balanced w) * ·) (h w).2.2.1)
  have h3 := sum_congr (s₁ := univ) rfl (fun w _ =>
    congrArg (tick (balanced w) * ·) (h w).2.2.2.1)
  have h4 := sum_congr (s₁ := univ) rfl (fun w _ =>
    congrArg (tick (balanced w) * ·) (h w).2.2.2.2)
  simp only [mul_add, mul_one, mul_zero, sum_add_distrib, joint_sum h₂ c d, balanced_zero,
    sum_const_zero, balanced_total, balanced_singular h₂] at h0 h1 h2 h3 h4
  have hl := balanced_low h₂
  dsimp only
  rw [singular_count h₂]
  omega

theorem joint_distribution (hQ : Odd (Fintype.card K)) (c : Four K) (d : K) :
    let Q := Fintype.card K
    let t := Q-1
    let z := 1+2*t
    let k := rootCount K
    joint c d 0 = 1 ∧ joint c d 1 = 0 ∧
    joint c d 2 = z^3 - 4*t^3 - 1 ∧
    joint c d 3 = 4*t^3 + k*t^4 ∧
    joint c d 4 = 3*z*t^3 + t^4*(Q-2-k) := by
  obtain ⟨h0,h1,h2,h3,h4,_⟩ := joint_partition (odd_two hQ) c d
  refine ⟨h0,h1,by omega,h3,?_⟩
  have he := congrArg ((Fintype.card K-1)^4 * ·)
    (Nat.sub_add_cancel (root_bound (K := K)))
  rw [mul_add, mul_comm _ (rootCount K)] at he
  unfold singularTotal at h4
  dsimp only at h4
  omega


theorem joint_local (hQ : Odd (Fintype.card K)) (s : ℕ) (x : Four K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
    (c : Four K) (d : K) (r : ℕ) (hr : 2 ≤ r) (hu : r ≤ 4) :
    tally (fun q : Six K => couplingOp q c d ^ 2 = 0 ∧ q ≠ 0 ∧
      localDim s x (0,q,c,d) = ↑(14-r : ℕ)) = joint c d r := by
  unfold joint tally
  apply sum_congr rfl
  intro q _
  by_cases hq : q = 0
  · simp [hq, midRank_zero, show 0 ≠ r by omega]
  have hd : localDim s x (0,q,c,d) = ↑(14 - midRank q : ℕ) := by
    let v : CoeffData K := (0,q,c,d)
    have he := coupling_layers v
    unfold localDim
    rw [zero_linear_classification (odd_two hQ) s x ht hx _ (coupling_zero _)
      (by intro i; rw [coupling_lin]; rfl)]
    have hh := congrArg (fun z : Six K × Four K × K => higherDim z.1 z.2.1 z.2.2) he
    rw [show higherDim (quadPart (coupling v)) (cubicPart (coupling v))
      (quarticPart (coupling v)) = higherDim q c d from hh, higherDim, ite_eq_left hq]
    rfl
  have he : 14 - midRank q = 14 - r ↔ midRank q = r := by omega
  simp [hd, hq, he]

#print axioms joint_complement
#print axioms joint_sum
#print axioms balanced_zero
#print axioms joint_partition
#print axioms joint_distribution
#print axioms joint_local

end ChebyshevLocal
