import TripleAxes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

variable {x y z : OrientedLift K h}

def inverterVertex (x : OrientedLift K h) (u : Inverters x.val.val) : VertexReversers h :=
  ⟨_,rotate_reverse (project_inverter x.val u) h.val (Commute.refl _)⟩

theorem inverter_vertex_surjective (x : OrientedLift K h) :
    Function.Surjective (inverterVertex x) := by
  intro w
  have he := rotate_reverse w.property h.val⁻¹ (Commute.refl h.val).inv_left
  let u : Inverters x.val.val := ⟨_,cycle_reverser x.val
    ((six_exists x.val).mp x.property).2 _ he⟩
  refine ⟨u,Subtype.ext ?_⟩
  change h.val * projection H K (cycleReverser _ _) = w.val
  simp [cycleReverser,map_mul,map_inv,projection_diagonal,projection_section]

theorem inverter_weight (x : OrientedLift K h) (u : Inverters x.val.val) {i : Fin 3}
    (hi : movedReverse (inverterVertex x u) = swapAt i) (y : OrientedLift K h) :
    u.val ∈ jointInverters x.val y.val ↔ weightAt x i = weightAt y i := by
  have he := (both_reverse_iff x.val y.val u).trans
    (ratio_move_iff x y (inverterVertex x u))
  rw [hi,lift_tuple,lift_tuple,triple_ratio,swap_axis,axis_ratio] at he
  exact ⟨fun hu => he.mp hu.2.2,fun hw => ⟨u.property.1,u.property.2,he.mpr hw⟩⟩

theorem weight_inverter (x : OrientedLift K h) (i : Fin 3) :
    ∃ u : Inverters x.val.val, ∀ y : OrientedLift K h,
      u.val ∈ jointInverters x.val y.val ↔ weightAt x i = weightAt y i := by
  obtain ⟨w,hw⟩ := reverse_swap_all ((six_exists x.val).mp x.property).1 i
  obtain ⟨u,rfl⟩ := inverter_vertex_surjective x w
  exact ⟨u,inverter_weight x u hw⟩

def tripleInverters (x y z : OrientedLift K h) :=
  jointInverters x.val y.val ∩ jointInverters x.val z.val

def aligned (x y z : OrientedLift K h) :=
  ∃ i, weightAt x i = weightAt y i ∧ weightAt x i = weightAt z i

theorem triple_inversion (x y z : OrientedLift K h) :
    (tripleInverters x y z).Nonempty ↔ aligned x y z := by
  constructor
  · rintro ⟨a,ha,hb⟩
    let u : Inverters x.val.val := ⟨a,ha.1,ha.2.1⟩
    obtain ⟨i,hi⟩ := reverse_swap (inverterVertex x u)
    exact ⟨i,(inverter_weight x u hi.symm y).mp ha,(inverter_weight x u hi.symm z).mp hb⟩
  · rintro ⟨i,hy,hz⟩
    obtain ⟨u,hu⟩ := weight_inverter x i
    exact ⟨u.val,(hu y).mpr hy,(hu z).mpr hz⟩

theorem triple_all_inverters (hne : x ≠ y) (ha : aligned x y z) :
    tripleInverters x y z = jointInverters x.val y.val := by
  obtain ⟨i,hy,hz⟩ := ha
  refine Set.Subset.antisymm Set.inter_subset_left ?_
  intro a ha
  let u : Inverters x.val.val := ⟨a,ha.1,ha.2.1⟩
  obtain ⟨j,hj⟩ := reverse_swap (inverterVertex x u)
  have he := weight_unique hne hy ((inverter_weight x u hj.symm y).mp ha)
  subst j
  exact ⟨ha,(inverter_weight x u hj.symm z).mpr hz⟩

#print axioms inverter_vertex_surjective
#print axioms inverter_weight
#print axioms weight_inverter
#print axioms triple_inversion
#print axioms triple_all_inverters

end Effective
end ChebyshevLocal
