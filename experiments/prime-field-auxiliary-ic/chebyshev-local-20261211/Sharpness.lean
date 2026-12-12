import LocalDimension

/-! Sharpness of the local rank bound, with unrestricted higher terms. -/
noncomputable section
namespace ChebyshevLocal
open MvPolynomial
variable {K : Type*} [Field K]

abbrev lin (g : Pol K) (i : Idx) := constantCoeff (pderiv i g)

def Wide (g : Pol K) : Prop :=
  ∃ i j k, i ≠ j ∧ i ≠ k ∧ j ≠ k ∧ lin g i ≠ 0 ∧ lin g j ≠ 0 ∧ lin g k ≠ 0

/-- Split off one variable from each nonconstant monomial. -/
theorem split_poly (p : Pol K) :
    ∃ a : Idx → Pol K, p = C (constantCoeff p) + ∑ i, X i * a i := by
  induction p using MvPolynomial.induction_on with
  | C a => exact ⟨0, by simp⟩
  | add p q hp hq =>
    obtain ⟨a, ha⟩ := hp
    obtain ⟨b, hb⟩ := hq
    refine ⟨a+b, ?_⟩
    simp only [map_add, Pi.add_apply, mul_add, Finset.sum_add_distrib]
    linear_combination ha + hb
  | mul_X p i _ =>
    refine ⟨fun j => if j = i then p else 0, ?_⟩
    simp [mul_comm]

theorem split_lin (p : Pol K) (a : Idx → Pol K)
    (h : p = C (constantCoeff p) + ∑ i, X i * a i) (i : Idx) :
    lin p i = constantCoeff (a i) := by
  apply_fun (fun q => lin q i) at h
  simpa [lin, map_sum, smul_eq_mul, Pi.single_apply, apply_ite] using h

theorem split_pair (p : Pol K) (a : Idx → Pol K)
    (h : p = C (constantCoeff p) + ∑ i, X i * a i) (i j : Idx) :
    constantCoeff (pderiv i (pderiv j p)) = lin (a j) i + lin (a i) j := by
  apply_fun (fun q => constantCoeff (pderiv i (pderiv j q))) at h
  simp only [map_add, map_sum, pderiv_mul, pderiv_C, zero_add, map_mul,
    constantCoeff_X, zero_mul, Finset.sum_add_distrib] at h
  simpa [lin, Pi.single_apply, apply_ite] using h

theorem wide_perm (g : Pol K) (hw : Wide g) :
    ∃ e : Equiv.Perm Idx, lin g (e 0) ≠ 0 ∧ lin g (e 1) ≠ 0 ∧ lin g (e 2) ≠ 0 := by
  obtain ⟨i,j,k,hij,hik,hjk,hi,hj,hk⟩ := hw
  have hcard : ({i,j,k} : Finset Idx).card < (Finset.univ : Finset Idx).card := by
    simp [hij,hik,hjk,Idx]
  obtain ⟨d,_,hd⟩ := Finset.exists_mem_notMem_of_card_lt_card hcard
  simp only [Finset.mem_insert, Finset.mem_singleton, not_or] at hd
  let f : Idx → Idx := ![i,j,k,d]
  have hf : Function.Injective f := by
    intro a b
    fin_cases a <;> fin_cases b <;> simp [f, hij, hik, hjk, hd, Ne.symm hij, Ne.symm hik,
      Ne.symm hjk, Ne.symm hd.1, Ne.symm hd.2.1, Ne.symm hd.2.2]
  exact ⟨Equiv.ofBijective f ((Fintype.bijective_iff_injective_and_card _).mpr ⟨hf, rfl⟩),
    hi,hj,hk⟩

section Cubics
variable {A : Type*} [CommRing A]

theorem kill_unit {u p : A} (hu : IsUnit u) (hp : u * p = 0) : p = 0 :=
  hu.mul_left_cancel (by rwa [mul_zero])

