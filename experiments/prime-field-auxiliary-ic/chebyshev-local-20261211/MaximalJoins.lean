import JoinCliques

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

theorem rigid_bound (t : JoinTriangle x y z) (hn : ¬aligned x y z) (hs : ¬SignEdge x y)
    (hc : JoinClique A) (hx : x ∈ A) (hy : y ∈ A) (hz : z ∈ A) :
    A ⊆ ({x,y,z} : Set _) := by
  intro u hu
  by_contra he
  exact hs ((extension_criterion t hn).2.mp ⟨⟨u,outside_triangle hc hx hy hz hu he⟩⟩)

theorem exceptional_bound (t : JoinTriangle x y z) (hn : ¬aligned x y z)
    (e : JoinFourth x y z w) (hc : JoinClique A) (hx : x ∈ A) (hy : y ∈ A) (hz : z ∈ A) :
    A ⊆ ({x,y,z,w} : Set _) := by
  intro u hu
  by_cases he : u ∈ ({x,y,z} : Set (OrientedLift K h))
  · rcases he with rfl|rfl|rfl <;> simp
  have hf := outside_triangle hc hx hy hz hu he
  have heq : u = w := congrArg Subtype.val ((extension_criterion t hn).1.elim ⟨u,hf⟩ ⟨w,e⟩)
  simp [heq]

theorem rigid_maximal (ha : RigidTriangle A) : Maximal JoinClique A := by
  obtain ⟨x,y,z,t,hn,hs,rfl⟩ := ha
  refine ⟨triangle_clique t,?_⟩
  intro B hb he
  exact rigid_bound t hn hs hb (he (by simp)) (he (by simp)) (he (by simp))

theorem exceptional_maximal (ha : ExceptionalFour A) : Maximal JoinClique A := by
  obtain ⟨x,y,z,w,t,hn,e,rfl⟩ := ha
  refine ⟨four_clique t e,?_⟩
  intro B hb he
  exact exceptional_bound t hn e hb (he (by simp)) (he (by simp)) (he (by simp))

theorem maximal_shapes (hm : Maximal JoinClique A) :
    FullLine A ∨ RigidTriangle A ∨ ExceptionalFour A := by
  rcases clique_alternative hm.1 with ⟨i,a,hl⟩|⟨x,hx,y,hy,z,hz,t,hn⟩
  · exact Or.inl ⟨i,a,hm.eq_of_le (line_clique h i a) hl⟩
  right
  by_cases hs : SignEdge x y
  · obtain ⟨⟨w,e⟩⟩ := (extension_criterion t hn).2.mpr hs
    exact Or.inr ⟨x,y,z,w,t,hn,e,hm.eq_of_le (four_clique t e)
      (exceptional_bound t hn e hm.1 hx hy hz)⟩
  · exact Or.inl ⟨x,y,z,t,hn,hs,hm.eq_of_le (triangle_clique t)
      (rigid_bound t hn hs hm.1 hx hy hz)⟩

theorem exceptional_sign_set (ha : ExceptionalFour A) :
    ringChar K ≠ 2 ∧ ∃ x ∈ A, ∃ i j k : Fin 3, i ≠ j ∧ i ≠ k ∧ j ≠ k ∧
      orderedWeights i j k '' A =
        signTranslate (weightAt x i) (weightAt x j) (weightAt x k) := by
  obtain ⟨x,y,z,w,t,hn,e,rfl⟩ := ha
  obtain ⟨i,j,k,f⟩ := frame_exists t hn
  refine ⟨fun h2 => (no_exceptional_two t hn h2).false ⟨w,e⟩,
    x,by simp,i,j,k,f.ij,f.ik,f.jk,?_⟩
  simp only [Set.image_insert_eq,Set.image_singleton]
  exact exceptional_translate f e

theorem rigid_size (ha : RigidTriangle A) : A.ncard = 3 := by
  obtain ⟨x,y,z,t,_,_,rfl⟩ := ha
  rw [Set.ncard_insert_of_notMem (by simp [t.xy.1,t.xz.1]),Set.ncard_pair t.yz.1]

theorem exceptional_size (ha : ExceptionalFour A) : A.ncard = 4 := by
  obtain ⟨x,y,z,w,t,_,e,rfl⟩ := ha
  rw [Set.ncard_insert_of_notMem (by simp [t.xy.1,t.xz.1,e.xw.1]),
    Set.ncard_insert_of_notMem (by simp [t.yz.1,e.yw.1]),Set.ncard_pair e.zw.1]

#print axioms rigid_bound
#print axioms exceptional_bound
#print axioms rigid_maximal
#print axioms exceptional_maximal
#print axioms maximal_shapes
#print axioms exceptional_sign_set
#print axioms rigid_size
#print axioms exceptional_size

end Effective
end ChebyshevLocal
