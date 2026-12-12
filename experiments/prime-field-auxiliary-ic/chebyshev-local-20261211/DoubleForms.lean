import LiftForms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def doubleLabel (x : SquareParams K (cycleRep 2)) : Signs K × UnitClass K :=
  (((doubleLifts K).symm x).2.2,unitClass x.val.2.2.2)

def doubleRep (l : Signs K × UnitClass K) : SquareParams K (cycleRep 2) :=
  let c := classUnit l.2
  ⟨(l.1.val*c⁻¹,1,c,c),(square_double _ _ _ _).mpr
    ⟨(one_mul _).symm,by rw [inv_mul_cancel_right]; exact l.1.property⟩⟩

theorem double_realizes (l : Signs K × UnitClass K) : doubleLabel (doubleRep l) = l := by
  refine Prod.ext (Subtype.ext ?_) (classUnit_spec l.2)
  exact inv_mul_cancel_right _ _

theorem double_shift (u a b c r A B C : Kˣ) :
    shifted (cycleRep 2) (r,A,B,C) (u,a,b,c) =
      (u/(C^2),a*(A/(B*C⁻¹)),b*(B/(A*C⁻¹)),c*C^2) := by
  change (u*(r/(r*C^2)),a*(A/(B*C⁻¹)),b*(B/(A*C⁻¹)),c*(C/(1*C⁻¹))) = _
  rw [one_mul,div_inv_eq_mul,← pow_two,div_eq_mul_inv,mul_inv_rev,
    mul_comm (C^2)⁻¹,← mul_assoc r r⁻¹,mul_inv_cancel,one_mul,div_eq_mul_inv u]

theorem double_invariant (x y : SquareParams K (cycleRep 2)) (e : DiagCoords K)
    (he : shifted (cycleRep 2) e x.val = y.val) : doubleLabel x = doubleLabel y := by
  obtain ⟨⟨u,a,b,c⟩,hx⟩ := x
  obtain ⟨⟨v,p,q,d⟩,hy⟩ := y
  obtain ⟨r,A,B,C⟩ := e
  dsimp only at he
  rw [double_shift,Prod.mk.injEq,Prod.mk.injEq,Prod.mk.injEq] at he
  refine Prod.ext (Subtype.ext ?_) ((unitClass_eq c d).mpr ⟨C,he.2.2.2.symm⟩)
  change u*c = v*d
  rw [← he.1,← he.2.2.2,mul_comm c,← mul_assoc,div_mul_cancel]

theorem double_witness (u a b c v p q d z : Kˣ)
    (hc : c = a*b) (hd : d = p*q) (hu : u*c = v*d) (hz : d = c*z^2) :
    shifted (cycleRep 2) (1,p,a*z,z) (u,a,b,c) = (v,p,q,d) := by
  have hv : u / z^2 = v := by
    rw [hz,mul_comm c,← mul_assoc] at hu
    exact div_eq_iff_eq_mul.mpr (mul_right_cancel hu)
  rw [double_shift,hv,← hz,mul_inv_cancel_right,mul_comm a (p/a),div_mul_cancel]
  have hq : b*(a*z/(p*z⁻¹)) = q := by
    rw [← mul_div_assoc,div_eq_iff_eq_mul,← mul_assoc,mul_comm b a,← hc,
      ← mul_assoc q p,mul_comm q p,← hd,hz,pow_two,mul_assoc c,mul_inv_cancel_right]
  rw [hq]

def doubleForms (K : Type*) [Field K] :
    LiftForms K (cycleRep 2) (Signs K × UnitClass K) where
  label := doubleLabel
  rep := doubleRep
  realizes := double_realizes
  invariant := double_invariant
  witness x y h := by
    obtain ⟨⟨u,a,b,c⟩,hx⟩ := x
    obtain ⟨⟨v,p,q,d⟩,hy⟩ := y
    have hu : u*c = v*d := congrArg (fun l => l.1.val) h
    have hz := (unitClass_eq c d).mp (congrArg Prod.snd h)
    exact ⟨(1,p,a*hz.choose,hz.choose),double_witness _ _ _ _ _ _ _ _
      hz.choose ((square_double _ _ _ _).mp hx).1 ((square_double _ _ _ _).mp hy).1 hu hz.choose_spec⟩

#print axioms doubleForms

#print axioms double_realizes
#print axioms double_shift
#print axioms double_invariant
#print axioms double_witness

end Effective
end ChebyshevLocal