/-- Eliminate the third scaled variable, square, and multiply by the fourth.
The coefficient of the fourth variable need not be a unit. -/
theorem kill_three (a b c d t : A) (h₂ : IsUnit (2 : A))
    (ha : a^2 = 0) (hb : b^2 = 0) (hc : c^2 = 0) (hd : d^2 = 0)
    (he : a + b + c + d*t = 0) :
    a*b*c = 0 ∧ a*b*d = 0 ∧ a*c*d = 0 ∧ b*c*d = 0 := by
  have hab : a*b*d = 0 := by
    apply kill_unit h₂
    linear_combination d*(a+b+d*t-c)*he + d*hc - d*ha - d*hb - t*(2*a+2*b+d*t)*hd
  refine ⟨?_, hab, ?_, ?_⟩
  · linear_combination a*b*he - b*ha - a*hb - t*hab
  · linear_combination a*d*he - d*ha - hab - a*t*hd
  · linear_combination b*d*he - d*hb - hab - b*t*hd

theorem cubic_zero (y u : Idx → A) (h₂ : IsUnit (2 : A))
    (hy : ∀ i, y i ^ 2 = 0) (he : ∑ i, y i * u i = 0)
    (hu : IsUnit (u 0)) (hv : IsUnit (u 1)) (hw : IsUnit (u 2)) (i j k : Idx) :
    y i * y j * y k = 0 := by
  rw [Fin.sum_univ_four] at he
  obtain ⟨p,q,r,s⟩ := kill_three _ _ _ _ _ h₂
    (by rw [mul_pow, hy, zero_mul]) (by rw [mul_pow, hy, zero_mul])
    (by rw [mul_pow, hy, zero_mul]) (hy 3) he
  have h1 : y 0 * y 1 * y 2 = 0 := by
    apply kill_unit ((hu.mul hv).mul hw)
    convert p using 1
    ring
  have h2 : y 0 * y 1 * y 3 = 0 := by
    apply kill_unit (hu.mul hv)
    convert q using 1
    ring
  have h3 : y 0 * y 2 * y 3 = 0 := by
    apply kill_unit (hu.mul hw)
    convert r using 1
    ring
  have h4 : y 1 * y 2 * y 3 = 0 := by
    apply kill_unit (hv.mul hw)
    convert s using 1
    ring
  have hr (l m : Idx) : y l * (y l * y m) = 0 := by rw [← mul_assoc, ← sq, hy, zero_mul]
  simp only [mul_assoc] at h1 h2 h3 h4
  fin_cases i <;> fin_cases j <;> fin_cases k <;>
    simp [mul_comm, mul_left_comm, mul_assoc, ← sq, hy, hr, h1, h2, h3, h4]

  all_goals rwa [mul_left_comm]

end Cubics

abbrev SqQ (g : Pol K) := LocalQuot (squares K) g
def inc (g : Pol K) : Pol K →+* SqQ g :=
  (Ideal.Quotient.mk (localIdeal (squares K) g)).comp (algebraMap (Pol K) (AtPoint K))

theorem inc_zero (g p : Pol K) (hp : p ∈ equations (squares K) g) :
    inc g p = 0 :=
  Ideal.Quotient.eq_zero_iff_mem.mpr (Ideal.mem_map_of_mem _ hp)

theorem inc_sq (g : Pol K) (i : Idx) : inc g (X i) ^ 2 = 0 := by
  rw [← map_pow]
  exact inc_zero g (squares K i) (Ideal.subset_span (Set.mem_insert_of_mem _ (Set.mem_range_self i)))

theorem inc_unit (g p : Pol K) (hp : constantCoeff p ≠ 0) : IsUnit (inc g p) :=
  (IsLocalization.map_units (AtPoint K) (⟨p,hp⟩ : denoms K)).map (Ideal.Quotient.mk _)

theorem two_unit (g : Pol K) (h₂ : (2 : K) ≠ 0) : IsUnit (2 : SqQ g) := by
  simpa only [map_ofNat] using inc_unit g (C 2) (by rwa [constantCoeff_C])

