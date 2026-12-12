import SmallJoinGraphs

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

def JoinEdge (x y : OrientedLift K h) :=
  x ≠ y ∧ (jointInverters x.val y.val).Nonempty

theorem edge_match : JoinEdge x y ↔ x ≠ y ∧ ∃ i, weightAt x i = weightAt y i :=
  and_congr Iff.rfl (weight_match x y)

structure JoinTriangle (x y z : OrientedLift K h) : Prop where
  xy : JoinEdge x y
  xz : JoinEdge x z
  yz : JoinEdge y z

structure JoinFourth (x y z w : OrientedLift K h) : Prop where
  xw : JoinEdge x w
  yw : JoinEdge y w
  zw : JoinEdge z w

abbrev Extensions (x y z : OrientedLift K h) := {w // JoinFourth x y z w}

theorem fourth_swap (e : JoinFourth x y z w) : JoinTriangle x y z →
    JoinTriangle x y w ∧ JoinFourth x y w z := by
  intro t
  obtain ⟨hn,l,hl⟩ := edge_match.mp e.zw
  exact ⟨⟨t.xy,e.xw,e.yw⟩,t.xz,t.yz,edge_match.mpr ⟨hn.symm,l,hl.symm⟩⟩

theorem three_cover (hij : i ≠ j) (hik : i ≠ k) (hjk : j ≠ k) (l : Fin 3) :
    l = i ∨ l = j ∨ l = k := by omega

theorem aligned_fourth (t : JoinTriangle x y z)
    (hy : weightAt x i = weightAt y i) (hz : weightAt x i = weightAt z i)
    (e : JoinFourth x y z w) : weightAt x i = weightAt w i := by
  obtain ⟨_,a,ha⟩ := edge_match.mp e.xw
  obtain ⟨_,b,hb⟩ := edge_match.mp e.yw
  obtain ⟨_,c,hc⟩ := edge_match.mp e.zw
  by_contra hn
  have hia : i ≠ a := fun he => hn (by rw [he]; exact ha)
  have hib : i ≠ b := fun he => hn (hy.trans (by rw [he]; exact hb))
  have hic : i ≠ c := fun he => hn (hz.trans (by rw [he]; exact hc))
  have hab : a ≠ b := by
    rintro rfl
    exact hia (weight_unique t.xy.1 hy (ha.trans hb.symm))
  rcases three_cover hia hib hab c with he|he|he
  · exact hic he.symm
  · subst c
    exact hia (weight_unique t.xz.1 hz (ha.trans hc.symm))
  · subst c
    exact hib (weight_unique t.yz.1 (hy.symm.trans hz) (hb.trans hc.symm))

theorem line_extension_iff (t : JoinTriangle x y z)
    (hy : weightAt x i = weightAt y i) (hz : weightAt x i = weightAt z i) :
    JoinFourth x y z w ↔ w ≠ x ∧ w ≠ y ∧ w ≠ z ∧ weightAt x i = weightAt w i := by
  constructor
  · intro e
    exact ⟨e.xw.1.symm,e.yw.1.symm,e.zw.1.symm,aligned_fourth t hy hz e⟩
  · rintro ⟨a,b,c,he⟩
    exact ⟨edge_match.mpr ⟨a.symm,i,he⟩,edge_match.mpr ⟨b.symm,i,hy.symm.trans he⟩,
      edge_match.mpr ⟨c.symm,i,hz.symm.trans he⟩⟩

#print axioms edge_match
#print axioms fourth_swap
#print axioms three_cover
#print axioms aligned_fourth
#print axioms line_extension_iff

end Effective
end ChebyshevLocal
