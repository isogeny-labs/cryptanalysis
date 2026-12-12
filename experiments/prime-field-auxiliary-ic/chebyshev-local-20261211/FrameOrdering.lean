import MaximumJoins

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

variable {u v : OrientedLift K h}

theorem frame_swap_xy (f : TriangleFrame x y z i j k) : TriangleFrame y x z i k j :=
  ⟨⟨join_edge_symm f.tri.xy,f.tri.yz,f.tri.xz⟩,f.xy.symm,f.yz,f.xz,f.ik,f.ij,f.jk.symm⟩

theorem frame_swap_yz (f : TriangleFrame x y z i j k) : TriangleFrame x z y j i k :=
  ⟨⟨f.tri.xz,f.tri.xy,join_edge_symm f.tri.yz⟩,f.xz,f.xy,f.yz.symm,f.ij.symm,f.jk,f.ik⟩

theorem frame_nonaligned (f : TriangleFrame x y z i j k) : ¬aligned x y z := by
  rintro ⟨l,hl,hm⟩
  exact f.ij ((weight_unique f.tri.xy.1 f.xy hl).trans (weight_unique f.tri.xz.1 hm f.xz))

theorem canonical_frame (f : TriangleFrame x y z i j k) :
    ∃ u v w, TriangleFrame u v w 0 1 2 ∧
      ({x,y,z} : Set (OrientedLift K h)) = {u,v,w} := by
  have hs := f.ij
  have ht := f.ik
  have hr := f.jk
  have hp : (i = 0 ∧ j = 1 ∧ k = 2) ∨ (i = 0 ∧ j = 2 ∧ k = 1) ∨
      (i = 1 ∧ j = 0 ∧ k = 2) ∨ (i = 1 ∧ j = 2 ∧ k = 0) ∨
      (i = 2 ∧ j = 0 ∧ k = 1) ∨ (i = 2 ∧ j = 1 ∧ k = 0) := by omega
  rcases hp with h|h|h|h|h|h <;> obtain ⟨rfl,rfl,rfl⟩ := h
  · exact ⟨_,_,_,f,rfl⟩
  · exact ⟨_,_,_,frame_swap_xy f,Set.insert_comm _ _ _⟩
  · exact ⟨_,_,_,frame_swap_yz f,by rw [Set.pair_comm y z]⟩
  · exact ⟨_,_,_,frame_swap_yz (frame_swap_xy f),by rw [Set.insert_comm x y,Set.pair_comm x z]⟩
  · exact ⟨_,_,_,frame_swap_xy (frame_swap_yz f),by rw [Set.pair_comm y z,Set.insert_comm x z]⟩
  · exact ⟨_,_,_,frame_swap_xy (frame_swap_yz (frame_swap_xy f)),by
      rw [Set.insert_comm x y,Set.pair_comm x z,Set.insert_comm y z]⟩

theorem frame_omits (f : TriangleFrame x y z i j k)
    (hu : u ∈ ({x,y,z} : Set (OrientedLift K h))) (hne : u ≠ x) :
    weightAt u k ≠ weightAt x k := by
  rcases hu with rfl|rfl|rfl
  · exact (hne rfl).elim
  · exact fun he => f.ik (weight_unique f.tri.xy.1 f.xy he.symm)
  · exact fun he => f.jk (weight_unique f.tri.xz.1 f.xz he.symm)

theorem frame_first (f : TriangleFrame x y z i j k) (g : TriangleFrame u v w i j k)
    (he : ({x,y,z} : Set (OrientedLift K h)) = {u,v,w}) : x = u := by

  have hv : v ∈ ({x,y,z} : Set (OrientedLift K h)) := by rw [he]; simp
  have hw : w ∈ ({x,y,z} : Set (OrientedLift K h)) := by rw [he]; simp
  have hx : x ∈ ({u,v,w} : Set (OrientedLift K h)) := by rw [← he]; simp
  rcases hx with rfl|rfl|rfl
  · rfl
  · exact (frame_omits f hw g.tri.yz.1.symm g.yz.symm).elim
  · exact (frame_omits f hv g.tri.yz.1 g.yz).elim

theorem frame_unique (f : TriangleFrame x y z i j k) (g : TriangleFrame u v w i j k)
    (he : ({x,y,z} : Set (OrientedLift K h)) = {u,v,w}) : x = u ∧ y = v ∧ z = w := by
  refine ⟨frame_first f g he,frame_first (frame_swap_xy f) (frame_swap_xy g) ?_,
    frame_first (frame_swap_xy (frame_swap_yz f)) (frame_swap_xy (frame_swap_yz g)) ?_⟩
  · rwa [Set.insert_comm y x,Set.insert_comm v u]
  · rwa [Set.insert_comm z x,Set.insert_comm w u,Set.pair_comm z y,Set.pair_comm w v]

#print axioms frame_swap_xy
#print axioms frame_swap_yz
#print axioms frame_nonaligned
#print axioms canonical_frame
#print axioms frame_omits
#print axioms frame_first
#print axioms frame_unique

end Effective
end ChebyshevLocal
