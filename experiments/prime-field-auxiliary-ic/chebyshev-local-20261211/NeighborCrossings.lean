import TripleOrders

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

variable {x y z : OrientedLift K h}

abbrev CommonNeighbors (x y : OrientedLift K h) :=
  {z : OrientedLift K h // z ≠ x ∧ z ≠ y ∧ (jointInverters x.val z.val).Nonempty ∧
    (jointInverters y.val z.val).Nonempty}

abbrev WithInverter (x y : OrientedLift K h) :=
  {z : CommonNeighbors x y // (tripleInverters x y z.val).Nonempty}

abbrev WithoutInverter (x y : OrientedLift K h) :=
  {z : CommonNeighbors x y // ¬(tripleInverters x y z.val).Nonempty}

abbrev CrossIndices (x y : OrientedLift K h) :=
  {p : Fin 3 × Fin 3 // p.1 ≠ p.2 ∧ weightAt x p.1 ≠ weightAt y p.1 ∧
    weightAt x p.2 ≠ weightAt y p.2}

theorem cross_criterion (u : CommonNeighbors x y) {i j : Fin 3}
    (hi : weightAt x i = weightAt u.val i) (hj : weightAt y j = weightAt u.val j) :
    (tripleInverters x y u.val).Nonempty ↔ i = j := by
  rw [triple_inversion]
  constructor
  · rintro ⟨k,hk,hz⟩
    exact (weight_unique u.property.1.symm hi hz).trans
      (weight_unique u.property.2.1.symm (hk.symm.trans hz) hj)
  · rintro rfl
    exact ⟨i,hi.trans hj.symm,hi⟩

theorem crossing_exists (p : CrossIndices x y) :
    ∃ u : WithoutInverter x y, weightAt x p.val.1 = weightAt u.val.val p.val.1 ∧
      weightAt y p.val.2 = weightAt u.val.val p.val.2 := by
  obtain ⟨z,⟨hi,hj⟩,_⟩ := weight_cross x p.property.1 (weightAt x p.val.1) (weightAt y p.val.2)
  have hx : z ≠ x := fun he => p.property.2.2 (by rwa [he] at hj)
  have hy : z ≠ y := fun he => p.property.2.1 (by rw [he] at hi; exact hi.symm)
  let u : CommonNeighbors x y := ⟨z,hx,hy,(weight_match x z).mpr ⟨_,hi.symm⟩,
    (weight_match y z).mpr ⟨_,hj.symm⟩⟩
  exact ⟨⟨u,mt (cross_criterion u hi.symm hj.symm).mp p.property.1⟩,hi.symm,hj.symm⟩

def crossing (p : CrossIndices x y) := (crossing_exists p).choose

theorem crossing_bijective (x y : OrientedLift K h) :
    Function.Bijective (crossing (x := x) (y := y)) := by
  have spec (p : CrossIndices x y) :
      weightAt x p.val.1 = weightAt (crossing p).val.val p.val.1 ∧
      weightAt y p.val.2 = weightAt (crossing p).val.val p.val.2 :=
    (crossing_exists p).choose_spec
  constructor
  · intro p q he
    have hp := spec p
    rw [he] at hp
    exact Subtype.ext (Prod.ext
      (weight_unique (crossing q).val.property.1.symm hp.1 (spec q).1)
      (weight_unique (crossing q).val.property.2.1.symm hp.2 (spec q).2))
  · intro u
    obtain ⟨i,hi⟩ := (weight_match _ _).mp u.val.property.2.2.1
    obtain ⟨j,hj⟩ := (weight_match _ _).mp u.val.property.2.2.2
    have hn := mt (cross_criterion u.val hi hj).mpr u.property
    have h1 : weightAt x i ≠ weightAt y i := fun he =>
      hn (weight_unique u.val.property.2.1.symm (he.symm.trans hi) hj)
    have h2 : weightAt x j ≠ weightAt y j := fun he =>
      hn (weight_unique u.val.property.1.symm hi (he.trans hj))
    let p : CrossIndices x y := ⟨(i,j),hn,h1,h2⟩
    refine ⟨p,Subtype.ext (Subtype.ext ?_)⟩
    by_contra he
    exact hn (weight_unique he ((spec p).1.symm.trans hi) ((spec p).2.symm.trans hj))

#print axioms cross_criterion
#print axioms crossing_exists
#print axioms crossing_bijective

end Effective
end ChebyshevLocal
