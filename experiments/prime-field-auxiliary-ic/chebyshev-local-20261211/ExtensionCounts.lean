import TriangleThree

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

def alignedPoint (t : JoinTriangle x y z) (ha : aligned x y z) : WithInverter x y :=
  ⟨⟨z,t.xz.1.symm,t.yz.1.symm,t.xz.2,t.yz.2⟩,(triple_inversion x y z).mpr ha⟩

def furtherPoints (t : JoinTriangle x y z) (hy : weightAt x i = weightAt y i)
    (hz : weightAt x i = weightAt z i) :
    Extensions x y z ≃ {u : WithInverter x y // u ≠ alignedPoint t ⟨i,hy,hz⟩} where
  toFun u :=
    let e := u.property
    let ha : aligned x y u.val := ⟨i,hy,aligned_fourth t hy hz e⟩
    ⟨alignedPoint ⟨t.xy,e.xw,e.yw⟩ ha,
      fun he => e.zw.1 (congrArg (fun v : WithInverter x y => v.val.val) he).symm⟩
  invFun u := ⟨u.val.val.val,(line_extension_iff t hy hz).mpr
    ⟨u.val.val.property.1,u.val.val.property.2.1,
     fun he => u.property (Subtype.ext (Subtype.ext he)),line_weight t.xy.1 hy u.val⟩⟩
  left_inv _ := rfl
  right_inv _ := rfl

theorem aligned_count [Fintype K] (t : JoinTriangle x y z) (ha : aligned x y z) :
    Nat.card (Extensions x y z) = (Fintype.card K - 1) - 3 := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  obtain ⟨l,hy,hz⟩ := ha
  rw [Nat.card_congr (furtherPoints t hy hz),excluded_card,line_count t.xy.1 t.xy.2]
  omega

theorem nonaligned_count (t : JoinTriangle x y z) (hn : ¬aligned x y z) :
    Nat.card (Extensions x y z) = if SignEdge x y then 1 else 0 := by
  obtain ⟨hs,he⟩ := extension_criterion t hn
  split
  next ha => exact Nat.card_eq_one_iff_unique.mpr ⟨hs,he.mpr ha⟩
  next ha =>
    let _ : IsEmpty (Extensions x y z) := ⟨fun e => ha (he.mp ⟨e⟩)⟩
    simp

theorem extension_count [Fintype K] (t : JoinTriangle x y z) :
    Nat.card (Extensions x y z) = if aligned x y z then Fintype.card K - 4
      else if SignEdge x y then 1 else 0 := by
  split
  next ha => rw [aligned_count t ha]; omega
  next hn => exact nonaligned_count t hn

#print axioms aligned_count
#print axioms nonaligned_count
#print axioms extension_count

end Effective
end ChebyshevLocal
