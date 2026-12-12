import BlockNeighbors

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

def cubePreimage (D : Subgroup Kˣ) := D.comap (powMonoidHom 3)

def CoordinateRule (U : Subgroup ↥(productTriples K)) (D S : Subgroup Kˣ) :=
  StableBlock U ∧ blockUnits U = D ∧ ∀ t, Nonempty (BlockSlice U 0 t) ↔ t ∈ S

def hitCount (S : Subgroup Kˣ) (a : ↥(productTriples K)) :=
  ∑ i, if a.val i ∈ S then 1 else 0

variable [Fintype K]

theorem small_rule (D : Subgroup Kˣ) : CoordinateRule (smallBlock D) D D :=
  ⟨small_stable D,small_units D,fun _ => small_slice_exists⟩

theorem large_rule (D : Subgroup Kˣ) : CoordinateRule (largeBlock D) D (cubePreimage D) :=
  ⟨large_stable D,large_units D,fun _ => large_slice_exists⟩

omit [Fintype K] in
theorem rule_entry (hr : CoordinateRule U D S) {a : ↥(productTriples K)}
    (ha : a ∈ U) (i : Fin 3) : a.val i ∈ S :=
  (hr.2.2 _).mp ⟨sliceSwitch hr.1 i _ ⟨a,ha,rfl⟩⟩

omit [Fintype K] in
include hc in
theorem rule_match (hr : CoordinateRule U D S) (x y : OrientedLift K h) (i : Fin 3) :
    Nat.card (Matched (blockRelation h U) x y i) =
      if (vertexWeights x / vertexWeights y).val i ∈ S then Nat.card D else 0 := by
  rw [Nat.card_congr (matchSlice hc U x y i),block_slice_count hr.1,hr.2.1,hr.2.2]
  rfl

include hc in
theorem internal_degree (hr : CoordinateRule U D S) (he : blockRelation h U x y) :
    blockDegree (blockRelation h U) x y = 3 * (Nat.card D - 1) := by
  rw [degree_by_axis]
  have ht := rule_entry hr (show vertexWeights x / vertexWeights y ∈ U from he)
  simp only [rule_match hc hr,ht,he,ite_true,sum_const,card_univ,Fintype.card_fin,smul_eq_mul]

include hc in
theorem external_degree (hr : CoordinateRule U D S) (he : ¬blockRelation h U x y) :
    blockDegree (blockRelation h U) x y =
      Nat.card D * hitCount S (vertexWeights x / vertexWeights y) := by
  rw [degree_by_axis,hitCount,mul_sum]
  apply sum_congr rfl
  intro i _
  rw [rule_match hc hr,ite_eq_right he,Nat.sub_zero]
  split <;> simp

include hc in
theorem small_external (D : Subgroup Kˣ) (he : ¬blockRelation h (smallBlock D) x y) :
    blockDegree (blockRelation h (smallBlock D)) x y =
      Nat.card D * ∑ i, if weightAt x i / weightAt y i ∈ D then 1 else 0 :=
  external_degree hc (small_rule D) he

include hc in
theorem large_external (D : Subgroup Kˣ) (he : ¬blockRelation h (largeBlock D) x y) :
    blockDegree (blockRelation h (largeBlock D)) x y =
      Nat.card D * ∑ i, if (weightAt x i / weightAt y i)^3 ∈ D then 1 else 0 :=
  external_degree hc (large_rule D) he

#print axioms small_rule
#print axioms large_rule
#print axioms rule_entry
#print axioms rule_match
#print axioms internal_degree
#print axioms external_degree
#print axioms small_external
#print axioms large_external

end Effective
end ChebyshevLocal
