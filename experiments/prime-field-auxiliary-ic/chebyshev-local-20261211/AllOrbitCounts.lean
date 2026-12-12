import GraphFibers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [DecidableEq K] [Fintype K]

def inverseNumber (t : ℕ) := (t + Nat.gcd 2 t)/2
def fullNumber (t : ℕ) := (t^2+3*t+2*Nat.gcd 3 t)/6

def graphNumber (t : ℕ) : Fin 11 → ℕ :=
  ![1,1,1,1,1,1,1,1,inverseNumber t,inverseNumber t,fullNumber t]

theorem graph_count (n : Fin 11) :
    Nat.card (GraphFiber K n) = graphNumber (Fintype.card K-1) n := by
  have hd (b : Bool) : Nat.card (GraphFiber K (doubleTag b)) = inverseNumber (Fintype.card K-1) := by
    rw [← Nat.card_congr (Equiv.ofBijective _ (double_bijective (K := K) b))]
    exact inverse_count
  have hf : Nat.card (GraphFiber K 10) = fullNumber (Fintype.card K-1) := by
    rw [← Nat.card_congr (Equiv.ofBijective _ (full_bijective (K := K)))]
    exact (combined_distribution (K := K)).2.2.2.2
  fin_cases n <;> first | exact small_count _ (by decide) | exact hd false | exact hd true | exact hf

def orbitLaw (t : ℕ) (f : ℕ → ℕ) :=
  f 0 + f 1 + 2*f 2 + 3*f 3 + (1+inverseNumber t)*f 4 +
    inverseNumber t*f 5 + fullNumber t*f 6

theorem graph_sum (t : ℕ) (f : ℕ → ℕ) :
    ∑ n : Fin 11, graphNumber t n * f (graphWeight n) = orbitLaw t f := by
  simp [Fin.sum_univ_succ,graphNumber,graphWeight,orbitLaw]
  ring

theorem all_census (f : ℕ → ℕ) :
    ∑ z : JointClasses K, f (classWeight z) = orbitLaw (Fintype.card K-1) f := by
  rw [← Fintype.sum_fiberwise (classShape (K := K)),← graph_sum]
  apply sum_congr rfl
  intro n _
  have he (z : GraphFiber K n) : f (classWeight z.val) = f (graphWeight n) := by
    rw [classWeight,z.property]
  have hc := graph_count (K := K) n
  rw [Nat.card_eq_fintype_card] at hc
  simp only [he,sum_const,card_univ,smul_eq_mul,hc]

def jointCount (K : Type*) [Field K] [DecidableEq K] (m : ℕ) :=
  Nat.card {z : JointClasses K // classWeight z = m}

theorem all_histogram :
    let t := Fintype.card K-1
    let h := Nat.gcd 2 t
    let d := Nat.gcd 3 t
    jointCount K 0 = 1 ∧ jointCount K 1 = 1 ∧ jointCount K 2 = 2 ∧ jointCount K 3 = 3 ∧
    jointCount K 4 = 1 + (t+h)/2 ∧ jointCount K 5 = (t+h)/2 ∧
    jointCount K 6 = (t^2+3*t+2*d)/6 := by
  have h (n : ℕ) : jointCount K n = orbitLaw (Fintype.card K-1) (fun j => if j=n then 1 else 0) := by
    rw [jointCount,Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter]
    exact all_census (K := K) (fun j => if j=n then 1 else 0)
  simp only [h]
  norm_num [orbitLaw,inverseNumber,fullNumber]

theorem twice_inverse (t : ℕ) : 2 * inverseNumber t = t + Nat.gcd 2 t := by
  unfold inverseNumber
  rw [Nat.gcd_rec]
  have h : t%2 = 0 ∨ t%2 = 1 := by omega
  rcases h with h|h <;> rw [h] <;> norm_num <;> omega

theorem all_total :
    let t := Fintype.card K-1
    Nat.card (JointClasses K) = 8 + t + Nat.gcd 2 t + (t^2+3*t+2*Nat.gcd 3 t)/6 := by
  have h := all_census (K := K) (fun _ => 1)
  simp only [sum_const,card_univ,smul_eq_mul,mul_one,orbitLaw,fullNumber] at h
  rw [Nat.card_eq_fintype_card,h]
  dsimp only
  have he := twice_inverse (Fintype.card K-1)
  omega

#print axioms graph_count
#print axioms graph_sum
#print axioms all_census
#print axioms all_histogram
#print axioms twice_inverse
#print axioms all_total

end ChebyshevLocal
