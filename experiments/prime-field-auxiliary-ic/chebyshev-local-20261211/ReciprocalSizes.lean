import OuterSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem disjoint_count {X : Type*} [Fintype X] (P Q : X → Prop)
    (hd : ∀ x, P x → Q x → False) :
    Nat.card {x // P x ∨ Q x} = Nat.card {x // P x} + Nat.card {x // Q x} := by
  simp only [Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter,← sum_add_distrib]
  apply sum_congr rfl
  intro x _
  by_cases h : P x
  · simp [h,show ¬Q x from hd x h]
  · simp [h]

theorem double_diagonal_unique (b : Bool) (x y : Kˣ)
    (h : related (doubleVec b x) (doubleVec b y)) : x = y := by
  obtain ⟨_,t,ha,hb,_⟩ := (orbit_iff _ _).mp h
  simp [doubleVec] at ha hb
  apply Units.ext
  rw [← hb,one_mul] at ha
  exact ha.symm

variable [DecidableEq K]

theorem reciprocal_union (b : Bool) (x : Kˣ) (r : Six K) :
    jointOrbit (doubleVec b x) r ∧ vectorBits r = graphBits (doubleTag b) ↔
    related (doubleVec b x) r ∨ related (doubleVec b x⁻¹) r := by
  constructor
  · rintro ⟨hr,hw⟩
    obtain ⟨y,hy,_⟩ := double_normal b r hw
    have he := (double_eq b x y).mp (((joint_eq _ _).mpr hr).trans (related_class hy).symm)
    rcases he with rfl|rfl
    · exact Or.inl hy
    · exact Or.inr hy
  · have hw (y : Kˣ) (hy : related (doubleVec b y) r) :
        vectorBits r = graphBits (doubleTag b) := by
      rw [bits_iff,← related_support hy,← bits_iff,double_bits]
    rintro (h|h)
    · exact ⟨(joint_eq _ _).mp (related_class h),hw _ h⟩
    · exact ⟨joint_equivalence.trans (double_invert b x) ((joint_eq _ _).mp (related_class h)),hw _ h⟩

variable [Fintype K]

theorem double_scale_size (b : Bool) (x : Kˣ) :
    orbitSize (doubleVec b x) = (Fintype.card K-1)^(graphWeight (doubleTag b)-1) := by
  have he : orbitExponent (bitSet (graphBits (doubleTag b))) = 1 := by
    cases b <;> decide +kernel
  rw [orbit_size,(bits_iff _ _).mp (double_bits b x),he,shape_weight,shape_graph]

def reciprocalWidth (x : Kˣ) := if x^2=1 then (1 : ℕ) else 2

theorem reciprocal_count (b : Bool) (x : Kˣ) :
    Nat.card (OnMask (doubleVec b x) (graphBits (doubleTag b))) =
      (Fintype.card K-1)^(graphWeight (doubleTag b)-1) * reciprocalWidth x := by
  rw [Nat.card_congr (Equiv.subtypeEquivRight (reciprocal_union b x))]
  unfold reciprocalWidth
  have hi : x⁻¹=x ↔ x^2=1 := by rw [inv_eq_iff_mul_eq_one,pow_two]
  split
  next h =>
    rw [hi.mpr h]
    simp only [or_self,mul_one]
    exact double_scale_size b x
  next h =>
    have hd (r : Six K) (ha : related (doubleVec b x) r) (hb : related (doubleVec b x⁻¹) r) :
        False := by
      have he := double_diagonal_unique b x⁻¹ x
        (related_equivalence.trans hb (related_equivalence.symm ha))
      exact h (hi.mp he)
    rw [disjoint_count _ _ hd,mul_two]
    exact congrArg₂ (· + ·) (double_scale_size b x) (double_scale_size b x⁻¹)

theorem double_joint_size (b : Bool) (x : Kˣ) :
    jointSize (doubleVec b x) = labellings (doubleTag b) *
      (Fintype.card K-1)^(graphWeight (doubleTag b)-1) * reciprocalWidth x := by
  have he : vectorShape (doubleVec b x) = doubleTag b := shape_of_bits (double_bits b x)
  rw [split_support,he,reciprocal_count,mul_assoc]

#print axioms disjoint_count
#print axioms double_diagonal_unique
#print axioms reciprocal_union
#print axioms double_scale_size
#print axioms reciprocal_count
#print axioms double_joint_size

end ChebyshevLocal
