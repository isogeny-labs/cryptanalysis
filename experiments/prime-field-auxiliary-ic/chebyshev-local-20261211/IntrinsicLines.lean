import LineSigns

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

variable {a b : Kˣ}

variable [Fintype K]

def GraphLine (A : Set (OrientedLift K h)) :=
  MaximumJoinClique A ∧ ∃ B : Set (OrientedLift K h), MaximumJoinClique B ∧ (A ∩ B).ncard = 1

def graphClass (A : Set (OrientedLift K h)) :=
  {B | GraphLine B ∧ parallelLines A B}

def graphClasses (K : Type*) [Field K] [Fintype K] (h : ThreeVertex H) :=
  {C : Set (Set (OrientedLift K h)) | ∃ A, GraphLine A ∧ graphClass A = C}

theorem maximum_line_cases (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K) :
    (FullLine A → MaximumJoinClique A) ∧ (MaximumJoinClique A → FullLine A ∨ ExceptionalFour A) := by
  rcases hq.eq_or_lt with he|he
  · rw [maximum_five hc he.symm]
    exact ⟨Or.inl,id⟩
  · rw [maximum_above_five hc he]
    exact ⟨id,Or.inl⟩

theorem graph_line_iff (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K) :
    GraphLine A ↔ FullLine A := by
  constructor
  · rintro ⟨ha,B,hb,hs⟩
    refine ((maximum_line_cases hc hq).2 ha).resolve_right ?_
    exact fun he => sign_no_singleton he ((maximum_line_cases hc hq).2 hb) hs
  · rintro ⟨i,a,rfl⟩
    obtain ⟨j,hj⟩ := exists_ne i
    exact ⟨(maximum_line_cases hc hq).1 ⟨i,a,rfl⟩,joinLine h j 1,
      (maximum_line_cases hc hq).1 ⟨j,1,rfl⟩,lines_cross hc hj.symm a 1⟩

theorem line_parameters (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    (he : joinLine h i a = joinLine h j b) : i = j ∧ a = b := by
  have ht : 1 < Fintype.card Kˣ := by rw [Fintype.card_units]; omega
  have hnt := Fintype.one_lt_card_iff_nontrivial.mp ht
  have hp : (i,a) = (j,b) := (entry_bijective hc).1 (Subtype.ext he)
  exact Prod.mk.inj hp

theorem graph_class_eq (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    (i : Fin 3) (a : Kˣ) : graphClass (joinLine h i a) = Set.range (joinLine (K := K) h i) := by
  ext B
  change GraphLine B ∧ parallelLines (joinLine h i a) B ↔ _
  rw [graph_line_iff hc hq]
  constructor
  · rintro ⟨⟨j,b,rfl⟩,hp⟩
    obtain rfl := (parallel_iff hc hq _ _ _ _).mp hp
    exact ⟨b,rfl⟩
  · rintro ⟨b,rfl⟩
    exact ⟨⟨i,b,rfl⟩,(parallel_iff hc hq _ _ _ _).mpr rfl⟩

theorem graph_class_size (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    (ha : GraphLine A) : (graphClass A).ncard = Fintype.card K - 1 := by
  obtain ⟨i,a,rfl⟩ := (graph_line_iff hc hq).mp ha
  have hi : Function.Injective (joinLine (K := K) h i) := fun _ _ he => (line_parameters hc hq he).2
  rw [graph_class_eq hc hq,Set.ncard_range_of_injective hi,Nat.card_eq_fintype_card,
    Fintype.card_units]

theorem graph_class_count (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K) :
    (graphClasses K h).ncard = 3 := by
  let f := fun i : Fin 3 => Set.range (joinLine (K := K) h i)
  have hi : Function.Injective f := by
    intro i j he
    have hm : joinLine h i (1 : Kˣ) ∈ f j := he ▸ (show joinLine h i (1 : Kˣ) ∈ f i from ⟨1,rfl⟩)
    obtain ⟨b,hb⟩ := hm
    exact (line_parameters hc hq hb.symm).1
  have hr : graphClasses K h = Set.range f := by
    ext C
    constructor
    · rintro ⟨A,ha,rfl⟩
      obtain ⟨i,a,rfl⟩ := (graph_line_iff hc hq).mp ha
      exact ⟨i,(graph_class_eq hc hq i a).symm⟩
    · rintro ⟨i,rfl⟩
      exact ⟨joinLine h i 1,(graph_line_iff hc hq).mpr ⟨i,1,rfl⟩,graph_class_eq hc hq i 1⟩
  rw [hr,Set.ncard_range_of_injective hi,Nat.card_fin]

#print axioms maximum_line_cases
#print axioms graph_line_iff
#print axioms line_parameters
#print axioms graph_class_eq
#print axioms graph_class_size
#print axioms graph_class_count

end Effective
end ChebyshevLocal
