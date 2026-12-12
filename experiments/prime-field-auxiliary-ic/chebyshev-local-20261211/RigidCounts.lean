import TriangleLabels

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

variable {p q : OrientedLift K h × NonsignUnit K}

abbrev RigidSets (K : Type*) [Field K] (h : ThreeVertex H) :=
  {A : Set (OrientedLift K h) // RigidTriangle A}

def labelsTriangle (p : OrientedLift K h × NonsignUnit K) (A : Set (OrientedLift K h)) :=
  ∃ y z, TriangleFrame p.1 y z 0 1 2 ∧ weightRatio p.1 y 1 = p.2.val ∧ A = {p.1,y,z}

theorem labels_triangle_exists (p : OrientedLift K h × NonsignUnit K) :
    ∃ A : RigidSets K h, labelsTriangle p A.val := by
  obtain ⟨y,z,f,hr⟩ := frame_at_ratio p.1 p.2
  have ha := (rigid_frame_iff f).mpr (by rw [hr]; exact p.2.property)
  exact ⟨⟨_,ha⟩,y,z,f,hr,rfl⟩

def labeledTriangle (p : OrientedLift K h × NonsignUnit K) :=
  (labels_triangle_exists p).choose

theorem labels_triangle_unique (ha : labelsTriangle p A) (hb : labelsTriangle p B) : A = B := by
  obtain ⟨y,z,f,he,rfl⟩ := ha
  obtain ⟨u,v,g,hg,rfl⟩ := hb
  obtain ⟨rfl,rfl⟩ := frame_ratio_unique f g (he.trans hg.symm)
  rfl

theorem labels_unique (ha : labelsTriangle p A) (hb : labelsTriangle q A) : p = q := by
  obtain ⟨y,z,f,he,hA⟩ := ha
  obtain ⟨u,v,g,hg,hB⟩ := hb
  obtain ⟨hx,rfl,rfl⟩ := frame_unique f g (hA.symm.trans hB)
  exact Prod.ext hx (Subtype.ext (he.symm.trans (by rw [hx]; exact hg)))

theorem labeled_bijective : Function.Bijective (labeledTriangle (K := K) (h := h)) := by
  have spec (r : OrientedLift K h × NonsignUnit K) :
      labelsTriangle r (labeledTriangle r).val := (labels_triangle_exists r).choose_spec
  constructor
  · intro p q he
    have ha := spec p
    rw [he] at ha
    exact labels_unique ha (spec q)
  · intro S
    obtain ⟨x,y,z,t,hn,_,hs⟩ := S.property
    obtain ⟨i,j,k,f⟩ := frame_exists t hn
    obtain ⟨u,v,w,g,he⟩ := canonical_frame f
    have hr : RigidTriangle ({u,v,w} : Set (OrientedLift K h)) := (hs.trans he) ▸ S.property
    let p : OrientedLift K h × NonsignUnit K := (u,⟨_,(rigid_frame_iff g).mp hr⟩)
    exact ⟨p,Subtype.ext (labels_triangle_unique (spec p) ⟨v,w,g,rfl,hs.trans he⟩)⟩

theorem nonsign_card (K : Type*) [Field K] [Fintype K] :
    Nat.card (NonsignUnit K) = Fintype.card K - 1 - Nat.card (Signs K) := by
  unfold NonsignUnit Signs
  rw [Nat.card_eq_fintype_card,Nat.card_eq_fintype_card,
    Fintype.card_subtype_compl (fun r : Kˣ => r^2 = 1),Fintype.card_units]

theorem rigid_count (K : Type*) [Field K] [Fintype K] (hc : IsConj h.val h.val⁻¹) :
    Nat.card (RigidSets K h) =
      (Fintype.card K - 1)^2 * (Fintype.card K - 1 - Nat.card (Signs K)) := by
  rw [← Nat.card_congr (Equiv.ofBijective _ labeled_bijective),Nat.card_prod,
    lift_count K hc,nonsign_card]

#print axioms labels_triangle_exists
#print axioms labels_triangle_unique
#print axioms labels_unique
#print axioms labeled_bijective
#print axioms nonsign_card
#print axioms rigid_count

end Effective
end ChebyshevLocal