section Eval
variable {A : Type*} [CommRing A] (f : Pol K →+* A)

theorem eval_cubics (g : Pol K) (hg : constantCoeff g = 0)
    (h₂ : IsUnit (2 : A)) (hw : Wide g)
    (hs : ∀ l, f (X l) ^ 2 = 0) (hz : f g = 0)
    (unit : ∀ p : Pol K, constantCoeff p ≠ 0 → IsUnit (f p)) (i j k : Idx) :
    f (X i) * f (X j) * f (X k) = 0 := by
  obtain ⟨a,ha⟩ := split_poly g
  obtain ⟨e,h0,h1,h2⟩ := wide_perm g hw
  have hu (l : Idx) (hl : lin g l ≠ 0) : IsUnit (f (a l)) :=
    unit _ (by rwa [← split_lin g a ha l])
  have he : ∑ l, f (X (e l)) * f (a (e l)) = 0 := by
    rw [hg, map_zero, zero_add] at ha
    have hz := (congrArg f ha.symm).trans hz
    rw [map_sum] at hz
    simp only [map_mul] at hz
    exact (Equiv.sum_comp e (fun l => f (X l) * f (a l))).trans hz
  simpa only [Equiv.apply_symm_apply] using cubic_zero (fun l => f (X (e l))) (fun l => f (a (e l)))
    h₂ (fun l => hs _) he (hu _ h0) (hu _ h1) (hu _ h2)
    (e.symm i) (e.symm j) (e.symm k)

theorem reduce_pair (hcub : ∀ i j k, f (X i) * f (X j) * f (X k) = 0)
    (i j : Idx) (p : Pol K) :
    f (X i) * f (X j) * f p =
      f (X i) * f (X j) * f (C (constantCoeff p)) := by
  obtain ⟨b,hb⟩ := split_poly p
  rw [congrArg (f) hb]
  rw [map_add, map_sum, mul_add, Finset.mul_sum, add_eq_left]
  apply Finset.sum_eq_zero
  intro k _
  rw [map_mul, ← mul_assoc, hcub, zero_mul]

theorem kill_jet_kernel (h₂ : IsUnit (2 : A)) (hs : ∀ i, f (X i) ^ 2 = 0)
    (hcub : ∀ i j k, f (X i) * f (X j) * f (X k) = 0)
    (p : Pol K) (hp : jet p = 0) : f p = 0 := by
  obtain ⟨a,ha⟩ := split_poly p
  have hc : constantCoeff p = 0 := congrFun hp (.inl none)
  have hl (i : Idx) : constantCoeff (a i) = 0 := by
    rw [← split_lin p a ha i]
    exact congrFun hp (.inl (some i))
  have pair (i j : Idx) (h : i < j) : lin (a j) i + lin (a i) j = 0 := by
    rw [← split_pair p a ha]
    exact congrFun hp (.inr ⟨(i,j),h⟩)
  let term (i j : Idx) := f (X i) * f (X j) * f (C (lin (a i) j))
  have he : f p = ∑ i, ∑ j, term i j := by
    rw [hc, map_zero, zero_add] at ha
    rw [ha, map_sum]
    apply Finset.sum_congr rfl
    intro i _
    obtain ⟨b,hb⟩ := split_poly (a i)
    have hd := split_lin (a i) b hb
    rw [hl, map_zero, zero_add] at hb
    rw [map_mul, hb, map_sum, Finset.mul_sum]
    apply Finset.sum_congr rfl
    intro j _
    unfold term
    rw [map_mul, ← mul_assoc, reduce_pair f hcub, hd]
  apply kill_unit h₂
  rw [two_mul, he]
  conv => lhs; rhs; rw [Finset.sum_comm]
  rw [← Finset.sum_add_distrib]
  apply Finset.sum_eq_zero
  intro i _
  rw [← Finset.sum_add_distrib]
  apply Finset.sum_eq_zero
  intro j _
  by_cases h : i = j
  · subst j
    simp [term, ← sq, hs]
  have hz : lin (a i) j + lin (a j) i = 0 := by
    rcases lt_or_gt_of_ne h with h | h
    · rw [add_comm, pair _ _ h]
    · exact pair _ _ h
  unfold term
  rw [mul_comm (f (X j)) (f (X i)), ← mul_add, ← map_add, ← map_add, hz,
    map_zero, map_zero, mul_zero]

