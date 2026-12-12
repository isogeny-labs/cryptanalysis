import DiagonalAction

namespace ChebyshevLocal
variable {K : Type*} [Field K]

theorem common_pairs (g : Scales K) :
    let e := edgeWeights g
    e 5*e 0 = common g ∧ e 4*e 1 = common g ∧ e 3*e 2 = common g := by
  simp [edgeWeights,common,pow_two,mul_comm,mul_left_comm,mul_assoc]

theorem side_rescale (g : Scales K) (q : Six K) :
    sideProds (rescale g q) = (common g : K) • sideProds q := by
  obtain ⟨ha,_,hc⟩ := rescale_prods g q
  exact Prod.ext ha hc

theorem pivot_rescale (g : Scales K) (q : Six K) :
    pivotProd (rescale g q) = ↑(common g)*pivotProd q := (rescale_prods g q).2.1

theorem discriminant_scale (g : Scales K) (q : Six K) :
    discriminant (rescale g q) = (common g : K)^2 * discriminant q := by
  have h (v : Six K) :
      discriminant v = conic (v 5*v 0) (v 4*v 1) (v 3*v 2) := by
    unfold discriminant conic; ring
  obtain ⟨ha,hb,hc⟩ := rescale_prods g q
  rw [h,h,ha,hb,hc]
  unfold conic; ring

theorem same_triangle (q r : Six K) (hz : sameZeros q r) :
    Triangle (midMatrix r) ↔ Triangle (midMatrix q) := by
  unfold sameZeros at hz
  have he (i j : Idx) : midMatrix r i j = 0 ↔ midMatrix q i j = 0 := by
    fin_cases i <;> fin_cases j <;> simp [midMatrix,hollow,hz]
  simp only [Triangle, ne_eq, he]

theorem rank_rescale (h₂ : (2 : K) ≠ 0) (g : Scales K) (q : Six K) :
    midRank (rescale g q) = midRank q := by
  by_cases hq : q = 0
  · have he : rescale g q = q := by funext i; simp [hq,rescale]
    rw [he]
  have hz := rescale_zeros g q
  have hr : rescale g q ≠ 0 := by
    intro h
    exact hq (funext fun i => (hz i).mp (congrFun h i))
  unfold midRank
  rw [middle_criterion h₂ _ hr, middle_criterion h₂ _ hq, discriminant_scale,
    same_triangle _ _ hz]
  by_cases hd : discriminant q = 0
  · simp [hd]
  · rw [ite_eq_left (mul_ne_zero (pow_ne_zero 2 (common g).ne_zero) hd), ite_eq_left hd]

theorem square_rescale (h₂ : (2 : K) ≠ 0) (g : Scales K) (q : Six K) (c : Four K) (d : K) :
    couplingOp (rescale g q) c d ^ 2 = 0 ↔ couplingOp q c d ^ 2 = 0 := by
  obtain ⟨ha,hb,hc⟩ := rescale_prods g q
  rw [(coupling_powers h₂ _ _ _).1, (coupling_powers h₂ _ _ _).1, crossSum, ha,hb,hc,
    ← mul_add, ← mul_add, mul_eq_zero, or_iff_right (common g).ne_zero]
  rfl

variable [DecidableEq K]

theorem first_rescale (a b t : Kˣ) (h : a*b = t) (u v x : K) :
    changeFirst (↑a*u) (↑b*v) (↑t*x) = ↑a*changeFirst u v x := by
  subst t
  by_cases hv : v = 0
  · simp [hv,changeFirst]
  · simp [hv,changeFirst]
    field_simp

theorem overwrite_rescale (g : Scales K) (q : Six K) (p : K × K) :
    overwrite (rescale g q) ((common g : K) • p) = rescale g (overwrite q p) := by
  obtain ⟨ha,_,hc⟩ := common_pairs g
  funext i
  fin_cases i
  · rfl
  · rfl
  · rfl
  · exact first_rescale _ _ _ hc (q 3) (q 2) p.2
  · rfl
  · exact first_rescale _ _ _ ha (q 5) (q 0) p.1

theorem swap_rescale (g : Scales K) (q : Six K) :
    swapSix (rescale g q) = rescale g (swapSix q) := by
  rw [swapSix, side_rescale, pivot_rescale, switch_scale _ (common g).ne_zero, overwrite_rescale]
  rfl

#print axioms common_pairs
#print axioms side_rescale
#print axioms pivot_rescale
#print axioms discriminant_scale
#print axioms same_triangle
#print axioms rank_rescale
#print axioms square_rescale
#print axioms first_rescale
#print axioms overwrite_rescale
#print axioms swap_rescale

end ChebyshevLocal
