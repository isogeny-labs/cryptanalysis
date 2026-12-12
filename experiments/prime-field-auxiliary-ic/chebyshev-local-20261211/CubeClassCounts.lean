import CubeClassSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev VertexThrees (H : Subgroup FourPerm) :=
  {C : ConjClasses H // ∃ h : ThreeVertex H, ConjClasses.mk h.val = C}

abbrev ProjectedThrees (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : ConjClasses (Effective H K) // ∃ x : Effective H K,
    orderOf x = 3 ∧ projection H K x ≠ 1 ∧ ConjClasses.mk x = C}

def vertexThree (h : ThreeVertex H) : VertexThrees H :=
  ⟨ConjClasses.mk h.val,h,rfl⟩

theorem projected_cube {x : Effective H K} (hx : orderOf x = 3) : x^3 = 1 := by
  rw [← hx,pow_orderOf_eq_one]

def threeProjection (C : ProjectedThrees H K) : VertexThrees H :=
  ⟨ConjClasses.map (projection H K) C.val,by
    obtain ⟨x,hx,hp,he⟩ := C.property
    rw [← he]
    exact ⟨⟨projection H K x,by rw [← map_pow,projected_cube hx,map_one],hp⟩,rfl⟩⟩

def cubeClass (h : ThreeVertex H) (r : CubeSign K) :
    {C : ProjectedThrees H K // threeProjection C = vertexThree h} := by
  refine ⟨⟨ConjClasses.mk (cubeModel h r),cubeModel h r,cube_order (cubeRep h r),
    ?_,rfl⟩,?_⟩
  · rw [(model_coords _ _).2]
    exact h.property.2
  · exact Subtype.ext (congrArg ConjClasses.mk (model_coords h r).2)

theorem cube_class_bijective (h : ThreeVertex H) :
    Function.Bijective (cubeClass (K := K) h) := by
  constructor
  · intro r t he
    have hc : ConjClasses.mk (cubeModel h r) = ConjClasses.mk (cubeModel h t) :=
      congrArg (fun z => z.val.val) he
    exact ((cube_model_iff _ _).mp (ConjClasses.mk_eq_mk_iff_isConj.mp hc)).2
  · rintro ⟨⟨_,x,hx,hp,rfl⟩,he⟩
    have hs := projected_cube hx
    let k : ThreeVertex H := ⟨projection H K x,by rw [← map_pow,hs,map_one],hp⟩
    let y : CubeFiber K k := ⟨x,rfl,hs⟩
    have hc : ConjClasses.mk k.val = ConjClasses.mk h.val := congrArg Subtype.val he
    refine ⟨cycleLabel y,Subtype.ext (Subtype.ext ?_)⟩
    change ConjClasses.mk (cubeModel h (cycleLabel y)) = ConjClasses.mk x
    rw [ConjClasses.mk_eq_mk_iff_isConj]
    exact ((cube_model_iff _ _).mpr
      ⟨(ConjClasses.mk_eq_mk_iff_isConj.mp hc).symm,rfl⟩).trans (cycle_isConj y)

theorem cube_class_carrier [Fintype K] (h : ThreeVertex H)
    (C : {C : ProjectedThrees H K // threeProjection C = vertexThree h}) :
    Nat.card C.val.val.carrier = conjSize h.val * (Fintype.card K-1)^2 := by
  obtain ⟨r,rfl⟩ := (cube_class_bijective h).2 C
  change Nat.card (ConjClasses.mk (cubeModel h r)).carrier = _
  rw [carrier_size]
  exact cube_class_size (cubeRep h r)

theorem cube_classes_over [Fintype K] (v : VertexThrees H) :
    Nat.card {C : ProjectedThrees H K // threeProjection C = v} =
      Nat.gcd 3 (Fintype.card K-1) := by
  obtain ⟨_,h,rfl⟩ := v
  exact (Nat.card_congr (Equiv.ofBijective _ (cube_class_bijective (K := K) h))).symm.trans
    cube_signs_card

theorem projected_three_total [Fintype K] (H : Subgroup FourPerm) :
    Nat.card (ProjectedThrees H K) = Nat.card (VertexThrees H) * Nat.gcd 3 (Fintype.card K-1) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  let _ : Finite (ConjClasses H) := Finite.of_surjective _ ConjClasses.mk_surjective
  exact card_fibers threeProjection _ cube_classes_over

#print axioms projected_cube
#print axioms cube_class_bijective
#print axioms cube_class_carrier
#print axioms cube_classes_over
#print axioms projected_three_total

end Effective
end ChebyshevLocal
