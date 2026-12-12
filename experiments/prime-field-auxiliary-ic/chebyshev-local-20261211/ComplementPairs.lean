import BinaryProjection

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

def Complementary (R S : OrientedLift K h → OrientedLift K h → Prop) :=
  ∃ (hr : InvariantRelation R) (hs : InvariantRelation S),
    Function.Bijective (binaryProjection hr hs)

abbrev OrderedComplements (K : Type*) [Field K] (h : ThreeVertex H) :=
  {p : (OrientedLift K h → OrientedLift K h → Prop) ×
       (OrientedLift K h → OrientedLift K h → Prop) // Complementary p.1 p.2}

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem complement_unique (hs : Complementary R S) (hp : Complementary R P) : S = P := by
  obtain ⟨hr,hs,hb⟩ := hs
  obtain ⟨_,hp,hc'⟩ := hp
  let x := joinOrigin hc K
  have h1 := ((binary_bijective_sizes hr hs x hc hq).mp hb).1
  have h2 := ((binary_bijective_sizes hr hp x hc hq).mp hc').1
  exact partition_unique hc hq hs hp x (Nat.eq_of_mul_eq_mul_left
    (Nat.pos_of_ne_zero (size_nonzero hc hq hr x)) (h1.trans h2.symm))

include hc hq in
theorem complement_arithmetic (hpair : Complementary R S) :
    classSize R o * classSize S o = (Fintype.card K - 1)^2 ∧
    (classSize R o).Coprime (classSize S o) := by
  obtain ⟨hr,hs,hb⟩ := hpair
  exact (binary_bijective_sizes hr hs o hc hq).mp hb

def complementSizes (p : OrderedComplements K h) :
    CoprimePairs ((Fintype.card K - 1)^2) :=
  ⟨(classSize p.val.1 o,classSize p.val.2 o),complement_arithmetic o hc hq p.property⟩

theorem complement_sizes_injective : Function.Injective (complementSizes o hc hq) := by
  intro p q he
  have h1 : classSize p.val.1 o = classSize q.val.1 o := congrArg (fun r => r.val.1) he
  have h2 : classSize p.val.2 o = classSize q.val.2 o := congrArg (fun r => r.val.2) he
  obtain ⟨hp,hp',_⟩ := p.property
  obtain ⟨hq₁,hq₂,_⟩ := q.property
  exact Subtype.ext (Prod.ext (partition_unique hc hq hp hq₁ o h1)
    (partition_unique hc hq hp' hq₂ o h2))

theorem complement_sizes_surjective : Function.Surjective (complementSizes o hc hq) := by
  intro q
  obtain ⟨p,rfl⟩ := (square_pair_bijective (show Fintype.card K - 1 ≠ 0 by omega)).2 q
  have hd : p.val.1 ∣ Fintype.card K - 1 := ⟨p.val.2,p.property.1.symm⟩
  have he : p.val.2 ∣ Fintype.card K - 1 :=
    ⟨p.val.1,p.property.1.symm.trans (mul_comm _ _)⟩
  obtain ⟨R,hr,hR⟩ := (size_spectrum hc hq o _).mpr (Or.inl ⟨_,hd,rfl⟩)
  obtain ⟨S,hs,hS⟩ := (size_spectrum hc hq o _).mpr (Or.inl ⟨_,he,rfl⟩)
  have hb := (binary_bijective_iff hr hs o hc hq).mpr
    ⟨_,_,p.property.1,p.property.2,hR,hS⟩
  exact ⟨⟨(R,S),hr,hs,hb⟩,Subtype.ext (Prod.ext hR hS)⟩

def complementEquiv : OrderedComplements K h ≃ CoprimePairs (Fintype.card K - 1) :=
  (Equiv.ofBijective _ ⟨complement_sizes_injective o hc hq,complement_sizes_surjective o hc hq⟩).trans
    (coprimeSquareEquiv (by omega)).symm

theorem complement_equiv_sizes (p : OrderedComplements K h) :
    ((complementEquiv o hc hq p).val.1 ^ 2,(complementEquiv o hc hq p).val.2 ^ 2) =
      (classSize p.val.1 o,classSize p.val.2 o) := by
  have he := (coprimeSquareEquiv (show Fintype.card K - 1 ≠ 0 by omega)).apply_symm_apply
    (complementSizes o hc hq p)
  exact congrArg Subtype.val he

include hc hq in
theorem ordered_complement_count :
    Nat.card (OrderedComplements K h) = 2 ^ (Fintype.card K - 1).primeFactors.card := by
  rw [Nat.card_congr (complementEquiv (joinOrigin hc K) hc hq),coprime_pairs_count (by omega)]

#print axioms complement_unique
#print axioms complement_arithmetic
#print axioms complement_sizes_injective
#print axioms complement_sizes_surjective
#print axioms complement_equiv_sizes
#print axioms ordered_complement_count

end Effective
end ChebyshevLocal
