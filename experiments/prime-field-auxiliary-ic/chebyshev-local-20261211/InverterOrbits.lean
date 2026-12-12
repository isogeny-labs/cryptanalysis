import LiftInverters

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

def inverterOrbit (x : G) (a : Inverters x) : Set (Inverters x) :=
  {b | centralRelated x a.val b.val}

abbrev InverterClasses (x : G) := ↥(Set.range (inverterOrbit x))

variable {h : ThreeVertex H}

theorem inverter_orbit_eq (x : CubeFiber K h) (hr : cycleLabel x = unitColor K)
    (a b : Inverters x.val) :
    inverterOrbit x.val a = inverterOrbit x.val b ↔
      (inverterCoords x hr a).1 = (inverterCoords x hr b).1 := by
  have hm (z t : Inverters x.val) :
      t ∈ inverterOrbit x.val z ↔ (inverterCoords x hr z).1 = (inverterCoords x hr t).1 :=
    inverter_orbits x hr z t
  constructor
  · intro he
    apply (hm _ _).mp
    rw [he,hm]
  · intro he
    ext t
    rw [hm,hm,he]

def orbitVertexEquiv (x : CubeFiber K h) (hr : cycleLabel x = unitColor K)
    (a : Inverters x.val) : ↥(inverterOrbit x.val a) ≃ VertexReversers h where
  toFun z := (inverterCoords x hr z.val).2
  invFun w := ⟨(inverterCoords x hr).symm ((inverterCoords x hr a).1,w),by
    apply (inverter_orbits x hr _ _).mpr
    rw [Equiv.apply_symm_apply]⟩
  left_inv z := by
    apply Subtype.ext
    change (inverterCoords x hr).symm ((inverterCoords x hr a).1,
      (inverterCoords x hr z.val).2) = z.val
    rw [(inverter_orbits x hr _ _).mp z.property,Prod.mk.eta,Equiv.symm_apply_apply]
  right_inv w := congrArg Prod.snd ((inverterCoords x hr).apply_symm_apply (_,w))

theorem inverter_orbit_size (x : CubeFiber K h) (a : Inverters x.val) :
    Nat.card (inverterOrbit x.val a) = 3 := by
  obtain ⟨hc,hr⟩ := (inverters_nonempty x).mp ⟨a⟩
  rw [Nat.card_congr (orbitVertexEquiv x hr a),vertex_reversers_card h hc]

def signOrbit (x : CubeFiber K h) (hr : cycleLabel x = unitColor K)
    (w : VertexReversers h) (r : CycleSigns K) : InverterClasses x.val :=
  let a := (inverterCoords x hr).symm (r,w)
  ⟨inverterOrbit x.val a,a,rfl⟩

theorem sign_orbit_bijective (x : CubeFiber K h) (hr : cycleLabel x = unitColor K)
    (w : VertexReversers h) : Function.Bijective (signOrbit x hr w) := by
  constructor
  · intro r t he
    have hc := (inverter_orbit_eq x hr _ _).mp (congrArg Subtype.val he)
    simpa only [Equiv.apply_symm_apply] using hc
  · rintro ⟨_,a,rfl⟩
    refine ⟨(inverterCoords x hr a).1,Subtype.ext ?_⟩
    apply (inverter_orbit_eq x hr _ _).mpr
    rw [Equiv.apply_symm_apply]

#print axioms inverter_orbit_eq
#print axioms inverter_orbit_size
#print axioms sign_orbit_bijective

end Effective
end ChebyshevLocal