end Eval

theorem full_action (g : Pol K) (h₂ : (2 : K) ≠ 0) (hw : Wide g) :
    LinearMap.ker (action g) = ⊥ := by
  obtain ⟨i,j,k,hij,hik,hjk,hi,hj,hk⟩ := hw
  apply eq_bot_iff.mpr
  rintro ⟨a,b⟩ hv
  rw [Submodule.mem_bot]
  change action g (a,b) = 0 at hv
  have hc : lin g i * a = 0 := congrFun hv (.inl (some i))
  have ha := (mul_eq_zero.mp hc).resolve_left hi
  subst a
  have aux (l m : Idx) (hl : l < m) : lin g m * b l + lin g l * b m = 0 := by
    simpa [lin, action, actionValue] using congrFun hv (.inr ⟨(l,m),hl⟩)
  have pair (l m : Idx) (hl : l ≠ m) : lin g m * b l + lin g l * b m = 0 := by
    rcases lt_or_gt_of_ne hl with h|h
    · exact aux l m h
    · rw [add_comm, aux m l h]
  have bi : b i = 0 := by
    apply mul_left_cancel₀ (mul_ne_zero (mul_ne_zero h₂ hj) hk)
    rw [mul_zero]
    linear_combination lin g k * pair i j hij + lin g j * pair i k hik - lin g i * pair j k hjk
  have hb : b = 0 := by
    funext l
    by_cases h : i = l
    · exact h ▸ bi
    have ht := pair i l h
    rw [bi, mul_zero, zero_add] at ht
    exact (mul_eq_zero.mp ht).resolve_left hi
  rw [hb]
  rfl

theorem deficient_action (g : Pol K) (hw : ¬ Wide g) :
    LinearMap.ker (action g) ≠ ⊥ := by
  have aux (b : Idx → K) (hb : b ≠ 0)
      (hp : ∀ i j, i ≠ j → lin g j * b i + lin g i * b j = 0) :
      LinearMap.ker (action g) ≠ ⊥ := by
    intro he
    have hz : (0,b) ∈ LinearMap.ker (action g) := by
      rw [LinearMap.mem_ker]
      funext t
      rcases t with (_|l) | ⟨⟨i,j⟩,h⟩
      · rfl
      · simp [action, actionValue]
      · simpa [action, actionValue, lin] using hp i j h.ne
    rw [he, Submodule.mem_bot] at hz
    exact hb (congrArg Prod.snd hz)
  by_cases h : ∃ k, lin g k ≠ 0
  · obtain ⟨k,hk⟩ := h
    apply aux (fun i => if i = k then -lin g i else lin g i)
    · intro he
      have hh := congrFun he k
      simp [hk] at hh
    intro i j hij
    by_cases hi : i = k
    · subst i
      simp [hij.symm]
      ring
    by_cases hj : j = k
    · subst j
      simp [hi]
      ring
    simp only [ite_eq_right hi, ite_eq_right hj]
    by_cases h0 : lin g i = 0
    · simp [h0]
    have hz : lin g j = 0 := by
      by_contra h1
      exact hw ⟨i,j,k,hij,hi,hj,h0,h1,hk⟩
    simp [hz]
  · push Not at h
    exact aux (fun _ => 1) (by intro e; simpa using congrFun e 0)
      (by intro i j _; simp [h])

