import MaximalJoins

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

variable {A B : Set (OrientedLift K h)}

theorem join_line_chart (hc : IsConj h.val h.val⁻¹) (hn : i ≠ j) (a : Kˣ) :
    Function.Bijective (fun u : ↥(joinLine h i a) => weightAt u.val j) := by
  constructor
  · rintro ⟨x,hx⟩ ⟨y,hy⟩ he
    apply Subtype.ext
    by_contra hne
    exact hn (weight_unique (show x ≠ y from hne)
      (show weightAt x i = weightAt y i from Eq.trans hx (Eq.symm hy)) he)
  · intro b
    let u := (liftChart K hc).symm (1,1)
    obtain ⟨y,⟨hy,hb⟩,_⟩ := weight_cross u hn a b
    exact ⟨⟨y,hy⟩,hb⟩

variable [Fintype K]

theorem line_size (hc : IsConj h.val h.val⁻¹) (ha : FullLine A) :
    A.ncard = Fintype.card K - 1 := by
  obtain ⟨l,a,rfl⟩ := ha
  obtain ⟨m,hm⟩ := exists_ne l
  change Nat.card ↥(joinLine h l a) = _
  rw [Nat.card_congr (Equiv.ofBijective _ (join_line_chart hc hm.symm a)),
    Nat.card_eq_fintype_card,Fintype.card_units]

theorem line_maximal (hc : IsConj h.val h.val⁻¹) (hq : 4 ≤ Fintype.card K) (ha : FullLine A) :
    Maximal JoinClique A := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  have hl : 2 < A.ncard := by rw [line_size hc ha]; omega
  obtain ⟨x,y,z,hx,hy,hz,hxy,hxz,hyz⟩ := (Set.two_lt_ncard_iff (Set.toFinite A)).mp hl
  obtain ⟨i,a,rfl⟩ := ha
  have he := line_clique h i a
  have t : JoinTriangle x y z := ⟨he hx hy hxy,he hx hz hxz,he hy hz hyz⟩
  refine ⟨he,?_⟩
  intro B hb hab w hw
  by_cases hn : w ∈ ({x,y,z} : Set (OrientedLift K h))
  · rcases hn with rfl|rfl|rfl <;> assumption
  have e := outside_triangle hb (hab hx) (hab hy) (hab hz) hw hn
  have heq := aligned_fourth (i := i) t (Eq.trans hx (Eq.symm hy)) (Eq.trans hx (Eq.symm hz)) e
  exact heq.symm.trans hx

theorem maximal_join_iff (hc : IsConj h.val h.val⁻¹) (hq : 4 ≤ Fintype.card K) :
    Maximal JoinClique A ↔ FullLine A ∨ RigidTriangle A ∨ ExceptionalFour A := by
  refine ⟨maximal_shapes,?_⟩
  rintro (ha|ha|ha)
  · exact line_maximal hc hq ha
  · exact rigid_maximal ha
  · exact exceptional_maximal ha

theorem clique_extend_maximal (ha : JoinClique A) :
    ∃ B, Maximal JoinClique B ∧ A ⊆ B := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  let C := {B : Set (OrientedLift K h) | JoinClique B ∧ A ⊆ B}
  obtain ⟨B,hB,hmax⟩ := (Set.toFinite C).exists_maximal ⟨A,ha,Set.Subset.rfl⟩
  exact ⟨B,⟨hB.1,fun D hd hle => hmax ⟨hd,Set.Subset.trans hB.2 hle⟩ hle⟩,hB.2⟩

#print axioms join_line_chart
#print axioms line_size
#print axioms line_maximal
#print axioms maximal_join_iff
#print axioms clique_extend_maximal

end Effective
end ChebyshevLocal
