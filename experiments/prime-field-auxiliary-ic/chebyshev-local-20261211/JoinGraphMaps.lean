import IntrinsicLines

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

variable {e : Equiv.Perm (OrientedLift K h)}

def PreservesEdges (e : Equiv.Perm (OrientedLift K h)) :=
  ∀ x y, JoinEdge (e x) (e y) ↔ JoinEdge x y

theorem inverse_preserves (he : PreservesEdges e) : PreservesEdges e.symm := by
  intro x y
  simpa using (he (e.symm x) (e.symm y)).symm

theorem clique_image (he : PreservesEdges e) (ha : JoinClique A) : JoinClique (e '' A) := by
  rintro _ ⟨x,hx,rfl⟩ _ ⟨y,hy,rfl⟩ hn
  exact (he x y).mpr (ha hx hy (fun hxy => hn (congrArg e hxy)))

theorem image_parallel (e : Equiv.Perm (OrientedLift K h)) (A B : Set (OrientedLift K h)) :
    parallelLines (e '' A) (e '' B) ↔ parallelLines A B := by
  rw [parallelLines,parallelLines,Set.image_eq_image e.injective,
    Set.disjoint_iff_inter_eq_empty,Set.disjoint_iff_inter_eq_empty,
    ← Set.image_inter e.injective,Set.image_eq_empty]

theorem maximum_image (he : PreservesEdges e) (ha : MaximumJoinClique A) :
    MaximumJoinClique (e '' A) := by
  refine ⟨clique_image he ha.1,?_⟩
  intro B hb
  have hs := ha.2 _ (clique_image (inverse_preserves he) hb)
  rwa [Set.ncard_image_of_injective _ e.injective,← Set.ncard_image_of_injective B
    e.symm.injective]

theorem graph_line_image (he : PreservesEdges e) (ha : GraphLine A) :
    GraphLine (e '' A) := by
  obtain ⟨hm,B,hb,ht⟩ := ha
  refine ⟨maximum_image he hm,e '' B,maximum_image he hb,?_⟩
  rw [← Set.image_inter e.injective,Set.ncard_image_of_injective _ e.injective,ht]

theorem image_line_iff [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    (he : PreservesEdges e) : FullLine (e '' A) ↔ FullLine A := by
  rw [← graph_line_iff hc hq,← graph_line_iff hc hq]
  refine ⟨fun ha => ?_,graph_line_image he⟩
  simpa only [Equiv.symm_image_image] using graph_line_image (inverse_preserves he) ha

theorem image_class (he : PreservesEdges e) :
    Set.image e '' graphClass A = graphClass (e '' A) := by
  ext B
  constructor
  · rintro ⟨C,⟨hc,hp⟩,rfl⟩
    exact ⟨graph_line_image he hc,(image_parallel e A C).mpr hp⟩
  · rintro ⟨hb,hp⟩
    refine ⟨e.symm '' B,⟨graph_line_image (inverse_preserves he) hb,?_⟩,
      e.image_symm_image B⟩
    rw [← image_parallel e,Equiv.image_symm_image]
    exact hp

#print axioms inverse_preserves
#print axioms clique_image
#print axioms image_parallel
#print axioms maximum_image
#print axioms graph_line_image
#print axioms image_line_iff
#print axioms image_class

end Effective
end ChebyshevLocal
