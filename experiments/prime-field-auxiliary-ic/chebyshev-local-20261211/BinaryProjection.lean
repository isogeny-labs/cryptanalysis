import CoprimeSquares

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R S P : OrientedLift K h → OrientedLift K h → Prop}

variable (hr : InvariantRelation R) (hs : InvariantRelation S)
variable (o : OrientedLift K h)

def binaryProjection (z : OrientedLift K h) :
    Quotient (vertexSetoid hr) × Quotient (vertexSetoid hs) :=
  (Quotient.mk _ z,Quotient.mk _ z)

theorem binary_equal (x y : OrientedLift K h) :
    binaryProjection hr hs x = binaryProjection hr hs y ↔ partitionMeet R S x y := by
  constructor
  · intro he
    exact ⟨Quotient.exact (s := vertexSetoid hr) (congrArg Prod.fst he),
      Quotient.exact (s := vertexSetoid hs) (congrArg Prod.snd he)⟩
  · intro ht
    exact Prod.ext (Quotient.sound (s := vertexSetoid hr) ht.1)
      (Quotient.sound (s := vertexSetoid hs) ht.2)

theorem binary_injective :
    Function.Injective (binaryProjection hr hs) ↔ partitionMeet R S = Eq := by
  constructor
  · intro hi
    exact funext fun x => funext fun y => propext ((binary_equal hr hs x y).symm.trans hi.eq_iff)
  · intro he x y hxy
    rwa [binary_equal,he] at hxy

theorem binary_surjective :
    Function.Surjective (binaryProjection hr hs) ↔ partitionComp R S = fun _ _ => True := by
  constructor
  · intro hon
    funext x y
    obtain ⟨z,he⟩ := hon (Quotient.mk _ x,Quotient.mk _ y)
    exact propext (iff_true_intro ⟨z,
      Quotient.exact (s := vertexSetoid hr) (congrArg Prod.fst he.symm),
      Quotient.exact (s := vertexSetoid hs) (congrArg Prod.snd he)⟩)
  · intro he t
    have ht : partitionComp R S t.1.out t.2.out := by rw [he]; trivial
    obtain ⟨z,hx,hy⟩ := ht
    exact ⟨z,Prod.ext ((Quotient.sound (s := vertexSetoid hr) (hr.1.symm hx)).trans t.1.out_eq)
      ((Quotient.sound (s := vertexSetoid hs) hy).trans t.2.out_eq)⟩

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem binary_bijective_sizes :
    Function.Bijective (binaryProjection hr hs) ↔
      classSize R o * classSize S o = (Fintype.card K - 1)^2 ∧
      (classSize R o).Coprime (classSize S o) := by
  rw [Function.Bijective,binary_injective,binary_surjective]
  have hg := meet_size hc hq hr hs o
  have hl := comp_size hc hq hr hs o
  have hm := Nat.gcd_mul_lcm (classSize R o) (classSize S o)
  constructor
  · rintro ⟨hi,ho⟩
    rw [hi,eq_class_size] at hg
    rw [ho,all_class_size hc] at hl
    rw [← hg,← hl,one_mul] at hm
    exact ⟨hm.symm,hg.symm⟩
  · rintro ⟨hprod,hcpr⟩
    rw [hcpr.gcd_eq_one,one_mul,hprod] at hm
    exact ⟨partition_unique hc hq (meet_invariant hr hs) join_eq_invariant o
      (hg.trans (hcpr.gcd_eq_one.trans (eq_class_size o).symm)),
      partition_unique hc hq (comp_invariant hc hq hr hs) join_all_invariant o
      (hl.trans (hm.trans (all_class_size hc o).symm))⟩

include hc hq in
theorem binary_bijective_iff :
    Function.Bijective (binaryProjection hr hs) ↔
      ∃ d e : ℕ, d * e = Fintype.card K - 1 ∧ d.Coprime e ∧
        classSize R o = d^2 ∧ classSize S o = e^2 := by
  rw [binary_bijective_sizes hr hs o hc hq]
  constructor
  · intro hpair
    let q : CoprimePairs ((Fintype.card K - 1)^2) := ⟨(classSize R o,classSize S o),hpair⟩
    obtain ⟨p,he⟩ := (square_pair_bijective (show Fintype.card K - 1 ≠ 0 by omega)).2 q
    exact ⟨p.val.1,p.val.2,p.property.1,p.property.2,
      congrArg (fun r => r.val.1) he.symm,congrArg (fun r => r.val.2) he.symm⟩
  · rintro ⟨d,e,he,hcpr,hd,he'⟩
    rw [hd,he',← mul_pow,he]
    exact ⟨rfl,hcpr.pow 2 2⟩

#print axioms binary_equal
#print axioms binary_injective
#print axioms binary_surjective
#print axioms binary_bijective_sizes
#print axioms binary_bijective_iff

end Effective
end ChebyshevLocal
