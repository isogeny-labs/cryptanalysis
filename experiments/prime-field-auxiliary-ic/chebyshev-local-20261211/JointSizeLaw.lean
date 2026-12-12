import ReciprocalSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [DecidableEq K]

def ratioWidth (r : Six K) :=
  if (opp r 0 / opp r 1)^2 = 1 then (1 : ℕ) else 2

theorem full_shape (q : Six K) : vectorShape q = 10 ↔ ∀ i, q i ≠ 0 := by
  constructor
  · intro h
    obtain ⟨s,hs⟩ := canonical_vector q
    rw [h,full_bits] at hs
    have he : permSix s⁻¹ (permSix s q) = q := by
      rw [permSix_mul,mul_inv_cancel,permSix_one]
    rw [← he]
    exact fun i => hs _
  · intro h
    exact shape_of_bits ((full_bits _).mpr h)

variable [Fintype K]

theorem two_product_size (b : Bool) (s : FourPerm) (q : Six K)
    (hs : vectorBits (permSix s q) = graphBits (doubleTag b)) :
    jointSize q = labellings (doubleTag b) *
      (Fintype.card K-1)^((positions q).card-1) * ratioWidth (permSix s q) := by
  have hn : vectorShape q = doubleTag b :=
    (vector_shape_perm s q).symm.trans (shape_of_bits hs)
  have hw : (positions q).card = graphWeight (doubleTag b) := by
    rw [← weight_mk]; exact congrArg graphWeight hn
  obtain ⟨x,hx,he⟩ := double_normal b _ hs
  have hr : ratioWidth (permSix s q) = reciprocalWidth x := by
    have hh : (opp (permSix s q) 0 / opp (permSix s q) 1)^2 = 1 ↔ x^2 = 1 := by
      rw [← he]
      exact (Units.ext_iff (u := x^2) (v := 1)).symm
    unfold ratioWidth reciprocalWidth
    simp only [hh]
  rw [hw,hr,joint_size_congr ((perm_class s q).trans (related_class hx).symm)]
  exact double_joint_size b x

-- Only the two-product branch uses the choice of labelling s.
def sizeLaw (q : Six K) (s : FourPerm) : ℕ :=
  let t := Fintype.card K-1
  let n := (positions q).card
  let m := labellings (vectorShape q)
  if h : ∀ i, q i ≠ 0 then
    width (Quotient.mk (combinedSetoid K) ⟨q,h⟩) * t^4
  else if (vectorShape q).val < 8 then m*t^n
  else m*t^(n-1)*ratioWidth (permSix s q)

theorem size_law (q : Six K) (s : FourPerm)
    (hs : vectorBits (permSix s q) = graphBits (vectorShape q)) :
    jointSize q = sizeLaw q s := by
  unfold sizeLaw
  dsimp only
  split
  next h => exact full_joint_size ⟨q,h⟩
  next h =>
    split
    next hn => exact small_joint_size q hn
    next hn =>
      have hf := mt (full_shape q).mp h
      have he : vectorShape q = 8 ∨ vectorShape q = 9 := by omega
      rcases he with he|he
      · rw [he] at hs ⊢
        exact two_product_size false s q hs
      · rw [he] at hs ⊢
        exact two_product_size true s q hs

theorem joint_counts (q : Six K) (s : FourPerm)
    (hs : vectorBits (permSix s q) = graphBits (vectorShape q)) :
    jointSize q = sizeLaw q s ∧
    fixingTuples q = 24*(Fintype.card K-1)^5 / sizeLaw q s := by
  exact ⟨size_law q s hs,by rw [fixing_count,size_law q s hs]⟩

theorem law_independent (q : Six K) (s u : FourPerm)
    (hs : vectorBits (permSix s q) = graphBits (vectorShape q))
    (hu : vectorBits (permSix u q) = graphBits (vectorShape q)) :
    sizeLaw q s = sizeLaw q u := (size_law q s hs).symm.trans (size_law q u hu)

#print axioms full_shape
#print axioms two_product_size
#print axioms size_law
#print axioms joint_counts
#print axioms law_independent

end ChebyshevLocal
