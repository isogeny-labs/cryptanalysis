import MaximalLines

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

def signBlock (x : OrientedLift K h) : Set (OrientedLift K h) :=
  {u | ∀ l, weightAt u l = weightAt x l ∨ weightAt u l = -weightAt x l}

theorem two_weights_determine (hne : i ≠ j) (hi : weightAt x i = weightAt y i)
    (hj : weightAt x j = weightAt y j) : x = y := by
  by_contra hn
  exact hne (weight_unique hn hi hj)

theorem completed_block (f : TriangleFrame x y z i j k) (e : JoinFourth x y z w) :
    signBlock x = {x,y,z,w} := by
  obtain ⟨hk,hj,_⟩ := fourth_axes f e
  obtain ⟨hy,hy',hz,hw⟩ := fourth_negative f e
  ext u
  simp only [signBlock,Set.mem_ofPred_eq,Set.mem_insert_iff,Set.mem_singleton_iff]
  constructor
  · intro hu
    rcases hu i with a|a <;> rcases hu j with b|b
    · exact Or.inl (two_weights_determine f.ij a b)
    · exact Or.inr (Or.inl (two_weights_determine f.ij (a.trans f.xy) (b.trans hy.symm)))
    · exact Or.inr (Or.inr (Or.inl (two_weights_determine f.ij (a.trans hz.symm) (b.trans f.xz))))
    · exact Or.inr (Or.inr (Or.inr (two_weights_determine f.ij (a.trans hw.symm)
        (b.trans (hy.symm.trans hj)))))
  · rintro (rfl|rfl|rfl|rfl) l <;>
      rcases three_cover f.ij f.ik f.jk l with rfl|rfl|rfl <;>
      simp [← f.xy,← f.xz,← f.yz,← hk,← hj,hy,hy',hz,hw]

theorem unit_ne_neg (hc : ringChar K ≠ 2) (a : Kˣ) : a ≠ -a := by
  intro he
  have ht : bitSign K false = bitSign K true := by
    apply (mul_left_inj a).mp
    change (1:Kˣ)*a = -1*a
    rw [one_mul,neg_one_mul,he,neg_neg]
    exact he.symm
  exact Bool.false_ne_true (bitSign_inj hc ht)

theorem block_exceptional (x : OrientedLift K h) (hc : ringChar K ≠ 2) :
    ExceptionalFour (signBlock x) := by
  have h01 : (0 : Fin 3) ≠ 1 := by decide
  have h02 : (0 : Fin 3) ≠ 2 := by decide
  have h12 : (1 : Fin 3) ≠ 2 := by decide
  obtain ⟨y,⟨ya,yb⟩,_⟩ := weight_cross x h01 (weightAt x 0) (-weightAt x 1)
  obtain ⟨z,⟨za,zb⟩,_⟩ := weight_cross x h01 (-weightAt x 0) (weightAt x 1)
  have hy : x ≠ y := by rintro rfl; exact unit_ne_neg hc _ yb
  have hz : x ≠ z := by rintro rfl; exact unit_ne_neg hc _ za
  have hyz : y ≠ z := by rintro rfl; exact unit_ne_neg hc _ (ya.symm.trans za)
  have hab : weightAt y 0 * weightAt y 1 = weightAt z 0 * weightAt z 1 := by
    rw [ya,yb,za,zb,mul_neg,neg_mul]
  have hlast : weightAt y 2 = weightAt z 2 := by
    have hp := weight_prod y h01 h02 h12
    rw [hab] at hp
    exact mul_left_cancel (hp.trans (weight_prod z h01 h02 h12).symm)
  have t : JoinTriangle x y z := ⟨edge_match.mpr ⟨hy,0,ya.symm⟩,
    edge_match.mpr ⟨hz,1,zb.symm⟩,edge_match.mpr ⟨hyz,2,hlast⟩⟩
  have f : TriangleFrame x y z 0 1 2 := ⟨t,ya.symm,zb.symm,hlast,h01,h02,h12⟩
  have hn : ¬aligned x y z := by
    rintro ⟨l,a,b⟩
    exact h01 ((weight_unique hy f.xy a).trans (weight_unique hz b f.xz))
  have hr := ratio_neg_iff.mpr yb
  have he : weightRatio x y 1 = weightRatio x y 2 := by
    apply (mul_right_inj (weightRatio x y 1)).mp
    rw [edge_reciprocal f,hr]
    simp
  obtain ⟨⟨w,e⟩⟩ := (fourth_ratio_iff f).mpr he
  exact ⟨x,y,z,w,t,hn,e,completed_block f e⟩

theorem sign_clique_iff : ExceptionalFour A ↔ ringChar K ≠ 2 ∧ ∃ x, A = signBlock x := by
  constructor
  · intro ha
    refine ⟨(exceptional_sign_set ha).1,?_⟩
    obtain ⟨x,y,z,w,t,hn,e,rfl⟩ := ha
    obtain ⟨a,b,c,f⟩ := frame_exists t hn
    exact ⟨x,(completed_block f e).symm⟩
  · rintro ⟨hc,x,rfl⟩
    exact block_exceptional x hc

#print axioms two_weights_determine
#print axioms completed_block
#print axioms unit_ne_neg
#print axioms block_exceptional
#print axioms sign_clique_iff

end Effective
end ChebyshevLocal