theorem target_formula (g : Pol K) :
    Module.finrank K (Target g) = 6 + Module.finrank K (LinearMap.ker (action g)) := by
  have h := (action g).finrank_range_add_finrank_ker
  have t := (LinearMap.range (action g)).finrank_quotient_add_finrank
  rw [jet_dim] at t
  have hl : Module.finrank K (Low K) = 5 := by
    simp [Low, Idx, Module.finrank_prod, Module.finrank_fintype_fun_eq_card]
  rw [hl] at h
  unfold Target
  omega

theorem strict_rank (g : Pol K) (hg : constantCoeff g = 0) (hw : ¬Wide g) :
    7 ≤ Module.rank K (SqQ g) := by
  have h : Module.finrank K (LinearMap.ker (action g)) ≠ 0 :=
    mt Submodule.finrank_eq_zero.mp (deficient_action g hw)
  have ht : 7 ≤ Module.finrank K (Target g) := by rw [target_formula]; omega
  obtain ⟨F,hF,_⟩ := square_surjection g hg
  apply le_trans _ (LinearMap.rank_le_of_surjective F hF)
  rw [← Module.finrank_eq_rank]
  exact_mod_cast ht

theorem low_surjective : Function.Surjective (low (K := K)) := by
  intro v
  let t : Jet K := fun s => match s with
    | .inl none => v.1
    | .inl (some i) => v.2 i
    | .inr _ => 0
  obtain ⟨p,hp⟩ := jet_surjective t
  refine ⟨p,Prod.ext ?_ ?_⟩
  · exact congrFun hp (.inl none)
  · funext i
    exact congrFun hp (.inl (some i))

set_option maxHeartbeats 400000 in
theorem local_kill (g : Pol K) (hg : constantCoeff g = 0)
    (h₂ : (2 : K) ≠ 0) (hw : Wide g) (p : Pol K) (hp : jet p = 0) :
    inc g p = 0 :=
  kill_jet_kernel (A := SqQ g) (inc g) (two_unit g h₂) (inc_sq g)
    (eval_cubics (A := SqQ g) (inc g) g hg (two_unit g h₂) hw (inc_sq g)
      (inc_zero g g (Ideal.subset_span (Set.mem_insert g _))) (inc_unit g)) p hp

theorem reverse_kernel (g : Pol K) (hg : constantCoeff g = 0)
    (h₂ : (2 : K) ≠ 0) (hw : Wide g) :
    LinearMap.ker (projection g) ≤ LinearMap.ker (toLocal (squares K) g) := by
  intro p hp
  have h : jet p ∈ LinearMap.range (action g) :=
    (Submodule.Quotient.mk_eq_zero _).mp hp
  obtain ⟨v,hv⟩ := h
  obtain ⟨q,rfl⟩ := low_surjective v
  have hz : jet (p - g*q) = 0 := by rw [map_sub, jet_mul g q hg, hv, sub_self]
  have he := local_kill g hg h₂ hw _ hz
  have hzero := inc_zero g (g*q) (Ideal.mul_mem_right _ _ (Ideal.subset_span (Set.mem_insert g _)))
  rw [map_sub, hzero, sub_zero] at he
  exact he

theorem clear_fraction {A : Type*} [CommRing A] (f : Pol K →+* A)
    (p b d : Pol K) (z : A) (h : z * f d = f p) (e : f b * f d = 1) :
    f (p*b) = z := by
  rw [map_mul, ← h, mul_assoc, mul_comm (f d), e, mul_one]

theorem local_surjective (g : Pol K) (hg : constantCoeff g = 0)
    (h₂ : (2 : K) ≠ 0) (hw : Wide g) : Function.Surjective (toLocal (squares K) g) := by
  intro z
  obtain ⟨w,rfl⟩ := Ideal.Quotient.mk_surjective z
  obtain ⟨⟨p,d⟩,hd⟩ := IsLocalization.surj (denoms K) w
  let q := Ideal.Quotient.mk (localIdeal (squares K) g)
  have h : q w * inc g d.val = inc g p := by
    rw [← show q (algebraMap (Pol K) (AtPoint K) d.val) = inc g d.val by rfl,
      ← map_mul]
    exact congrArg q hd
  obtain ⟨b,hb⟩ := invert_jet d.val 1 d.property
  rw [mul_one] at hb
  have e := local_kill g hg h₂ hw (b*d.val - 1) (by rw [map_sub, hb, sub_self])
  rw [map_sub, map_mul, map_one, sub_eq_zero] at e
  refine ⟨p*b, ?_⟩
  change inc g (p*b) = q w
  exact clear_fraction (A := SqQ g) (inc g) p b d.val (q w) h e

