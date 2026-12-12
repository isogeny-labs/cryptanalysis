import SignBlockCounts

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

abbrev LineSets (K : Type*) [Field K] (h : ThreeVertex H) :=
  {A : Set (OrientedLift K h) // FullLine A}

def lineFromEntry (h : ThreeVertex H) (p : Fin 3 × Kˣ) : LineSets K h :=
  ⟨joinLine h p.1 p.2,p.1,p.2,rfl⟩

theorem entry_bijective [Nontrivial Kˣ] (hc : IsConj h.val h.val⁻¹) :
    Function.Bijective (lineFromEntry (K := K) h) := by
  constructor
  · rintro ⟨i,a⟩ ⟨j,b⟩ he
    have hl : joinLine h i a = joinLine h j b := congrArg Subtype.val he
    have hij : i = j := by
      by_contra hn
      obtain ⟨c,hc'⟩ := exists_ne b
      obtain ⟨u,hu⟩ := (join_line_chart hc hn a).2 c
      have hb : weightAt u.val j = b := (show u.val ∈ joinLine h j b from hl ▸ u.property)
      exact hc' (hu.symm.trans hb)
    subst j
    obtain ⟨l,hl'⟩ := exists_ne i
    obtain ⟨u,_⟩ := (join_line_chart hc hl'.symm a).2 1
    have hb : weightAt u.val i = b := (show u.val ∈ joinLine h i b from hl ▸ u.property)
    exact Prod.ext rfl ((show weightAt u.val i = a from u.property).symm.trans hb)
  · rintro ⟨A,i,a,rfl⟩
    exact ⟨(i,a),rfl⟩

theorem line_count_distinct (K : Type*) [Field K] [Fintype K] (hc : IsConj h.val h.val⁻¹)
    (hq : 3 ≤ Fintype.card K) :
    Nat.card (LineSets K h) = 3 * (Fintype.card K - 1) := by
  have ht : 1 < Fintype.card Kˣ := by rw [Fintype.card_units]; omega
  have hnt := Fintype.one_lt_card_iff_nontrivial.mp ht
  rw [← Nat.card_congr (Equiv.ofBijective _ (entry_bijective (K := K) hc)),
    Nat.card_prod,Nat.card_fin,Nat.card_eq_fintype_card,Fintype.card_units]

theorem rigid_not_line (ha : RigidTriangle A) : ¬FullLine A := by
  obtain ⟨x,y,z,_,hn,_,rfl⟩ := ha
  rintro ⟨l,a,he⟩
  have hw (v : OrientedLift K h) (hv : v ∈ ({x,y,z} : Set _)) : weightAt v l = a := by
    rw [he] at hv
    exact hv
  exact hn ⟨l,(hw x (by simp)).trans (hw y (by simp)).symm,
    (hw x (by simp)).trans (hw z (by simp)).symm⟩

theorem exceptional_not_rigid (ha : ExceptionalFour A) : ¬RigidTriangle A := by
  intro ht
  have hs := (rigid_size ht).symm.trans (exceptional_size ha)
  contradiction

theorem disjoint_clique_types (K : Type*) [Field K] (h : ThreeVertex H) :
    let L := {A : Set (OrientedLift K h) | FullLine A}
    let T := {A : Set (OrientedLift K h) | RigidTriangle A}
    let E := {A : Set (OrientedLift K h) | ExceptionalFour A}
    Disjoint L T ∧ Disjoint L E ∧ Disjoint T E :=
  ⟨Set.disjoint_left.mpr (fun _ hl ht => rigid_not_line ht hl),
    Set.disjoint_left.mpr (fun _ hl he => exceptional_not_line he hl),
    Set.disjoint_left.mpr (fun _ ht he => exceptional_not_rigid he ht)⟩

#print axioms entry_bijective
#print axioms line_count_distinct
#print axioms rigid_not_line
#print axioms exceptional_not_rigid
#print axioms disjoint_clique_types

end Effective
end ChebyshevLocal
