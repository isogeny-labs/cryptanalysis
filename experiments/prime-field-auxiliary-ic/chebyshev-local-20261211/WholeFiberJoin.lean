import PairJoin

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def fiberJoin {G : Type*} [Group G] {x : G} (S : ThroughSix x) : Subgroup G :=
  ⨆ A : AtNormal S, A.val.val

theorem fiber_join_contains (u : CubeFiber K h) (S T : ThroughSix u.val) :
    T.val ≤ fiberJoin S :=
  le_iSup (fun A : AtNormal S => A.val.val) (throughFiber u S T)

theorem fiber_join_eq (u : CubeFiber K h) (S : ThroughSix u.val) :
    fiberJoin S = S.val ⊔ centralTwos u S := by
  obtain ⟨z,he⟩ := generated_six_surjective (cube_order u) S
  have hz : z.val ∈ S.val := by rw [← he]; exact (six_members _ _).2
  apply le_antisymm
  · apply iSup_le
    intro A
    obtain ⟨c,hc,_⟩ := twist_fiber_unique u S z hz A
    rw [← hc,six_le]
    have hl : S.val ≤ S.val ⊔ centralTwos u S := le_sup_left
    exact ⟨hl S.property.1,Subgroup.mul_mem_sup hz c.property⟩
  · apply sup_le (fiber_join_contains u S S)
    intro c hc
    let d : centralTwos u S := ⟨c,hc⟩
    have ht := fiber_join_contains u S (twistSix u S z hz d)
    exact ((fiberJoin S).mul_mem_cancel_left (fiber_join_contains u S S hz)).mp
      (ht (twist_generator u S z hz d))

def fiberJoinEquiv (u : CubeFiber K h) (S : ThroughSix u.val) :
    (↥S.val × ↥(centralTwos u S)) ≃* ↥(fiberJoin S) := by
  rw [fiber_join_eq u S]
  exact centralJoinEquiv (cube_order u) S _ (central_twos_le u S)

theorem fiber_join_order (u : CubeFiber K h) (S : ThroughSix u.val) :
    Nat.card ↥(fiberJoin S) = if ringChar K = 2 then 6 else 24 := by
  rw [← Nat.card_congr (fiberJoinEquiv u S).toEquiv,Nat.card_prod,S.property.2.1,central_twos_card]
  split <;> rfl

theorem fiber_join_two (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K = 2) :
    fiberJoin S = S.val := by
  have ho : Nat.card ↥(fiberJoin S) = 6 := by rw [fiber_join_order u S,ite_eq_left hc]
  let _ : Finite ↥(fiberJoin S) := Nat.finite_of_card_ne_zero (by rw [ho]; decide)
  exact (Subgroup.eq_of_le_of_card_ge (fiber_join_contains u S S)
    (by rw [ho,S.property.2.1])).symm

theorem fiber_join_three (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K = 3) :
    Nat.card ↥(fiberJoin S) = 24 := by
  rw [fiber_join_order u S,ite_eq_right (by omega)]

#print axioms fiberJoin
#print axioms fiberJoinEquiv

#print axioms fiber_join_contains
#print axioms fiber_join_eq
#print axioms fiber_join_order
#print axioms fiber_join_two
#print axioms fiber_join_three

end Effective
end ChebyshevLocal
