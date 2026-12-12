import MatchingPolynomial

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- The induced swap interchanges the last two pairs of opposite edges.
def reflectionLift (s : FourPerm) := realizes (edgeIndex s) (Equiv.swap 1 2)

instance (s : FourPerm) : Decidable (reflectionLift s) := by
  unfold reflectionLift
  infer_instance

theorem reflection_coset (s : FourPerm) :
    reflectionLift s ↔ keepsPairs (oddSwap⁻¹*s) := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  revert i
  decide +kernel

theorem reflection_odd (s : FourPerm) (h : reflectionLift s) :
    Equiv.Perm.sign s = -1 := by
  have he := (even_mem _).mp (klein_even (show oddSwap⁻¹*s ∈ kleinSubgroup from
    (reflection_coset _).mp h))
  calc
    _ = Equiv.Perm.sign (oddSwap * (oddSwap⁻¹*s)) := by rw [mul_inv_cancel_left]
    _ = -1 := by rw [map_mul,he,mul_one,odd_sign]

def intactMatching (q : Six K) := byReflection (kleinClass (diagClass q))

theorem intact_lift (q : Six K) :
    intactMatching q ↔ ∃ s, reflectionLift s ∧ moveClass s (diagClass q) = diagClass q := by
  change kleinClass (moveClass oddSwap (diagClass q)) = kleinClass (diagClass q) ↔ _
  rw [klein_eq]
  constructor
  · rintro ⟨u,hu⟩
    rw [move_mul] at hu
    exact ⟨oddSwap*u.val,(reflection_coset _).mpr (by rw [inv_mul_cancel_left]; exact u.property),hu⟩
  · rintro ⟨s,h,hs⟩
    refine ⟨⟨oddSwap⁻¹*s,(reflection_coset _).mp h⟩,?_⟩
    change moveClass (oddSwap⁻¹*s) (moveClass oddSwap (diagClass q)) = _
    rw [move_mul,mul_inv_cancel_left,hs]

def admitsReflection (S : EdgeSet) := ∃ s, reflectionLift s ∧ maskStable s S

def reflectionProducts (q : Six K) : Prop :=
  ∃ u : Kˣ, ∀ i, opp q (Equiv.swap 1 2 i) = ↑u * opp q i

theorem intact_products (q : Six K) :
    intactMatching q ↔ admitsReflection (positions q) ∧ reflectionProducts q := by
  rw [intact_lift]
  constructor
  · rintro ⟨s,h,hs⟩
    obtain ⟨hm,hp⟩ := (fixed_products q h).mp hs
    exact ⟨⟨s,h,hm⟩,hp⟩
  · rintro ⟨⟨s,h,hm⟩,hp⟩
    exact ⟨s,h,(fixed_products q h).mpr ⟨hm,hp⟩⟩

def balancedEdges (S : EdgeSet) :=
  (decide (1 ∈ S)).toNat + (decide (4 ∈ S)).toNat =
  (decide (2 ∈ S)).toNat + (decide (3 ∈ S)).toNat

instance (S : EdgeSet) : Decidable (balancedEdges S) := by unfold balancedEdges; infer_instance

local instance (s : FourPerm) (S : EdgeSet) : Decidable (maskStable s S) := by
  unfold maskStable; infer_instance

set_option maxHeartbeats 6000000 in
theorem balanced_lift (S : EdgeSet) : admitsReflection S ↔ balancedEdges S := by
  have key : ∀ w : Pattern6,
      (∃ i, reflectionLift (vertexIndex i) ∧ maskStable (vertexIndex i) (bitSet w)) ↔
        balancedEdges (bitSet w) := by decide +kernel
  obtain ⟨w,h⟩ := maskEquiv.surjective S
  change bitSet w = S at h
  subst S
  rw [← key]
  constructor
  · rintro ⟨s,hs,hm⟩
    obtain ⟨i,rfl⟩ := vertex_bijective.2 s
    exact ⟨i,hs,hm⟩
  · rintro ⟨i,hi,hm⟩
    exact ⟨_,hi,hm⟩

#print axioms reflection_coset
#print axioms reflection_odd
#print axioms intact_lift
#print axioms intact_products
#print axioms balanced_lift

end ChebyshevLocal
