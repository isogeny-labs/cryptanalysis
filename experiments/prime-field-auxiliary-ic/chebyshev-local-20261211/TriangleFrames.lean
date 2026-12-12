import TriangleLines

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

structure TriangleFrame (x y z : OrientedLift K h) (i j k : Fin 3) : Prop where
  tri : JoinTriangle x y z
  xy : weightAt x i = weightAt y i
  xz : weightAt x j = weightAt z j
  yz : weightAt y k = weightAt z k
  ij : i ≠ j
  ik : i ≠ k
  jk : j ≠ k

theorem frame_exists (t : JoinTriangle x y z) (hn : ¬aligned x y z) :
    ∃ i j k, TriangleFrame x y z i j k := by
  obtain ⟨_,a,ha⟩ := edge_match.mp t.xy
  obtain ⟨_,b,hb⟩ := edge_match.mp t.xz
  obtain ⟨_,c,hc⟩ := edge_match.mp t.yz
  refine ⟨a,b,c,t,ha,hb,hc,?_,?_,?_⟩
  · rintro rfl
    exact hn ⟨a,ha,hb⟩
  · rintro rfl
    exact hn ⟨a,ha,ha.trans hc⟩
  · rintro rfl
    have he := weight_unique t.xy.1 ha (hb.trans hc.symm)
    exact hn ⟨b,hb.trans hc.symm,hb⟩

theorem fourth_axes (f : TriangleFrame x y z i j k) (e : JoinFourth x y z w) :
    weightAt x k = weightAt w k ∧ weightAt y j = weightAt w j ∧
    weightAt z i = weightAt w i := by
  obtain ⟨_,a,ha⟩ := edge_match.mp e.xw
  obtain ⟨_,b,hb⟩ := edge_match.mp e.yw
  obtain ⟨_,c,hc⟩ := edge_match.mp e.zw
  have out : weightAt x i ≠ weightAt w i := by
    intro ht
    obtain ⟨t',e'⟩ := fourth_swap e f.tri
    exact f.ij (weight_unique f.tri.xz.1 (aligned_fourth t' f.xy ht e') f.xz)
  have hai : a ≠ i := fun he => out (by rw [← he]; exact ha)
  have hbi : b ≠ i := fun he => out (f.xy.trans (by rw [← he]; exact hb))
  have hab : a ≠ b := by
    rintro rfl
    exact hai (weight_unique f.tri.xy.1 (ha.trans hb.symm) f.xy)
  have hleft : a = k := by
    rcases three_cover f.ij f.ik f.jk a with he|he|he
    · exact (hai he).elim
    · subst a
      have hb' : b = k := by
        rcases three_cover f.ij f.ik f.jk b with ht|ht|ht
        · exact (hbi ht).elim
        · exact (hab ht.symm).elim
        · exact ht
      subst b
      exact (f.jk (weight_unique e.zw.1 (f.xz.symm.trans ha) (f.yz.symm.trans hb))).elim
    · exact he
  subst a
  have hright : b = j := by
    rcases three_cover f.ij f.ik f.jk b with ht|ht|ht
    · exact (hbi ht).elim
    · exact ht
    · exact (hab ht.symm).elim
  subst b
  refine ⟨ha,hb,?_⟩
  rcases three_cover f.ij f.ik f.jk c with he|he|he
  · rwa [← he]
  · subst c
    exact (f.jk (weight_unique f.tri.yz.1 (hb.trans hc.symm) f.yz)).elim
  · subst c
    exact (f.jk (weight_unique f.tri.xz.1 f.xz (ha.trans hc.symm))).elim

theorem fourth_unique (f : TriangleFrame x y z i j k) : Subsingleton (Extensions x y z) := by
  constructor
  rintro ⟨u,hu⟩ ⟨v,hv⟩
  apply Subtype.ext
  by_contra hn
  obtain ⟨a,b,_⟩ := fourth_axes f hu
  obtain ⟨c,d,_⟩ := fourth_axes f hv
  exact f.jk (weight_unique (show u ≠ v from hn) (b.symm.trans d) (a.symm.trans c))

#print axioms frame_exists
#print axioms fourth_axes
#print axioms fourth_unique

end Effective
end ChebyshevLocal
