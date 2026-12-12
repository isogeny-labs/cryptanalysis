import DiagonalInvariants

namespace ChebyshevLocal
variable {K : Type*} [Field K]

abbrev AllEdges (K : Type*) [Field K] := {q : Six K // ∀ i, q i ≠ 0}
abbrev Labels (K : Type*) [Field K] := Kˣ × Kˣ
abbrev FreeEdges (K : Type*) [Field K] := Kˣ × Kˣ × Kˣ × Kˣ

def coordUnit (q : AllEdges K) (i : Fin 6) : Kˣ := Units.mk0 (q.val i) (q.property i)

def pivotUnit (q : AllEdges K) := coordUnit q 4 * coordUnit q 1

def ratios (q : AllEdges K) : Labels K :=
  ((coordUnit q 5 * coordUnit q 0) / pivotUnit q,
   (coordUnit q 3 * coordUnit q 2) / pivotUnit q)

def freeEdges (q : AllEdges K) : FreeEdges K :=
  (coordUnit q 0,coordUnit q 1,coordUnit q 2,coordUnit q 4)

def recoverEdges (l : Labels K) (h : FreeEdges K) : AllEdges K :=
  let b := h.2.2.2*h.2.1
  let v : Six Kˣ := ![h.1,h.2.1,h.2.2.1,l.2*b/h.2.2.1,h.2.2.2,l.1*b/h.1]
  ⟨fun i => ↑(v i),fun i => (v i).ne_zero⟩

theorem recover_ratios (l : Labels K) (h : FreeEdges K) : ratios (recoverEdges l h) = l := by
  let b := h.2.2.2*h.2.1
  have e0 : coordUnit (recoverEdges l h) 0 = h.1 := Units.ext rfl
  have e2 : coordUnit (recoverEdges l h) 2 = h.2.2.1 := Units.ext rfl
  have e3 : coordUnit (recoverEdges l h) 3 = l.2*b/h.2.2.1 := Units.ext rfl
  have e5 : coordUnit (recoverEdges l h) 5 = l.1*b/h.1 := Units.ext rfl
  have eb : pivotUnit (recoverEdges l h) = b := Units.ext rfl
  simp [ratios,e0,e2,e3,e5,eb]

theorem recover_free (l : Labels K) (h : FreeEdges K) : freeEdges (recoverEdges l h) = h := by
  exact Prod.ext (Units.ext rfl) (Prod.ext (Units.ext rfl)
    (Prod.ext (Units.ext rfl) (Units.ext rfl)))

theorem recover_self (q : AllEdges K) : recoverEdges (ratios q) (freeEdges q) = q := by
  apply Subtype.ext
  funext i
  fin_cases i
  · rfl
  · rfl
  · rfl
  · change ↑((coordUnit q 3*coordUnit q 2/pivotUnit q)*pivotUnit q/coordUnit q 2) = q.val 3
    rw [div_mul_cancel,mul_div_cancel_right]
    rfl
  · rfl
  · change ↑((coordUnit q 5*coordUnit q 0/pivotUnit q)*pivotUnit q/coordUnit q 0) = q.val 5
    rw [div_mul_cancel,mul_div_cancel_right]
    rfl

theorem ratio_criterion (q r : AllEdges K) :
    related q.val r.val ↔ ratios q = ratios r := by
  have hz : sameZeros q.val r.val := fun i => iff_of_false (r.property i) (q.property i)
  rw [orbit_iff, and_iff_right hz]
  constructor
  · rintro ⟨t,ha,hb,hc⟩
    apply Prod.ext <;> apply Units.ext
    · simp only [ratios,pivotUnit,Units.val_div_eq_div_val,Units.val_mul,coordUnit,Units.val_mk0]
      rw [ha,hb,mul_div_mul_left _ _ t.ne_zero]
    · simp only [ratios,pivotUnit,Units.val_div_eq_div_val,Units.val_mul,coordUnit,Units.val_mk0]
      rw [hc,hb,mul_div_mul_left _ _ t.ne_zero]
  · intro h
    have ha := congrArg (fun p : Labels K => (p.1 : K)) h
    have hc := congrArg (fun p : Labels K => (p.2 : K)) h
    refine ⟨pivotUnit r/pivotUnit q,?_⟩
    simp only [proportional,ratios,pivotUnit,Units.val_div_eq_div_val,Units.val_mul,
      coordUnit,Units.val_mk0] at ha hc ⊢
    have hq := mul_ne_zero (q.property 4) (q.property 1)
    have hr := mul_ne_zero (r.property 4) (r.property 1)
    rw [div_mul_cancel₀ _ hq]
    exact ⟨by rw [div_mul_eq_mul_div, mul_div_assoc, ha, mul_div_cancel₀ _ hr],
      rfl,by rw [div_mul_eq_mul_div, mul_div_assoc, hc, mul_div_cancel₀ _ hr]⟩

def orbitSetoid (K : Type*) [Field K] : Setoid (AllEdges K) where
  r q r := related q.val r.val
  iseqv := ⟨fun q => related_equivalence.refl q.val,
    fun h => related_equivalence.symm h,
    fun h k => related_equivalence.trans h k⟩

def orbitLabels (K : Type*) [Field K] : Quotient (orbitSetoid K) ≃ Labels K where
  toFun := Quotient.lift ratios (fun q r h => (ratio_criterion q r).mp h)
  invFun l := Quotient.mk _ (recoverEdges l 1)
  left_inv z := by
    induction z using Quotient.inductionOn with
    | _ q =>
      apply Quotient.sound
      exact (ratio_criterion (recoverEdges (ratios q) 1) q).mpr (recover_ratios _ _)
  right_inv l := recover_ratios l 1

def orbitParameters (q : AllEdges K) : {r : Six K // related q.val r} ≃ FreeEdges K where
  toFun r := freeEdges ⟨r.val,fun i => mt (((orbit_iff _ _).mp r.property).1 i).mp (q.property i)⟩
  invFun h := ⟨(recoverEdges (ratios q) h).val,
    (ratio_criterion q (recoverEdges (ratios q) h)).mpr (recover_ratios _ _).symm⟩
  left_inv r := by
    let w : AllEdges K := ⟨r.val,fun i => mt (((orbit_iff _ _).mp r.property).1 i).mp (q.property i)⟩
    apply Subtype.ext
    change (recoverEdges (ratios q) (freeEdges w)).val = w.val
    rw [(ratio_criterion q w).mp r.property, recover_self]
  right_inv h := recover_free (ratios q) h

theorem full_count [Fintype K] :
    Nat.card (Quotient (orbitSetoid K)) = (Fintype.card K-1)^2 := by
  classical
  rw [Nat.card_congr (orbitLabels K), Nat.card_eq_fintype_card]
  simp [Labels,Fintype.card_units,pow_two]

theorem full_size [Fintype K] (q : AllEdges K) :
    Nat.card {r : Six K // related q.val r} = (Fintype.card K-1)^4 := by
  classical
  rw [Nat.card_congr (orbitParameters q), Nat.card_eq_fintype_card]
  simp [FreeEdges,Fintype.card_units]
  ring

#print axioms orbitSetoid
#print axioms orbitLabels
#print axioms orbitParameters

#print axioms recover_ratios
#print axioms recover_free
#print axioms recover_self
#print axioms ratio_criterion
#print axioms full_count
#print axioms full_size

end ChebyshevLocal
