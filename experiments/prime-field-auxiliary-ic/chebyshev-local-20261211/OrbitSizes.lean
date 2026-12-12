import PairFibers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K] [DecidableEq K]

def orbitSize (q : Six K) := Nat.card {r : Six K // related q r}
def stabilizerSize (q : Six K) := Nat.card {g : Scales K // rescale g q = q}

def orbitMap (q : Six K) (g : Scales K) : {r : Six K // related q r} :=
  ⟨rescale g q,g,rfl⟩

theorem card_fibers {X Y : Type*} [Finite X] [Finite Y] (f : X → Y) (k : ℕ)
    (h : ∀ y, Nat.card {x // f x = y} = k) :
    Nat.card X = Nat.card Y * k := by
  let _ := Fintype.ofFinite Y
  rw [← Nat.card_congr (Equiv.sigmaFiberEquiv f), Nat.card_sigma]
  simp [h,Nat.card_eq_fintype_card]

theorem orbit_bound (S : EdgeSet) : S.card - orbitExponent S ≤ 5 := by
  have hu : S.card ≤ 6 := by simpa using card_le_univ S
  by_cases he : S.card = 6
  · have h : S = univ := eq_of_subset_of_card_le (subset_univ _) (by simp [he])
    simp [h, orbitExponent, completePairs]
  · omega

omit [DecidableEq K] in
theorem stabilizer_fiber (q : Six K) (r : {r : Six K // related q r}) :
    Nat.card {g : Scales K // orbitMap q g = r} = stabilizerSize q := by
  obtain ⟨r,g,rfl⟩ := r
  symm
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (Equiv.mulLeft g) ?_
  intro h
  rw [Subtype.ext_iff]
  change rescale h q = q ↔ rescale (g*h) q = rescale g q
  rw [rescale_mul]
  refine ⟨fun he => by rw [he],fun he => ?_⟩
  have hh := congrArg (rescale g⁻¹) he
  simpa only [← rescale_mul, inv_mul_cancel, inv_mul_cancel_left, rescale_one] using hh

variable [Fintype K]

theorem orbit_size (q : Six K) :
    orbitSize q = (Fintype.card K-1)^((positions q).card - orbitExponent (positions q)) := by
  unfold orbitSize
  rw [Nat.card_eq_fintype_card, Fintype.card_subtype, ← tally_card, orbit_choices]

theorem orbit_stabilizer (q : Six K) :
    (Fintype.card K-1)^5 = orbitSize q * stabilizerSize q := by
  have h := card_fibers (orbitMap q) _ (stabilizer_fiber q)
  rw [Nat.card_eq_fintype_card] at h
  unfold orbitSize
  rw [← h]
  simp [Scales,Four,Idx,Fintype.card_units]
  ring

theorem stabilizer_size (q : Six K) :
    stabilizerSize q =
    (Fintype.card K-1)^(5 - ((positions q).card - orbitExponent (positions q))) := by
  have h := orbit_stabilizer q
  have ht : 0 < Fintype.card K - 1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  have hp : 0 < orbitSize q := by rw [orbit_size]; exact pow_pos ht _
  apply Nat.eq_of_mul_eq_mul_left hp
  rw [← h, orbit_size, ← pow_add, Nat.add_sub_of_le (orbit_bound _)]

def vectorSetoid (K : Type*) [Field K] : Setoid (Six K) :=
  ⟨related,related_equivalence⟩

abbrev Classes (K : Type*) [Field K] := Quotient (vectorSetoid K)

omit [Fintype K] in
theorem related_support {q r : Six K} (h : related q r) : positions q = positions r := by
  have hz := (orbit_iff _ _).mp h
  ext i
  simp only [positions, mem_filter, mem_univ, true_and, ne_eq, hz.1 i]

def classSupport : Classes K → EdgeSet :=
  Quotient.lift positions (fun _ _ h => related_support h)

def orbitCount (K : Type*) [Field K] [DecidableEq K] (S : EdgeSet) :=
  Nat.card {z : Classes K // classSupport z = S}

def labelOn (S : EdgeSet) (q : {q : Six K // positions q = S}) :
    {z : Classes K // classSupport z = S} := ⟨Quotient.mk _ q.val,q.property⟩

omit [Fintype K] in
theorem support_fiber (S : EdgeSet) (q : Six K) (hq : positions q = S) :
    Nat.card {r : {r : Six K // positions r = S} //
      labelOn S r = ⟨Quotient.mk _ q,hq⟩} = orbitSize q := by
  apply Nat.card_congr
  refine (Equiv.subtypeEquiv (q := fun r : {r : Six K // positions r = S} =>
    Quotient.mk (vectorSetoid K) r.val = Quotient.mk _ q)
    (Equiv.refl _) (fun _ => Subtype.ext_iff)).trans ?_
  refine (Equiv.subtypeSubtypeEquivSubtypeInter (fun r : Six K => positions r = S)
    (fun r => Quotient.mk (vectorSetoid K) r = Quotient.mk _ q)).trans ?_
  refine Equiv.subtypeEquiv (Equiv.refl _) ?_
  intro r
  exact ⟨fun h => related_equivalence.symm (Quotient.exact h.2),
    fun h => ⟨(related_support h).symm.trans hq, Quotient.sound (related_equivalence.symm h)⟩⟩

def fillSupport (S : EdgeSet) (f : S → Kˣ) (i : Fin 6) : K :=
  if hi : i ∈ S then ↑(f ⟨i,hi⟩) else 0

omit [Fintype K] in
theorem fill_positions (S : EdgeSet) (f : S → Kˣ) : positions (fillSupport S f) = S := by
  ext i
  by_cases hi : i ∈ S <;> simp [positions,fillSupport,hi]

def supportParam (S : EdgeSet) : (S → Kˣ) ≃ {q : Six K // positions q = S} where
  toFun f := ⟨fillSupport S f,fill_positions _ _⟩
  invFun q i := Units.mk0 (q.val i) (by
    have hi : i.val ∈ positions q.val := by rw [q.property]; exact i.property
    exact (mem_filter.mp hi).2)
  left_inv f := by
    funext i
    apply Units.ext
    change fillSupport S f i = ↑(f i)
    simp [fillSupport,i.property]
  right_inv q := by
    apply Subtype.ext
    funext i
    by_cases hi : i ∈ S
    · simp [fillSupport,hi]
    · have hz : q.val i = 0 := by
        by_contra he
        exact hi (q.property ▸ mem_filter.mpr ⟨mem_univ i,he⟩)
      simp [fillSupport,hi,hz]

theorem vectors_on (S : EdgeSet) :
    Nat.card {q : Six K // positions q = S} = (Fintype.card K-1)^S.card := by
  rw [Nat.card_congr (supportParam (K := K) S).symm, Nat.card_eq_fintype_card]
  simp [Fintype.card_units]

theorem counts_on (S : EdgeSet) :
    orbitCount K S = (Fintype.card K-1)^orbitExponent S := by
  let t := Fintype.card K-1
  have ht : 0 < t := Nat.sub_pos_of_lt Fintype.one_lt_card
  have h (z : {z : Classes K // classSupport z = S}) :
      Nat.card {r // labelOn S r = z} = t^(S.card - orbitExponent S) := by
    obtain ⟨z,hz⟩ := z
    induction z using Quotient.inductionOn with
    | _ q =>
      change positions q = S at hz
      rw [support_fiber S q hz, orbit_size,hz]
  have hc := card_fibers (labelOn (K := K) S) _ h
  rw [vectors_on] at hc
  have hb := pair_budget (fillSupport (K := K) S 1)
  rw [fill_positions] at hb
  have he : orbitExponent S ≤ S.card := by unfold orbitExponent; omega
  apply Nat.eq_of_mul_eq_mul_right (pow_pos ht (S.card - orbitExponent S))
  unfold orbitCount t at *
  rw [← hc, ← pow_add, Nat.add_sub_of_le he]

#print axioms supportParam

#print axioms card_fibers
#print axioms orbit_bound
#print axioms stabilizer_fiber
#print axioms orbit_size
#print axioms orbit_stabilizer
#print axioms stabilizer_size
#print axioms related_support
#print axioms support_fiber
#print axioms fill_positions
#print axioms vectors_on
#print axioms counts_on

end ChebyshevLocal
