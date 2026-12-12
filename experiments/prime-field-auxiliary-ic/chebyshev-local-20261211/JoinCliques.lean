import SmallExtensions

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

abbrev JoinClique (A : Set (OrientedLift K h)) := A.Pairwise JoinEdge

def joinLine (h : ThreeVertex H) (i : Fin 3) (a : Kˣ) : Set (OrientedLift K h) :=
  {x | weightAt x i = a}

def FullLine (A : Set (OrientedLift K h)) := ∃ i a, A = joinLine h i a

def RigidTriangle (A : Set (OrientedLift K h)) :=
  ∃ x y z, JoinTriangle x y z ∧ ¬aligned x y z ∧ ¬SignEdge x y ∧ A = {x,y,z}

def ExceptionalFour (A : Set (OrientedLift K h)) :=
  ∃ x y z w, JoinTriangle x y z ∧ ¬aligned x y z ∧ JoinFourth x y z w ∧ A = {x,y,z,w}

theorem line_clique (h : ThreeVertex H) (i : Fin 3) (a : Kˣ) :
    JoinClique (joinLine h i a) := by
  intro x hx y hy hn
  exact edge_match.mpr ⟨hn,i,Eq.trans hx (Eq.symm hy)⟩

theorem clique_insert (hc : JoinClique A) (he : ∀ u ∈ A, JoinEdge x u) :
    JoinClique (insert x A) := by
  intro u hu v hv hn
  rcases hu with rfl|hu <;> rcases hv with rfl|hv
  · exact (hn rfl).elim
  · exact he _ hv
  · exact join_edge_symm (he _ hu)
  · exact hc hu hv hn

theorem triangle_clique (t : JoinTriangle x y z) :
    JoinClique ({x,y,z} : Set (OrientedLift K h)) := by
  apply clique_insert (clique_insert (Set.pairwise_singleton z JoinEdge) ?_)
  · rintro _ (rfl|rfl)
    · exact t.xy
    · exact t.xz
  · rintro _ rfl
    exact t.yz

theorem four_clique (t : JoinTriangle x y z) (e : JoinFourth x y z w) :
    JoinClique ({x,y,z,w} : Set (OrientedLift K h)) := by
  apply clique_insert (triangle_clique (show JoinTriangle y z w from ⟨t.yz,e.yw,e.zw⟩))
  rintro _ (rfl|rfl|rfl)
  · exact t.xy
  · exact t.xz
  · exact e.xw

theorem outside_triangle (hc : JoinClique A) (hx : x ∈ A) (hy : y ∈ A) (hz : z ∈ A)
    (hw : w ∈ A) (hn : w ∉ ({x,y,z} : Set (OrientedLift K h))) : JoinFourth x y z w := by
  simp only [Set.mem_insert_iff,Set.mem_singleton_iff,not_or] at hn
  exact ⟨hc hx hw (Ne.symm hn.1),hc hy hw (Ne.symm hn.2.1),hc hz hw (Ne.symm hn.2.2)⟩

theorem clique_alternative (hc : JoinClique A) :
    (∃ i a, A ⊆ joinLine h i a) ∨
    ∃ x ∈ A, ∃ y ∈ A, ∃ z ∈ A, JoinTriangle x y z ∧ ¬aligned x y z := by
  by_cases he : A.Nonempty
  · obtain ⟨x,hx⟩ := he
    by_cases hl : ∃ i a, A ⊆ joinLine h i a
    · exact Or.inl hl
    right
    have outside (i : Fin 3) : ∃ y ∈ A, weightAt y i ≠ weightAt x i := by
      by_contra! hn
      exact hl ⟨i,weightAt x i,fun y hy => hn y hy⟩
    obtain ⟨y,hy,hd⟩ := outside 0
    have hxy := hc hx hy (by rintro rfl; exact hd rfl)
    obtain ⟨_,i,hi⟩ := edge_match.mp hxy
    obtain ⟨z,hz,hn⟩ := outside i
    refine ⟨x,hx,y,hy,z,hz,⟨hxy,hc hx hz ?_,hc hy hz ?_⟩,?_⟩
    · rintro rfl
      exact hn rfl
    · rintro rfl
      exact hn hi.symm
    · rintro ⟨l,hl',he'⟩
      exact hn (by rw [weight_unique hxy.1 hi hl']; exact he'.symm)
  · exact Or.inl ⟨0,1,fun _ hu => (he ⟨_,hu⟩).elim⟩

#print axioms line_clique
#print axioms clique_insert
#print axioms triangle_clique
#print axioms four_clique
#print axioms outside_triangle
#print axioms clique_alternative

end Effective
end ChebyshevLocal
