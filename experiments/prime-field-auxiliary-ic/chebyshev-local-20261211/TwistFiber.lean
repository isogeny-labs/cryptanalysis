import CentralTwists

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

theorem inverter_generates (hx : orderOf x = 3) (S : ThroughSix x)
    (z : Inverters x) (hz : z.val ∈ S.val) : sixGroup x z.val = S.val := by
  let _ : Finite ↥S.val := Nat.finite_of_card_ne_zero (by rw [S.property.2.1]; decide)
  apply Subgroup.eq_of_le_of_card_ge (six_le.mpr ⟨S.property.1,hz⟩)
  rw [six_card hx z,S.property.2.1]

theorem through_intersection (hx : orderOf x = 3) (S T : ThroughSix x) (hne : S ≠ T) :
    S.val ⊓ T.val = Subgroup.zpowers x := by
  refine le_antisymm ?_ (le_inf (Subgroup.zpowers_le.mpr S.property.1) (Subgroup.zpowers_le.mpr T.property.1))
  rintro y ⟨hs,ht⟩
  obtain ⟨z,he⟩ := generated_six_surjective hx S
  have hm : y ∈ sixGroup x z.val := by
    change y ∈ (generatedSix hx z).val
    rwa [he]
  rcases (six_elements hx z y).mp hm with rfl|rfl|rfl|hr
  · exact Subgroup.one_mem _
  · exact Subgroup.mem_zpowers _
  · exact Subgroup.inv_mem _ (Subgroup.mem_zpowers _)
  · let w : Inverters x := ⟨y,reflection_inverts hx z hr⟩
    exact (hne (Subtype.ext ((inverter_generates hx S w hs).symm.trans
      (inverter_generates hx T w ht)))).elim

variable {h : ThreeVertex H}

abbrev AtNormal (S : ThroughSix x) := NormalFiber (familyNormal (intoFamily S))

def throughFiber (u : CubeFiber K h) (S T : ThroughSix u.val) : AtNormal S :=
  ⟨intoFamily T,Subtype.ext ((normal_rotation u T).trans (normal_rotation u S).symm)⟩

theorem through_fiber_bijective (u : CubeFiber K h) (S : ThroughSix u.val) :
    Function.Bijective (throughFiber u S) := by
  constructor
  · intro T U he
    exact Subtype.ext (congrArg (fun A : AtNormal S => A.val.val) he)
  · intro A
    obtain ⟨T,ht⟩ := (through_bijective u).surjective (fiberClass _ A)
    exact ⟨T,(fiber_class_bijective u _).injective ht⟩

theorem twist_fiber_bijective (u : CubeFiber K h) (S : ThroughSix u.val)
    (z : Inverters u.val) (hz : z.val ∈ S.val) :
    Function.Bijective (throughFiber u S ∘ twistSix u S z hz) :=
  (through_fiber_bijective u S).comp (twist_bijective u S z hz)

theorem twist_fiber_unique (u : CubeFiber K h) (S : ThroughSix u.val)
    (z : Inverters u.val) (hz : z.val ∈ S.val) (T : AtNormal S) :
    ∃! c : centralTwos u S, sixGroup u.val (z.val*c.val) = T.val.val := by
  obtain ⟨c,hc⟩ := (twist_fiber_bijective u S z hz).surjective T
  exact ⟨c,congrArg (fun A : AtNormal S => A.val.val) hc,fun _ hd =>
    (twist_fiber_bijective u S z hz).injective
      ((Subtype.ext (Subtype.ext hd)).trans hc.symm)⟩

theorem fiber_intersection (u : CubeFiber K h) (S : ThroughSix u.val) (A B : AtNormal S)
    (hne : A ≠ B) : A.val.val ⊓ B.val.val = Subgroup.zpowers u.val := by
  obtain ⟨T,rfl⟩ := (through_fiber_bijective u S).surjective A
  obtain ⟨U,rfl⟩ := (through_fiber_bijective u S).surjective B
  exact through_intersection (cube_order u) T U (fun he => hne (congrArg _ he))

#print axioms throughFiber

#print axioms inverter_generates
#print axioms through_intersection
#print axioms through_fiber_bijective
#print axioms twist_fiber_bijective
#print axioms twist_fiber_unique
#print axioms fiber_intersection

end Effective
end ChebyshevLocal
