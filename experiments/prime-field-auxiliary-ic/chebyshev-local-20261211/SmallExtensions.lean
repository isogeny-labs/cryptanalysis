import ExtensionCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

variable [Fintype K]

theorem no_triangle_field_two (hq : Fintype.card K = 2) : ¬JoinTriangle x y z := by
  intro t
  have hc := ((six_exists x.val).mp x.property).1
  have hs := (singleton_lifts hc hq).1
  exact t.xy.1 (hs.elim x y)

theorem extension_field_three (t : JoinTriangle x y z) (hq : Fintype.card K = 3) :
    ¬aligned x y z ∧ SignEdge x y ∧ Nat.card (Extensions x y z) = 1 := by
  have hc := ((six_exists x.val).mp x.property).1
  have hs := ((four_lifts hc hq).2 x y t.xy.1).2.2.1
  have hn : ¬aligned x y z := fun ha => hs.false (alignedPoint t ha)
  obtain ⟨a,b,c,f⟩ := frame_exists t hn
  have hp : weightRatio x y b ^ 2 = 1 := by
    have hu := pow_card_eq_one (x := weightRatio x y b)
    rw [Fintype.card_units,hq] at hu
    exact hu
  rw [pow_two] at hp
  have he := (sign_edge_iff f).mpr (mul_left_cancel (hp.trans (edge_reciprocal f).symm))
  exact ⟨hn,he,by rw [nonaligned_count t hn,ite_eq_left he]⟩

theorem extension_field_four (t : JoinTriangle x y z) (hq : Fintype.card K = 4) :
    Nat.card (Extensions x y z) = 0 := by
  have hn : ¬SignEdge x y := by
    rintro ⟨s,ho,_⟩
    have hd := orderOf_dvd_card (x := s)
    rw [ho,Fintype.card_units,hq] at hd
    exact (by decide : ¬(2 ∣ (4:ℕ)-1)) hd
  rw [extension_count t,hq,ite_eq_right hn]
  split <;> rfl

#print axioms no_triangle_field_two
#print axioms extension_field_three
#print axioms extension_field_four

end Effective
end ChebyshevLocal
