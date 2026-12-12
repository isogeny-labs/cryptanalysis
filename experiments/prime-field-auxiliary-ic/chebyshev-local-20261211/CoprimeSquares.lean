import PrimeAllocations

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {n a b : ℕ} {s : Finset ℕ}

def pairSupport (hn : n ≠ 0) (p : CoprimePairs n) : ↥n.primeFactors.powerset :=
  ⟨p.val.1.primeFactors,Finset.mem_powerset.mpr
    (Nat.primeFactors_mono ⟨p.val.2,p.property.1.symm⟩ hn)⟩

theorem pair_support_injective (hn : n ≠ 0) : Function.Injective (pairSupport hn) := by
  intro p q he
  have hs : p.val.1.primeFactors = q.val.1.primeFactors := congrArg Subtype.val he
  have ha := allocation_recovers hn p.property.1 p.property.2
  rw [hs,allocation_recovers hn q.property.1 q.property.2] at ha
  have hmul := p.property.1.trans q.property.1.symm
  rw [← ha] at hmul
  have hne := (mul_ne_zero_iff.mp (q.property.1.trans_ne hn)).1
  exact Subtype.ext (Prod.ext ha.symm (Nat.eq_of_mul_eq_mul_left (Nat.pos_of_ne_zero hne) hmul))

theorem pair_support_surjective (hn : n ≠ 0) : Function.Surjective (pairSupport hn) := by
  intro t
  have hs := Finset.mem_powerset.mp t.property
  let p : CoprimePairs n := ⟨(allocatedPart n t.val,allocatedPart n (n.primeFactors \ t.val)),
    allocation_product hn hs,allocation_coprime hn hs⟩
  exact ⟨p,Subtype.ext (allocation_factors hs)⟩

def primeAllocationEquiv (hn : n ≠ 0) : CoprimePairs n ≃ ↥n.primeFactors.powerset :=
  Equiv.ofBijective _ ⟨pair_support_injective hn,pair_support_surjective hn⟩

theorem coprime_pairs_count (hn : n ≠ 0) :
    Nat.card (CoprimePairs n) = 2 ^ n.primeFactors.card := by
  rw [Nat.card_congr (primeAllocationEquiv hn),Nat.card_eq_fintype_card,
    Fintype.card_coe,Finset.card_powerset]

def squarePair (p : CoprimePairs n) : CoprimePairs (n^2) :=
  ⟨(p.val.1^2,p.val.2^2),by
    change p.val.1^2 * p.val.2^2 = n^2
    rw [← mul_pow,p.property.1], p.property.2.pow 2 2⟩

theorem square_pair_injective : Function.Injective (squarePair (n := n)) := by
  intro p q he
  have h0 : p.val.1^2 = q.val.1^2 :=
    congrArg (fun t : CoprimePairs (n^2) => t.val.1) he
  have h1 : p.val.2^2 = q.val.2^2 :=
    congrArg (fun t : CoprimePairs (n^2) => t.val.2) he
  exact Subtype.ext (Prod.ext (by nlinarith) (by nlinarith))

theorem square_pair_bijective (hn : n ≠ 0) : Function.Bijective (squarePair (n := n)) := by
  let _ : Finite (CoprimePairs (n^2)) :=
    Finite.of_injective _ (pair_support_injective (pow_ne_zero 2 hn))
  refine (Nat.bijective_iff_injective_and_card _).mpr ⟨square_pair_injective,?_⟩
  rw [coprime_pairs_count hn,coprime_pairs_count (pow_ne_zero 2 hn),
    Nat.primeFactors_pow n (by decide : 2 ≠ 0)]

def coprimeSquareEquiv (hn : n ≠ 0) : CoprimePairs n ≃ CoprimePairs (n^2) :=
  Equiv.ofBijective _ (square_pair_bijective hn)

#print axioms pair_support_injective
#print axioms pair_support_surjective
#print axioms coprime_pairs_count
#print axioms square_pair_injective
#print axioms square_pair_bijective

end Effective
end ChebyshevLocal
