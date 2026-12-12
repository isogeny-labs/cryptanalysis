import CoordinatePowers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {n : ℕ} {ι : Type*} {m : ι → ℕ} {s : Finset ℕ}

theorem allocated_lcm (hn : n ≠ 0) (f : ↥n.primeFactors → ι) (i j : ι) (hij : i ≠ j) :
    Nat.lcm (coordinateSize f i) (coordinateSize f j) = n^2 := by
  have hi := coordinate_nonzero hn f i
  have hj := coordinate_nonzero hn f j
  apply Nat.eq_of_factorization_eq (Nat.lcm_ne_zero hi hj) (pow_ne_zero 2 hn)
  intro p
  rw [Nat.factorization_lcm hi hj,Finsupp.sup_apply,coordinate_exponent,coordinate_exponent]
  by_cases hp : p ∈ n.primeFactors
  · have hor : p ∈ otherPrimes f i ∨ p ∈ otherPrimes f j := by
      let q : ↥n.primeFactors := ⟨p,hp⟩
      by_cases he : f q = i
      · exact Or.inr ((other_mem f j q).mpr (he ▸ hij))
      · exact Or.inl ((other_mem f i q).mpr he)
    rcases hor with h|h <;> simp only [h,ite_true] <;> split <;> omega
  · rw [outside_exponent hn (dvd_refl _) hp]
    simp

theorem allocated_full (hn : n ≠ 0) (f : ↥n.primeFactors → ι) (i : ι) :
    coordinateSize f i = n^2 ↔ ∀ p, f p ≠ i := by
  constructor
  · intro he p
    apply (other_mem f i p).mp
    rw [← coordinate_primes,he,Nat.primeFactors_pow _ (by decide : 2 ≠ 0)]
    exact p.property
  · intro h
    have he : otherPrimes f i = n.primeFactors :=
      Finset.Subset.antisymm (other_subset f i) fun p hp => (other_mem f i ⟨p,hp⟩).mpr (h _)
    rw [coordinateSize,he,allocatedPart]
    congr 1
    simpa only [Finsupp.prod,Nat.support_factorization] using Nat.prod_factorization_pow_eq_self hn

variable [Fintype ι]

theorem allocated_gcd [Nonempty ι] (hn : n ≠ 0) (f : ↥n.primeFactors → ι) :
    univ.gcd (coordinateSize f) = 1 := by
  by_contra h
  obtain ⟨p,hp,hd⟩ := Nat.exists_prime_and_dvd h
  have had (i : ι) : p ∣ coordinateSize f i := hd.trans (Finset.gcd_dvd (mem_univ i))
  let j := Classical.arbitrary ι
  have hpn : p ∈ n.primeFactors := Nat.mem_primeFactors.mpr
    ⟨hp,(hp.dvd_of_dvd_pow (had j)).trans (coordinate_dvd hn f j),hn⟩
  let q : ↥n.primeFactors := ⟨p,hpn⟩
  have ht : p ∈ (coordinateSize f (f q)).primeFactors :=
    Nat.mem_primeFactors.mpr ⟨hp,had _,coordinate_nonzero hn f _⟩
  rw [coordinate_primes] at ht
  exact ((other_mem f (f q) q).mp ht) rfl

theorem missing_prime (hg : univ.gcd m = 1) (p : ↥n.primeFactors) :
    ∃ i, ¬ p.val ∣ m i := by
  by_contra! h
  have hd : p.val ∣ univ.gcd m := Finset.dvd_gcd fun i _ => h i
  exact (Nat.mem_primeFactors.mp p.property).1.not_dvd_one (hg ▸ hd)

theorem allocation_of_sizes (hn : n ≠ 0) (hd : ∀ i, m i ∣ n^2)
    (hg : univ.gcd m = 1) (hl : ∀ i j, i ≠ j → Nat.lcm (m i) (m j) = n^2) :
    ∃ f : ↥n.primeFactors → ι, m = coordinateSize f := by
  choose f hf using missing_prime (n := n) hg
  have hm (i : ι) := ne_zero_of_dvd_ne_zero (pow_ne_zero 2 hn) (hd i)
  refine ⟨f,funext fun i => Nat.eq_of_factorization_eq (hm i) (coordinate_nonzero hn f i) ?_⟩
  intro p
  rw [coordinate_exponent]
  by_cases hp : p ∈ n.primeFactors
  · let q : ↥n.primeFactors := ⟨p,hp⟩
    have hz : (m (f q)).factorization p = 0 := Nat.factorization_eq_zero_of_not_dvd (hf q)
    split
    next h =>
      have he := congrArg (fun x : ℕ => x.factorization p) (hl (f q) i ((other_mem f i q).mp h))
      rw [Nat.factorization_lcm (hm _) (hm _),Finsupp.sup_apply,hz] at he
      simpa using he
    next h =>
      have he : f q = i := not_not.mp (mt (other_mem f i q).mpr h)
      rwa [he] at hz
  · have hno : p ∉ otherPrimes f i := fun h => hp (other_subset f i h)
    simpa [hno] using outside_exponent hn (hd i) hp

#print axioms allocated_lcm
#print axioms allocated_full
#print axioms allocated_gcd
#print axioms missing_prime
#print axioms allocation_of_sizes

end Effective
end ChebyshevLocal
