import TriangleRatios

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

def SignEdge (x y : OrientedLift K h) :=
  ∃ s : Kˣ, orderOf s = 2 ∧ ∀ l, weightAt x l ≠ weightAt y l → weightRatio x y l = s

theorem fourth_ratio_iff (f : TriangleFrame x y z i j k) :
    Nonempty (Extensions x y z) ↔ weightRatio x y j = weightRatio x y k := by
  constructor
  · rintro ⟨⟨u,hu⟩⟩
    obtain ⟨hk,hj,hi⟩ := fourth_axes f hu
    rw [← triangle_ratio f,← opposite_ratio f hk hj,ratio_equal]
    exact hi
  · intro he
    obtain ⟨u,⟨hk,hj⟩,_⟩ := weight_cross x f.jk.symm (weightAt x k) (weightAt y j)
    obtain ⟨hx,hy,hz⟩ := opposite_vertices f hk.symm hj.symm
    have hi : weightAt z i = weightAt u i := by
      rw [← ratio_equal (x := x),triangle_ratio f,opposite_ratio f hk.symm hj.symm,he]
    exact ⟨⟨u,edge_match.mpr ⟨hx.symm,k,hk.symm⟩,edge_match.mpr ⟨hy.symm,j,hj.symm⟩,
      edge_match.mpr ⟨hz.symm,i,hi⟩⟩⟩

theorem equal_ratio_order (f : TriangleFrame x y z i j k)
    (he : weightRatio x y j = weightRatio x y k) : orderOf (weightRatio x y j) = 2 := by
  apply orderOf_eq_prime
  · have hp := edge_reciprocal f
    rw [← he] at hp
    rw [pow_two]
    exact hp
  · exact fun ht => f.ij (weight_unique f.tri.xy.1 f.xy (ratio_unit.mp ht))

theorem sign_edge_iff (f : TriangleFrame x y z i j k) :
    SignEdge x y ↔ weightRatio x y j = weightRatio x y k := by
  constructor
  · rintro ⟨s,_,hs⟩
    have hj : weightAt x j ≠ weightAt y j := fun he => f.ij (weight_unique f.tri.xy.1 f.xy he)
    have hk : weightAt x k ≠ weightAt y k := fun he => f.ik (weight_unique f.tri.xy.1 f.xy he)
    exact (hs j hj).trans (hs k hk).symm
  · intro he
    refine ⟨_,equal_ratio_order f he,?_⟩
    intro l hl
    rcases three_cover f.ij f.ik f.jk l with rfl|rfl|rfl
    · exact (hl f.xy).elim
    · rfl
    · exact he.symm

theorem extension_criterion (t : JoinTriangle x y z) (hn : ¬aligned x y z) :
    Subsingleton (Extensions x y z) ∧ (Nonempty (Extensions x y z) ↔ SignEdge x y) := by
  obtain ⟨a,b,c,f⟩ := frame_exists t hn
  exact ⟨fourth_unique f,(fourth_ratio_iff f).trans (sign_edge_iff f).symm⟩

theorem order_two_negative {s : Kˣ} (ho : orderOf s = 2) : s = -1 ∧ ringChar K ≠ 2 := by
  have hn : s ≠ 1 := fun he => by simp [he] at ho
  obtain ⟨b,hb⟩ := bitSign_surj s (by rw [← ho,pow_orderOf_eq_one])
  refine ⟨?_,fun hc => hn (hb.symm.trans (bitSign_two hc b))⟩
  cases b
  · exact (hn hb.symm).elim
  · exact hb.symm

theorem no_exceptional_two (t : JoinTriangle x y z) (hn : ¬aligned x y z)
    (hc : ringChar K = 2) : IsEmpty (Extensions x y z) := by
  constructor
  intro e
  obtain ⟨_,ho,_⟩ := (extension_criterion t hn).2.mp ⟨e⟩
  exact (order_two_negative ho).2 hc

#print axioms fourth_ratio_iff
#print axioms equal_ratio_order
#print axioms sign_edge_iff
#print axioms extension_criterion
#print axioms order_two_negative
#print axioms no_exceptional_two

end Effective
end ChebyshevLocal
