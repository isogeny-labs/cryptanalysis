import FrameOrdering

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

abbrev NonsignUnit (K : Type*) [Field K] := {r : Kˣ // r^2 ≠ 1}

theorem frame_sign_square (f : TriangleFrame x y z i j k) :
    SignEdge x y ↔ weightRatio x y j ^ 2 = 1 := by
  rw [sign_edge_iff f,pow_two]
  constructor
  · intro he
    exact (congrArg (fun a => weightRatio x y j * a) he).trans (edge_reciprocal f)
  · intro he
    exact mul_left_cancel (he.trans (edge_reciprocal f).symm)

theorem rigid_frame_iff (f : TriangleFrame x y z i j k) :
    RigidTriangle ({x,y,z} : Set (OrientedLift K h)) ↔ weightRatio x y j ^ 2 ≠ 1 := by
  rw [ne_eq,← frame_sign_square f]
  constructor
  · intro ha he
    obtain ⟨⟨w,e⟩⟩ := (extension_criterion f.tri (frame_nonaligned f)).2.mpr he
    have ht : ({x,y,z} : Set (OrientedLift K h)) = {x,y,z,w} :=
      (rigid_maximal ha).eq_of_le (four_clique f.tri e) (by
        rintro _ (rfl|rfl|rfl) <;> simp)
    have hw : w ∈ ({x,y,z} : Set (OrientedLift K h)) := by rw [ht]; simp
    rcases hw with rfl|rfl|rfl
    · exact e.xw.1 rfl
    · exact e.yw.1 rfl
    · exact e.zw.1 rfl
  · exact fun hn => ⟨x,y,z,f.tri,frame_nonaligned f,hn,rfl⟩

theorem frame_at_ratio (x : OrientedLift K h) (r : NonsignUnit K) :
    ∃ y z, TriangleFrame x y z 0 1 2 ∧ weightRatio x y 1 = r.val := by
  have hn : r.val ≠ 1 := fun he => r.property (by rw [he,one_pow])
  have h01 : (0 : Fin 3) ≠ 1 := by decide
  have h02 : (0 : Fin 3) ≠ 2 := by decide
  have h12 : (1 : Fin 3) ≠ 2 := by decide
  obtain ⟨y,⟨ya,yb⟩,_⟩ := weight_cross x h01 (weightAt x 0) (r.val*weightAt x 1)
  obtain ⟨z,⟨za,zb⟩,_⟩ := weight_cross x h01 (r.val*weightAt x 0) (weightAt x 1)
  have hy : x ≠ y := by rintro rfl; exact hn (mul_eq_right.mp yb.symm)
  have hz : x ≠ z := by rintro rfl; exact hn (mul_eq_right.mp za.symm)
  have hyz : y ≠ z := by rintro rfl; exact hn (mul_eq_right.mp (za.symm.trans ya))
  have hp := weight_prod y h01 h02 h12
  have hab : weightAt y 0 * weightAt y 1 = weightAt z 0 * weightAt z 1 := by
    rw [ya,yb,za,zb]; ac_rfl
  rw [hab] at hp
  have he := mul_left_cancel (hp.trans (weight_prod z h01 h02 h12).symm)
  have t : JoinTriangle x y z := ⟨edge_match.mpr ⟨hy,0,ya.symm⟩,
    edge_match.mpr ⟨hz,1,zb.symm⟩,edge_match.mpr ⟨hyz,2,he⟩⟩
  exact ⟨y,z,⟨t,ya.symm,zb.symm,he,h01,h02,h12⟩,mul_inv_eq_iff_eq_mul.mpr yb⟩

theorem frame_ratio_unique (f : TriangleFrame x y z i j k) (g : TriangleFrame x u v i j k)
    (he : weightRatio x y j = weightRatio x u j) : y = u ∧ z = v := by
  have hu := two_weights_determine f.ij (f.xy.symm.trans g.xy) (ratio_equal.mp he)
  subst u
  exact ⟨rfl,two_weights_determine f.jk (f.xz.symm.trans g.xz) (f.yz.symm.trans g.yz)⟩

#print axioms frame_sign_square
#print axioms rigid_frame_iff
#print axioms frame_at_ratio
#print axioms frame_ratio_unique

end Effective
end ChebyshevLocal
