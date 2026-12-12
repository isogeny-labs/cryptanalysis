import TwoResponseDet

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

variable {a b : TargetBlock h U}

variable {c : TargetBlock h U}

def resistanceArea (x y z : ℚ) :=
  (2*x*y + 2*y*z + 2*z*x - x^2 - y^2 - z^2) / 4

include hc hr hu in
theorem pinned_pairing (hab : a ≠ b) (hac : a ≠ c) (hbc : b ≠ c) :
    pinnedVoltage b c a =
      (pairResistance D a c + pairResistance D b c - pairResistance D a b) / 2 := by
  have hs (i j : TargetBlock h U) : greenMatrix h U j i = greenMatrix h U i j :=
    congrArg (fun M => M i j) (green_symmetric hc hr hu)
  rw [← green_drop hc hr hu hac,← green_drop hc hr hu hbc,← green_drop hc hr hu hab]
  simp only [pinnedVoltage,Pi.sub_apply,greenPotential,current_action]
  rw [hs a b,hs a c,hs b c]
  ring

include hc hr hu in
theorem response_symmetric (hab : a ≠ b) (hac : a ≠ c) (hbc : b ≠ c) :
    responseDet a b c =
      resistanceArea (pairResistance D a c) (pairResistance D b c) (pairResistance D a b) := by
  have hd {i j : TargetBlock h U} (hne : i ≠ j) :
      pinnedVoltage i j i = pairResistance D i j := green_drop hc hr hu hne
  have hs : pairResistance D b a = pairResistance D a b := by
    have ht : weightMatrix h U b a = weightMatrix h U a b :=
      congrArg (fun M => M a b) (weight_symmetric hc hr hu)
    rw [pairResistance,pairResistance,ht]
  rw [responseDet,hd hac,hd hbc,pinned_pairing hc hr hu hab hac hbc,
    pinned_pairing hc hr hu hab.symm hbc hac,hs,resistanceArea]
  ring

include hc hr hu in
theorem triple_resistance (hab : a ≠ b) (hac : a ≠ c) (hbc : b ≠ c) :
    tripleDeletion a b c = lapCofactor K (D.index / g) g *
      resistanceArea (pairResistance D a c) (pairResistance D b c) (pairResistance D a b) := by
  rw [triple_response hc hr hu hab hac hbc,response_symmetric hc hr hu hab hac hbc]

#print axioms pinned_pairing
#print axioms response_symmetric
#print axioms triple_resistance

end Effective
end ChebyshevLocal
