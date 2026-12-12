import TransportForms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : H}

def liftLabel (x : SquareFiber K h) : RowLabels K (vertexRow h.val) :=
  (formsAt K h.val).label (squareEquiv K h x)

def liftRep (h : H) (l : RowLabels K (vertexRow h.val)) : SquareFiber K h :=
  (squareEquiv K h).symm ((formsAt K h.val).rep l)

theorem lift_realizes (h : H) (l : RowLabels K (vertexRow h.val)) :
    liftLabel (liftRep h l) = l := by
  rw [liftLabel,liftRep,Equiv.apply_symm_apply,LiftForms.realizes]

theorem lift_shift (x y : SquareFiber K h) (e : DiagCoords K) :
    diagConj e x.val = y.val ↔
      shifted h.val e (squareEquiv K h x).val = (squareEquiv K h y).val := by
  rw [← (splitCoords H K).injective.eq_iff]
  change (diagonalPart (diagConj e x.val),projection H K (diagConj e x.val)) =
    (diagonalPart y.val,projection H K y.val) ↔
      shifted h.val e (diagonalPart x.val) = diagonalPart y.val
  rw [conj_projection,conj_translation,x.property.1,y.property.1,Prod.mk.injEq,eq_self,and_true]
  rfl

def liftConjugator (x y : SquareFiber K h) (he : liftLabel x = liftLabel y) :
    {e : DiagCoords K // diagConj e x.val = y.val} :=
  let w := (formsAt K h.val).witness (squareEquiv K h x) (squareEquiv K h y) he
  ⟨w.val,(lift_shift x y w.val).mpr w.property⟩

theorem lift_label_iff (x y : SquareFiber K h) :
    liftLabel x = liftLabel y ↔ diagOrbit x.val = diagOrbit y.val := by
  rw [eq_comm (a := diagOrbit x.val),diagOrbit_eq]
  constructor
  · intro he
    exact ⟨(liftConjugator x y he).val,(liftConjugator x y he).property⟩
  · rintro ⟨e,he⟩
    exact (formsAt K h.val).invariant _ _ e ((lift_shift x y e).mp he)

def normalLift (x : SquareFiber K h) := liftRep h (liftLabel x)

theorem normal_conjugate (x : SquareFiber K h) :
    diagOrbit (normalLift x).val = diagOrbit x.val :=
  (lift_label_iff _ _).mp (lift_realizes h (liftLabel x))

theorem normal_unique (x : SquareFiber K h) (l : RowLabels K (vertexRow h.val)) :
    diagOrbit (liftRep h l).val = diagOrbit x.val ↔ l = liftLabel x := by
  rw [← lift_label_iff,lift_realizes]

theorem label_bijective (K : Type*) [Field K] (h : H) :
    Function.Bijective (fun l : RowLabels K (vertexRow h.val) => toFiberClass (liftRep h l)) := by
  constructor
  · intro l m he
    have ho : diagOrbit (liftRep h l).val = diagOrbit (liftRep h m).val :=
      congrArg Subtype.val he
    rwa [normal_unique,lift_realizes] at ho
  · rintro ⟨_,x,rfl⟩
    exact ⟨liftLabel x,Subtype.ext (normal_conjugate x)⟩

def labelEquiv (K : Type*) [Field K] (h : H) :
    RowLabels K (vertexRow h.val) ≃ ↥(fiberClasses K h) :=
  Equiv.ofBijective _ (label_bijective K h)

#print axioms liftConjugator
#print axioms labelEquiv

#print axioms lift_realizes
#print axioms lift_shift
#print axioms lift_label_iff
#print axioms normal_conjugate
#print axioms normal_unique
#print axioms label_bijective

end Effective
end ChebyshevLocal
