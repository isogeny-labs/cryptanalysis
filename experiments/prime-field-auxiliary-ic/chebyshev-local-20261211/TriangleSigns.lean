import TriangleCriterion

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

def orderedWeights (i j k : Fin 3) (x : OrientedLift K h) :=
  (weightAt x i,weightAt x j,weightAt x k)

theorem ratio_neg_iff : weightRatio x y i = -1 ↔ weightAt y i = -weightAt x i := by
  rw [weightRatio,mul_inv_eq_iff_eq_mul,neg_one_mul]

theorem fourth_negative (f : TriangleFrame x y z i j k) (e : JoinFourth x y z w) :
    weightAt y j = -weightAt x j ∧ weightAt y k = -weightAt x k ∧
    weightAt z i = -weightAt x i ∧ weightAt w i = -weightAt x i := by
  obtain ⟨hk,hj,_⟩ := fourth_axes f e
  have he := (fourth_ratio_iff f).mp ⟨⟨w,e⟩⟩
  have hn := (order_two_negative (equal_ratio_order f he)).1
  exact ⟨ratio_neg_iff.mp hn,ratio_neg_iff.mp (he.symm.trans hn),
    ratio_neg_iff.mp ((triangle_ratio f).trans hn),
    ratio_neg_iff.mp ((opposite_ratio f hk hj).trans (he.symm.trans hn))⟩

theorem fourth_patterns (f : TriangleFrame x y z i j k) (e : JoinFourth x y z w) :
    let a := weightAt x i
    let b := weightAt x j
    let c := weightAt x k
    orderedWeights i j k y = (a,-b,-c) ∧ orderedWeights i j k z = (-a,b,-c) ∧
      orderedWeights i j k w = (-a,-b,c) := by
  obtain ⟨hk,hj,_⟩ := fourth_axes f e
  obtain ⟨hy,hy',hz,hw⟩ := fourth_negative f e
  simp only [orderedWeights,← f.xy,← f.xz,← f.yz,← hk,← hj,hy,hy',hz,hw,and_self]

def signTranslate (a b c : Kˣ) : Set (Kˣ × Kˣ × Kˣ) :=
  {p | ∃ r s t : Kˣ, r^2 = 1 ∧ s^2 = 1 ∧ t^2 = 1 ∧ r*s*t = 1 ∧
    p = (r*a,s*b,t*c)}

theorem sign_translate_eq (a b c : Kˣ) :
    signTranslate a b c = {(a,b,c),(a,-b,-c),(-a,b,-c),(-a,-b,c)} := by
  ext p
  simp only [signTranslate,Set.mem_ofPred_eq,Set.mem_insert_iff,Set.mem_singleton_iff]
  constructor
  · rintro ⟨r,s,t,hr,hs,ht,hp,rfl⟩
    have he : r*s = t := (mul_eq_one_iff_eq_inv.mp hp).trans
      (inv_eq_iff_mul_eq_one.mpr (by rw [← pow_two,ht]))
    subst t
    obtain ⟨u,rfl⟩ := bitSign_surj r hr
    obtain ⟨v,rfl⟩ := bitSign_surj s hs
    cases u <;> cases v <;> simp [bitSign]
  · rintro (rfl|rfl|rfl|rfl)
    · exact ⟨1,1,1,by simp⟩
    · exact ⟨1,-1,-1,by simp⟩
    · exact ⟨-1,1,-1,by simp⟩
    · exact ⟨-1,-1,1,by simp⟩

theorem exceptional_translate (f : TriangleFrame x y z i j k) (e : JoinFourth x y z w) :
    {orderedWeights i j k x,orderedWeights i j k y,orderedWeights i j k z,orderedWeights i j k w} =
      signTranslate (weightAt x i) (weightAt x j) (weightAt x k) := by
  obtain ⟨hy,hz,hw⟩ := fourth_patterns f e
  rw [hy,hz,hw,sign_translate_eq]
  rfl

#print axioms ratio_neg_iff
#print axioms fourth_negative
#print axioms fourth_patterns
#print axioms sign_translate_eq
#print axioms exceptional_translate

end Effective
end ChebyshevLocal
