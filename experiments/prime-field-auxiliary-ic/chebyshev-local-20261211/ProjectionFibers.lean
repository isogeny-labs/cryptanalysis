import ConjugacyCriterion

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev VertexTwos (H : Subgroup FourPerm) :=
  {C : ConjClasses H // ∃ h : H, h*h = 1 ∧ h ≠ 1 ∧ ConjClasses.mk h = C}

abbrev ProjectedTwos (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : ConjClasses (Effective H K) // ∃ x : Effective H K,
    x^2 = 1 ∧ projection H K x ≠ 1 ∧ ConjClasses.mk x = C}

def classProjection (C : ProjectedTwos H K) : VertexTwos H :=
  ⟨ConjClasses.map (projection H K) C.val,by
    obtain ⟨x,hx,hn,he⟩ := C.property
    rw [← he]
    exact ⟨projection H K x,by rw [← map_mul,← pow_two,hx,map_one],hn,rfl⟩⟩

def vertexTwo {h : H} (hs : h*h = 1) (hn : h ≠ 1) : VertexTwos H :=
  ⟨ConjClasses.mk h,h,hs,hn,rfl⟩

def labelToClass {h : H} (hs : h*h = 1) (hn : h ≠ 1) (l : RowLabels K (vertexRow h.val)) :
    {C : ProjectedTwos H K // classProjection C = vertexTwo hs hn} := by
  let x := liftRep h l
  refine ⟨⟨ConjClasses.mk x.val,x.val,x.property.2,by rw [x.property.1]; exact hn,rfl⟩,?_⟩
  exact Subtype.ext (congrArg ConjClasses.mk x.property.1)

theorem labelToClass_bijective {h : H} (hs : h*h = 1) (hn : h ≠ 1) :
    Function.Bijective (labelToClass (K := K) hs hn) := by
  constructor
  · intro l m he
    have hc : ConjClasses.mk (liftRep h l).val = ConjClasses.mk (liftRep h m).val :=
      congrArg (fun z => z.val.val) he
    have ho := (same_fiber_conj hn (liftRep h l) (liftRep h m)).mp
      (ConjClasses.mk_eq_mk_iff_isConj.mp hc)
    rw [normal_unique,lift_realizes] at ho
    exact ho.symm
  · rintro ⟨⟨C,x,hx,hp,rfl⟩,he⟩
    have hc : ConjClasses.mk (projection H K x) = ConjClasses.mk h :=
      congrArg Subtype.val he
    obtain ⟨w,hw⟩ := isConj_iff.mp (ConjClasses.mk_eq_mk_iff_isConj.mp hc)
    let a : SquareFiber K (projection H K x) := ⟨x,rfl,hx⟩
    let b := moveLift a w hw
    refine ⟨liftLabel b,Subtype.ext (Subtype.ext ?_)⟩
    change ConjClasses.mk (normalLift b).val = ConjClasses.mk x
    rw [ConjClasses.mk_eq_mk_iff_isConj]
    exact ((move_isConj a w hw).trans ((same_fiber_conj hn b _).mpr
      (normal_conjugate b))).symm

variable [Fintype K]

theorem projection_class_count (v : VertexTwos H) :
    Nat.card {C : ProjectedTwos H K // classProjection C = v} =
      (Nat.gcd 2 (Fintype.card K-1))^2 := by
  obtain ⟨_,h,hs,hn,rfl⟩ := v
  change Nat.card {C : ProjectedTwos H K // classProjection C = vertexTwo hs hn} = _
  rw [← Nat.card_congr (Equiv.ofBijective _ (labelToClass_bijective (K := K) hs hn)),
    Nat.card_congr (labelEquiv K h),diagonal_class_count]
  have hv : h.val*h.val = 1 := congrArg Subtype.val hs
  rcases projected_rows h.val hv (fun he => hn (Subtype.ext he)) with he|he <;> rw [he] <;> rfl

theorem projected_total (H : Subgroup FourPerm) :
    Nat.card (ProjectedTwos H K) =
      Nat.card (VertexTwos H) * (Nat.gcd 2 (Fintype.card K-1))^2 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  let _ : Finite (ConjClasses H) := Finite.of_surjective _ ConjClasses.mk_surjective
  exact card_fibers classProjection _ projection_class_count

#print axioms labelToClass_bijective
#print axioms projection_class_count
#print axioms projected_total

end Effective
end ChebyshevLocal
