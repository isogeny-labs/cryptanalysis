import ComplementPairs

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {n : ℕ} {ι : Type*} {m : ι → ℕ} {s : Finset ℕ}

def otherPrimes (f : ↥n.primeFactors → ι) (i : ι) : Finset ℕ :=
  n.primeFactors.filter (fun p => ∀ h : p ∈ n.primeFactors, f ⟨p,h⟩ ≠ i)

def coordinateSize (f : ↥n.primeFactors → ι) (i : ι) : ℕ :=
  (allocatedPart n (otherPrimes f i))^2

theorem other_subset (f : ↥n.primeFactors → ι) (i : ι) :
    otherPrimes f i ⊆ n.primeFactors := Finset.filter_subset _ _

theorem other_mem (f : ↥n.primeFactors → ι) (i : ι) (p : ↥n.primeFactors) :
    p.val ∈ otherPrimes f i ↔ f p ≠ i := by
  rw [otherPrimes,Finset.mem_filter]
  exact ⟨fun h => h.2 p.property,fun h => ⟨p.property,fun _ => h⟩⟩

theorem coordinate_dvd (hn : n ≠ 0) (f : ↥n.primeFactors → ι) (i : ι) :
    allocatedPart n (otherPrimes f i) ∣ n :=
  ⟨_,(allocation_product hn (other_subset f i)).symm⟩

theorem coordinate_nonzero (hn : n ≠ 0) (f : ↥n.primeFactors → ι) (i : ι) :
    coordinateSize f i ≠ 0 :=
  pow_ne_zero 2 (ne_zero_of_dvd_ne_zero hn (coordinate_dvd hn f i))

theorem coordinate_primes (f : ↥n.primeFactors → ι) (i : ι) :
    (coordinateSize f i).primeFactors = otherPrimes f i := by
  rw [coordinateSize,Nat.primeFactors_pow _ (by decide : 2 ≠ 0),
    allocation_factors (other_subset f i)]

theorem coordinate_injective :
    Function.Injective (coordinateSize (n := n) (ι := ι)) := by
  intro f g he
  funext p
  by_contra h
  have ht := congrArg Nat.primeFactors (congrFun he (f p))
  rw [coordinate_primes,coordinate_primes] at ht
  have hm := (other_mem g (f p) p).mpr (Ne.symm h)
  rw [← ht,other_mem] at hm
  exact hm rfl

theorem allocated_exponents (hs : s ⊆ n.primeFactors) :
    (allocatedPart n s).factorization = n.factorization.filter (· ∈ s) := by
  let g := n.factorization.filter (· ∈ s)
  have hg : g.support = s := allocation_support hs
  have he : allocatedPart n s = g.prod (fun p k => p ^ k) := by
    rw [Finsupp.prod,hg]
    apply Finset.prod_congr rfl
    intro p h
    simp [g,h]
  rw [he,Nat.factorization_prod_pow_eq_self]
  intro p hp
  exact (Nat.mem_primeFactors.mp (hs (hg ▸ hp))).1

theorem coordinate_exponent (f : ↥n.primeFactors → ι) (i : ι) (p : ℕ) :
    (coordinateSize f i).factorization p =
      if p ∈ otherPrimes f i then (n^2).factorization p else 0 := by
  rw [coordinateSize,Nat.factorization_pow,allocated_exponents (other_subset f i),
    Nat.factorization_pow,Finsupp.smul_apply,Finsupp.smul_apply,Finsupp.filter_apply]
  split <;> simp

theorem outside_exponent (hn : n ≠ 0) {a p : ℕ} (hd : a ∣ n^2)
    (hp : p ∉ n.primeFactors) : a.factorization p = 0 := by
  apply Finsupp.notMem_support_iff.mp
  rw [Nat.support_factorization]
  have hsub := Nat.primeFactors_mono hd (pow_ne_zero 2 hn)
  rw [Nat.primeFactors_pow _ (by decide : 2 ≠ 0)] at hsub
  exact fun h => hp (hsub h)

#print axioms other_subset
#print axioms other_mem
#print axioms coordinate_dvd
#print axioms coordinate_nonzero
#print axioms coordinate_primes
#print axioms coordinate_injective
#print axioms allocated_exponents
#print axioms coordinate_exponent
#print axioms outside_exponent

end Effective
end ChebyshevLocal
