import TupleSurjection

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {n a b : ℕ} {s : Finset ℕ}

abbrev CoprimePairs (n : ℕ) := {p : ℕ × ℕ // p.1 * p.2 = n ∧ p.1.Coprime p.2}

def allocatedPart (n : ℕ) (s : Finset ℕ) := ∏ p ∈ s, p ^ n.factorization p

theorem allocation_support (hs : s ⊆ n.primeFactors) :
    (n.factorization.filter (· ∈ s)).support = s := by
  rw [Finsupp.support_filter,Nat.support_factorization,Finset.filter_mem_eq_inter,
    Finset.inter_eq_right.mpr hs]

theorem allocation_factors (hs : s ⊆ n.primeFactors) :
    (allocatedPart n s).primeFactors = s := by
  let f := n.factorization.filter (· ∈ s)
  have hf : f.support = s := allocation_support hs
  have hp : allocatedPart n s = f.prod (fun p k => p ^ k) := by
    rw [Finsupp.prod,hf]
    apply Finset.prod_congr rfl
    intro p h
    simp [f,h]
  rw [hp,← Nat.support_factorization,Nat.factorization_prod_pow_eq_self,hf]
  intro p h
  exact (Nat.mem_primeFactors.mp (hs (hf ▸ h))).1

theorem allocation_product (hn : n ≠ 0) (hs : s ⊆ n.primeFactors) :
    allocatedPart n s * allocatedPart n (n.primeFactors \ s) = n := by
  rw [mul_comm,allocatedPart,allocatedPart,Finset.prod_sdiff hs]
  simpa only [Finsupp.prod,Nat.support_factorization] using Nat.prod_factorization_pow_eq_self hn

theorem allocation_coprime (hn : n ≠ 0) (hs : s ⊆ n.primeFactors) :
    (allocatedPart n s).Coprime (allocatedPart n (n.primeFactors \ s)) := by
  have hne := mul_ne_zero_iff.mp ((allocation_product hn hs).trans_ne hn)
  rw [← Nat.disjoint_primeFactors hne.1 hne.2,allocation_factors hs,
    allocation_factors (show n.primeFactors \ s ⊆ n.primeFactors from Finset.sdiff_subset)]
  exact Finset.disjoint_left.mpr fun _ h ht => (Finset.mem_sdiff.mp ht).2 h

theorem allocation_recovers (hn : n ≠ 0) (hab : a * b = n) (hc : a.Coprime b) :
    allocatedPart n a.primeFactors = a := by
  have hne := mul_ne_zero_iff.mp (hab.trans_ne hn)
  have hd := (Nat.disjoint_primeFactors hne.1 hne.2).mpr hc
  have ht : allocatedPart n a.primeFactors = a.factorization.prod (fun p k => p ^ k) := by
    rw [Finsupp.prod,Nat.support_factorization,allocatedPart,← hab,
      Nat.factorization_mul hne.1 hne.2]
    apply Finset.prod_congr rfl
    intro p hp
    have hzero : b.factorization p = 0 := by
      apply Finsupp.notMem_support_iff.mp
      rw [Nat.support_factorization]
      exact Finset.disjoint_left.mp hd hp
    rw [Finsupp.add_apply,hzero,add_zero]
  exact ht.trans (Nat.prod_factorization_pow_eq_self hne.1)

#print axioms allocation_support
#print axioms allocation_factors
#print axioms allocation_product
#print axioms allocation_coprime
#print axioms allocation_recovers

end Effective
end ChebyshevLocal
