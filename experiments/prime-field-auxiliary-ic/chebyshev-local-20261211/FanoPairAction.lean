import FanoPlane

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

def movePair (σ : Equiv.Perm (ThroughSix x)) (P : FiberPair x) : FiberPair x :=
  ⟨P.val.map σ.toEmbedding,by rw [Finset.card_map,P.property]⟩

theorem move_pair_mem (σ : Equiv.Perm (ThroughSix x)) (P : FiberPair x) (U : ThroughSix x) :
    σ U ∈ (movePair σ P).val ↔ U ∈ P.val := Finset.mem_map' σ.toEmbedding

theorem move_pair_one (P : FiberPair x) : movePair 1 P = P := by
  apply Subtype.ext
  ext U
  exact move_pair_mem 1 P U

theorem move_pair_mul (σ τ : Equiv.Perm (ThroughSix x)) (P : FiberPair x) :
    movePair (σ*τ) P = movePair σ (movePair τ P) := by
  apply Subtype.ext
  ext U
  obtain ⟨V,rfl⟩ := (σ*τ).surjective U
  rw [move_pair_mem,Equiv.Perm.mul_apply,move_pair_mem,move_pair_mem]

def pairPerm (σ : Equiv.Perm (ThroughSix x)) : Equiv.Perm (FiberPair x) where
  toFun := movePair σ
  invFun := movePair σ⁻¹
  left_inv P := by rw [← move_pair_mul,inv_mul_cancel,move_pair_one]
  right_inv P := by rw [← move_pair_mul,mul_inv_cancel,move_pair_one]

theorem move_disjoint (σ : Equiv.Perm (ThroughSix x)) (P Q : FiberPair x) :
    Disjoint (movePair σ P).val (movePair σ Q).val ↔ Disjoint P.val Q.val :=
  Finset.disjoint_map σ.toEmbedding

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

abbrev CyclicPoints (u : CubeFiber K h) (S : ThroughSix u.val) :=
  ↥(pointsOn u S (abelianLine u S))

def pairDirection (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (P : FiberPair u.val) : CyclicPoints u S :=
  ⟨directionPoint u S P,direction_mem u S hc P,inf_le_right⟩

theorem direction_incidence (hc : ringChar K ≠ 2) (P : FiberPair u.val)
    (a : CyclicPoints u S) : a.val ≤ pairBranch u P ↔ a = pairDirection u S hc P := by
  constructor
  · intro ha
    exact Subtype.ext (point_eq_of_le a.property.1 (direction_mem u S hc P)
      (le_inf ha a.property.2))
  · rintro rfl
    exact inf_le_left

theorem direction_onto (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    Function.Surjective (pairDirection u S hc) := by
  intro a
  have ha := (Set.ext_iff.mp (abelian_points u S) a.val).mp a.property
  obtain ⟨p,hp⟩ := ha
  obtain ⟨P,he⟩ := sign_join_pair u S S p
  refine ⟨P,((direction_incidence hc P a).mp ?_).symm⟩
  rw [← hp,he]
  exact sup_le_sup_right (rotation_in_six u S) _

theorem direction_transport (hc : ringChar K ≠ 2) (σ : Equiv.Perm (ThroughSix u.val))
    (P Q : FiberPair u.val) :
    pairDirection u S hc (movePair σ P) = pairDirection u S hc (movePair σ Q) ↔
      pairDirection u S hc P = pairDirection u S hc Q := by
  by_cases he : P = Q
  · simp [he]
  have hn : movePair σ P ≠ movePair σ Q := fun e => he ((pairPerm σ).injective e)
  rw [Subtype.ext_iff,Subtype.ext_iff]
  exact (shared_direction u S hc _ _ hn).trans
    ((move_disjoint σ P Q).trans (shared_direction u S hc P Q he).symm)

#print axioms pairPerm
#print axioms pairDirection

#print axioms move_pair_mem
#print axioms move_pair_one
#print axioms move_pair_mul
#print axioms move_disjoint
#print axioms direction_incidence
#print axioms direction_onto
#print axioms direction_transport

end Effective
end ChebyshevLocal
