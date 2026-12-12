import CubeTransport

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev ThreeVertex (H : Subgroup FourPerm) := {h : H // h^3 = 1 ∧ h ≠ 1}

abbrev CubeFiber (K : Type*) [Field K] (h : ThreeVertex H) :=
  {x : Effective H K // projection H K x = h.val ∧ x^3 = 1}

theorem three_vertex_row (h : ThreeVertex H) : vertexRow h.val.val = 3 := by
  apply (three_row _).mp
  exact ⟨congrArg Subtype.val h.property.1,fun he => h.property.2 (Subtype.ext he)⟩

theorem cube_order {h : ThreeVertex H} (x : CubeFiber K h) : orderOf x.val = 3 := by
  apply orderOf_eq_prime x.property.2
  intro he
  apply h.property.2
  rw [← x.property.1,he,map_one]

def cubeModel (h : ThreeVertex H) (r : CubeSign K) : Effective H K :=
  (splitCoords H K).symm (scalarTuple r.val,h.val)

theorem model_coords (h : ThreeVertex H) (r : CubeSign K) :
    diagonalPart (cubeModel h r) = scalarTuple r.val ∧
    projection H K (cubeModel h r) = h.val := by
  have he := (splitCoords H K).apply_symm_apply (scalarTuple r.val,h.val)
  exact ⟨congrArg Prod.fst he,congrArg Prod.snd he⟩

def cubeRep (h : ThreeVertex H) (r : CubeSign K) : CubeFiber K h :=
  ⟨cubeModel h r,(model_coords h r).2,by
    rw [cube_iff,(model_coords h r).1,(model_coords h r).2,cubeTest,scalar_relabel,
      scalar_relabel]
    refine ⟨congrArg Subtype.val h.property.1,?_⟩
    have hr := r.property
    rw [pow_succ,pow_two] at hr
    change (r.val*r.val*r.val,(1:Kˣ)*1*1,(1:Kˣ)*1*1,(1:Kˣ)*1*1) = ((1:Kˣ),1,1,1)
    simp [hr]⟩

variable {h : ThreeVertex H}

def cycleChange (h : ThreeVertex H) := (three_change _ (three_vertex_row h)).choose

def cycleTuple (x : CubeFiber K h) :=
  relabelDiag K (cycleChange h) (diagonalPart x.val)

def cycleWitness (x : CubeFiber K h) : DiagCoords K :=
  let p := cycleTuple x
  relabelDiag K (cycleChange h)⁻¹ (1,p.2.1,p.2.1*p.2.2.1,1)

theorem cycle_normal (x : CubeFiber K h) :
    (cycleTuple x).1^3 = 1 ∧
    shifted h.val.val (cycleWitness x) (scalarTuple (cycleTuple x).1) = diagonalPart x.val := by
  have ht := (cube_iff x.val).mp x.property.2
  rw [x.property.1] at ht
  exact cube_transport_normal _ _ (three_change _ (three_vertex_row h)).choose_spec _ ht

def cycleLabel (x : CubeFiber K h) : CubeSign K :=
  ⟨(cycleTuple x).1,(cycle_normal x).1⟩

theorem cycle_realizes (h : ThreeVertex H) (r : CubeSign K) :
    cycleLabel (cubeRep h r) = r := by
  apply Subtype.ext
  change (relabelDiag K _ (diagonalPart (cubeModel h r))).1 = r.val
  rw [(model_coords h r).1,scalar_relabel]
  rfl

theorem cycle_witness (x : CubeFiber K h) :
    diagConj (cycleWitness x) (cubeModel h (cycleLabel x)) = x.val := by
  apply (splitCoords H K).injective
  apply Prod.ext
  · change diagonalPart (diagConj _ _) = diagonalPart x.val
    rw [conj_translation,(model_coords _ _).1,(model_coords _ _).2]
    exact (cycle_normal x).2
  · change projection H K (diagConj _ _) = projection H K x.val
    rw [conj_projection,(model_coords _ _).2,x.property.1]

theorem cycle_conjugator (x y : CubeFiber K h) (he : cycleLabel x = cycleLabel y) :
    diagConj (cycleWitness y * (cycleWitness x)⁻¹) x.val = y.val := by
  have hx := cycle_witness x
  rw [he] at hx
  conv => lhs; arg 2; rw [← hx]
  rw [← conj_mul_diag,inv_mul_cancel_right,cycle_witness]

theorem model_unique (h : ThreeVertex H) (r t : CubeSign K) (e : DiagCoords K)
    (he : diagConj e (cubeModel h r) = cubeModel h t) : r = t := by
  have hd := congrArg diagonalPart he
  rw [conj_translation,(model_coords _ _).1,(model_coords _ _).2,(model_coords _ _).1] at hd
  exact Subtype.ext (cube_scalar_unique _ (three_vertex_row h) e _ _ hd)

theorem cycle_label_iff (x y : CubeFiber K h) :
    cycleLabel x = cycleLabel y ↔ diagOrbit y.val = diagOrbit x.val := by
  rw [diagOrbit_eq]
  constructor
  · intro he
    exact ⟨_,cycle_conjugator x y he⟩
  · rintro ⟨e,he⟩
    change diagConj e x.val = y.val at he
    apply model_unique h _ _ ((cycleWitness y)⁻¹*(e*cycleWitness x))
    rw [conj_mul_diag,conj_mul_diag,cycle_witness,he]
    conv => lhs; arg 2; rw [← cycle_witness y]
    rw [← conj_mul_diag,inv_mul_cancel,conj_one_diag]

#print axioms three_vertex_row
#print axioms cube_order
#print axioms model_coords
#print axioms cycle_normal
#print axioms cycle_realizes
#print axioms cycle_witness
#print axioms cycle_conjugator
#print axioms model_unique
#print axioms cycle_label_iff

end Effective
end ChebyshevLocal