theorem sharp_rank (g : Pol K) (hg : constantCoeff g = 0)
    (h₂ : (2 : K) ≠ 0) (hw : Wide g) :
    Module.rank K (SqQ g) = 6 := by
  obtain ⟨F,hF,_⟩ := descend (projection g) (toLocal (squares K) g)
    (local_surjective g hg h₂ hw) (reverse_kernel g hg h₂ hw)
  apply le_antisymm _ (square_rank g hg)
  apply le_trans (LinearMap.rank_le_of_surjective F hF)
  rw [← Module.finrank_eq_rank, target_formula,
    Submodule.finrank_eq_zero.mpr (full_action g h₂ hw)]
  simp

theorem chebyshev_sharp (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Idx → K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
    (g : Pol K) (hg : constantCoeff g = 0) :
    Module.rank K (LocalQuot (membership s x) g) = 6 ↔ Wide g := by
  unfold LocalQuot
  rw [local_squares _ g (translated_factor h₂ s x ht hx)]
  refine ⟨?_, sharp_rank g hg h₂⟩
  intro h
  by_contra hw
  have hh := strict_rank g hg hw
  change Module.rank K (SqQ g) = 6 at h
  rw [h] at hh
  norm_num at hh

local instance : Fact (Nat.Prime 7) := ⟨by decide⟩

theorem sharp7 :
    Module.rank (ZMod 7) (LocalQuot (membership 3 point7) coupling7) = 6 := by
  apply (chebyshev_sharp (K := ZMod 7) (by decide) 3 point7
    (by intro i; fin_cases i <;> decide) (by intro i; fin_cases i <;> decide)
    coupling7 (by simp [coupling7])).mpr
  refine ⟨0,1,2,by decide,by decide,by decide,?_⟩
  simp [lin, coupling7, smul_eq_mul]

def sparse7 : Pol (ZMod 7) := X 0 + X 1 + X 2 * X 3

theorem strict7 :
    7 ≤ Module.rank (ZMod 7) (LocalQuot (membership 3 point7) sparse7) := by
  unfold LocalQuot
  rw [local_squares _ sparse7 (translated_factor (K := ZMod 7) (by decide) 3 point7
    (by intro i; fin_cases i <;> decide) (by intro i; fin_cases i <;> decide))]
  apply strict_rank sparse7 (by simp [sparse7])
  have support (i : Idx) (hi : lin sparse7 i ≠ 0) : i = 0 ∨ i = 1 := by
    fin_cases i <;> simp_all [lin, sparse7, smul_eq_mul]
  rintro ⟨i,j,k,hij,hik,hjk,hi,hj,hk⟩
  have hi := support i hi
  have hj := support j hj
  have hk := support k hk
  grind

#print axioms split_poly
#print axioms split_lin
#print axioms split_pair
#print axioms wide_perm
#print axioms kill_unit
#print axioms kill_three
#print axioms cubic_zero
#print axioms inc_zero
#print axioms inc_sq
#print axioms inc_unit
#print axioms two_unit
#print axioms eval_cubics
#print axioms reduce_pair
#print axioms kill_jet_kernel
#print axioms full_action
#print axioms deficient_action
#print axioms target_formula
#print axioms strict_rank
#print axioms low_surjective
#print axioms local_kill
#print axioms reverse_kernel
#print axioms clear_fraction
#print axioms local_surjective
#print axioms sharp_rank
#print axioms chebyshev_sharp
#print axioms sharp7
#print axioms strict7

end ChebyshevLocal
