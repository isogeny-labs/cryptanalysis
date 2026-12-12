import ClassIntersections

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*}
variable {F : ι → OrientedLift K h → OrientedLift K h → Prop}
variable (hf : ∀ i, InvariantRelation (F i))

def vertexSetoid {R : OrientedLift K h → OrientedLift K h → Prop}
    (hr : InvariantRelation R) : Setoid (OrientedLift K h) := ⟨R,hr.1⟩

abbrev ClassTuple (hf : ∀ i, InvariantRelation (F i)) :=
  ∀ i, Quotient (vertexSetoid (hf i))

def tupleOf (x : ι → OrientedLift K h) : ClassTuple hf :=
  fun i => Quotient.mk _ (x i)

def tupleProjection (z : OrientedLift K h) : ClassTuple hf :=
  tupleOf hf (fun _ => z)

def pairwiseTuple (t : ClassTuple hf) :=
  ∀ i j, ∃ z, tupleProjection hf z i = t i ∧ tupleProjection hf z j = t j

theorem tuple_representatives (t : ClassTuple hf) : ∃ x, tupleOf hf x = t :=
  ⟨fun i => (t i).out,funext fun i => Quotient.out_eq (t i)⟩

theorem projection_coordinate (x : ι → OrientedLift K h) (z : OrientedLift K h) (i : ι) :
    tupleProjection hf z i = tupleOf hf x i ↔ F i (x i) z :=
  ⟨fun e => Quotient.exact (s := vertexSetoid (hf i)) e.symm,
    fun h => (Quotient.sound (s := vertexSetoid (hf i)) h).symm⟩

variable [Fintype ι]

theorem projection_tuple (x : ι → OrientedLift K h) (z : OrientedLift K h) :
    tupleProjection hf z = tupleOf hf x ↔ inAllClasses F x univ z :=
  ⟨fun e i _ => (projection_coordinate hf x z i).mp (congrFun e i),
    fun h => funext fun i => (projection_coordinate hf x z i).mpr (h i (mem_univ i))⟩

theorem projection_equal (y z : OrientedLift K h) :
    tupleProjection hf y = tupleProjection hf z ↔ commonRefinement F univ y z :=
  ⟨fun e i _ => Quotient.exact (s := vertexSetoid (hf i)) (congrFun e i),
    fun h => funext fun i => Quotient.sound (s := vertexSetoid (hf i)) (h i (mem_univ i))⟩

theorem tuple_compatibility (x : ι → OrientedLift K h) :
    pairwiseTuple hf (tupleOf hf x) ↔ classesCompatible F x univ := by
  rw [pairwise_test (fun i _ => hf i)]
  simp only [pairwiseTuple,projection_coordinate,mem_univ,true_implies]

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem tuple_in_range (x : ι → OrientedLift K h) :
    tupleOf hf x ∈ Set.range (tupleProjection hf) ↔ classesCompatible F x univ := by
  change (∃ z, tupleProjection hf z = tupleOf hf x) ↔ _
  simp only [projection_tuple]
  exact common_iff_compatible hc hq (fun i _ => hf i)

include hc hq in
theorem projection_image (t : ClassTuple hf) :
    t ∈ Set.range (tupleProjection hf) ↔ pairwiseTuple hf t := by
  obtain ⟨x,rfl⟩ := tuple_representatives hf t
  rw [tuple_in_range hf hc hq,tuple_compatibility]

#print axioms tuple_representatives
#print axioms projection_coordinate
#print axioms projection_tuple
#print axioms projection_equal
#print axioms tuple_compatibility
#print axioms tuple_in_range
#print axioms projection_image

end Effective
end ChebyshevLocal
