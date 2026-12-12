import ThreeProfiles

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

theorem conjugate_inverse {x y : G} (h : IsConj x y) : IsConj x⁻¹ y⁻¹ := by
  obtain ⟨z,rfl⟩ := isConj_iff.mp h
  exact isConj_iff.mpr ⟨z,by simp [mul_assoc]⟩

def inverseClass : ConjClasses G → ConjClasses G :=
  Quotient.lift (fun x : G => ConjClasses.mk x⁻¹)
    (fun _ _ h => ConjClasses.mk_eq_mk_iff_isConj.mpr (conjugate_inverse h))

theorem inverse_mk (x : G) :
    inverseClass (ConjClasses.mk x) = ConjClasses.mk x⁻¹ := rfl

theorem inverse_twice (C : ConjClasses G) : inverseClass (inverseClass C) = C := by
  obtain ⟨x,rfl⟩ := ConjClasses.mk_surjective C
  rw [inverse_mk,inverse_mk,inv_inv]

def realClass (C : ConjClasses G) := C = inverseClass C

theorem real_mk (x : G) : realClass (ConjClasses.mk x) ↔ IsConj x x⁻¹ :=
  ConjClasses.mk_eq_mk_iff_isConj

def unitColor (K : Type*) [Field K] : CubeSign K := ⟨1,one_pow _⟩

def invColor (r : CubeSign K) : CubeSign K := ⟨r.val⁻¹,by rw [inv_pow,r.property,inv_one]⟩

theorem inv_color_twice (r : CubeSign K) : invColor (invColor r) = r :=
  Subtype.ext (inv_inv r.val)

theorem inv_color_fixed (r : CubeSign K) : r = invColor r ↔ r = unitColor K := by
  constructor
  · intro h
    have he : r.val = r.val⁻¹ := congrArg Subtype.val h
    have hc := r.property
    rw [pow_succ,pow_two,mul_eq_one_iff_eq_inv.mpr he,one_mul] at hc
    exact Subtype.ext hc
  · rintro rfl
    exact Subtype.ext inv_one.symm

theorem colored_inverse (H : Subgroup FourPerm) (c : CubeColors K) :
    (coloredMap H c).val⁻¹ = (coloredMap H (invColor ∘ c)).val := by
  change (diagonalMap H K (colorTuple c).val)⁻¹ = diagonalMap H K _
  rw [← map_inv]
  congr 1
  simp [colorTuple,invColor,div_eq_mul_inv,mul_comm]

theorem real_colored (H : Subgroup FourPerm) (c : CubeColors K) :
    realClass (coloredClass H c).val ↔ ∃ w : H, c ∘ w.val = invColor ∘ c := by
  change realClass (ConjClasses.mk (coloredMap H c).val) ↔ _
  rw [real_mk,colored_inverse]
  exact color_conjugate c _

def invVertex (h : ThreeVertex H) : ThreeVertex H :=
  ⟨h.val⁻¹,by rw [inv_pow,h.property.1,inv_one],inv_ne_one.mpr h.property.2⟩

theorem inverse_model (h : ThreeVertex H) (r : CubeSign K) :
    (cubeModel h r)⁻¹ = cubeModel (invVertex h) (invColor r) := by
  apply (splitCoords H K).injective
  apply Prod.ext
  · change diagonalPart _ = diagonalPart _
    rw [(inverse_coords _).1,(model_coords _ _).1,(model_coords _ _).1]
    have he : (scalarTuple r.val)⁻¹ = scalarTuple (invColor r).val := by
      simp [scalarTuple,invColor]
    rw [he]
    exact scalar_relabel _ _
  · exact (map_inv _ _).trans ((congrArg Inv.inv (model_coords h r).2).trans
      (model_coords (invVertex h) (invColor r)).2.symm)

theorem real_model (h : ThreeVertex H) (r : CubeSign K) :
    realClass (ConjClasses.mk (cubeModel h r)) ↔
      IsConj h.val h.val⁻¹ ∧ r = unitColor K := by
  rw [real_mk,inverse_model,cube_model_iff,inv_color_fixed]
  rfl

theorem real_cycle {h : ThreeVertex H} (x : CubeFiber K h) :
    IsConj x.val x.val⁻¹ ↔ IsConj h.val h.val⁻¹ ∧ cycleLabel x = unitColor K := by
  rw [← real_mk,← ConjClasses.mk_eq_mk_iff_isConj.mpr (cycle_isConj x),real_model]

#print axioms conjugate_inverse
#print axioms inverse_mk
#print axioms inverse_twice
#print axioms real_mk
#print axioms inv_color_twice
#print axioms inv_color_fixed
#print axioms colored_inverse
#print axioms real_colored
#print axioms inverse_model
#print axioms real_model
#print axioms real_cycle

end Effective
end ChebyshevLocal
