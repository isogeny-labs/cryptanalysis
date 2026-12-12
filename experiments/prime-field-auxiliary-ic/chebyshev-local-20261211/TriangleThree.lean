import TriangleSigns

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

def fieldWeights (i j k : Fin 3) (x : OrientedLift K h) : K × K × K :=
  ((weightAt x i : K),(weightAt x j : K),(weightAt x k : K))

theorem fourth_three (f : TriangleFrame x y z i j k) (e : JoinFourth x y z w)
    (hc : ringChar K = 3) :
    let a := (weightAt x i : K)
    let b := (weightAt x j : K)
    let c := (weightAt x k : K)
    fieldWeights i j k y = (a,2*b,2*c) ∧ fieldWeights i j k z = (2*a,b,2*c) ∧
      fieldWeights i j k w = (2*a,2*b,c) := by
  have h3 : (3 : K) = 0 := by
    have hchar : CharP K 3 := ringChar.eq_iff.mp hc
    simpa using CharP.cast_eq_zero K 3
  have he : (2 : K) = -1 := eq_neg_iff_add_eq_zero.mpr (by norm_num; exact h3)
  obtain ⟨hk,hj,_⟩ := fourth_axes f e
  obtain ⟨hy,hy',hz,hw⟩ := fourth_negative f e
  simp [fieldWeights,← f.xy,← f.xz,← f.yz,← hk,← hj,hy,hy',hz,hw,he]

theorem join_edge_symm (e : JoinEdge x y) : JoinEdge y x := by
  obtain ⟨hn,a,ha⟩ := edge_match.mp e
  exact edge_match.mpr ⟨hn.symm,a,ha.symm⟩

theorem all_sign_edges (t : JoinTriangle x y z) (hn : ¬aligned x y z) :
    (Nonempty (Extensions x y z) ↔ SignEdge x y) ∧
    (Nonempty (Extensions x y z) ↔ SignEdge x z) ∧
    (Nonempty (Extensions x y z) ↔ SignEdge y z) := by
  have ta : JoinTriangle x z y := ⟨t.xz,t.xy,join_edge_symm t.yz⟩
  have tb : JoinTriangle y z x := ⟨t.yz,join_edge_symm t.xy,join_edge_symm t.xz⟩
  have ha : ¬aligned x z y := by
    rintro ⟨l,a,b⟩
    exact hn ⟨l,b,a⟩
  have hb : ¬aligned y z x := by
    rintro ⟨l,a,b⟩
    exact hn ⟨l,b.symm,b.symm.trans a⟩
  refine ⟨(extension_criterion t hn).2,?_,?_⟩
  · rw [← (extension_criterion ta ha).2]
    constructor <;> rintro ⟨⟨u,e⟩⟩ <;> exact ⟨⟨u,e.xw,e.zw,e.yw⟩⟩
  · rw [← (extension_criterion tb hb).2]
    constructor
    · rintro ⟨⟨u,e⟩⟩
      exact ⟨⟨u,e.yw,e.zw,e.xw⟩⟩
    · rintro ⟨⟨u,e⟩⟩
      exact ⟨⟨u,e.zw,e.xw,e.yw⟩⟩

#print axioms fourth_three
#print axioms join_edge_symm
#print axioms all_sign_edges

end Effective
end ChebyshevLocal
