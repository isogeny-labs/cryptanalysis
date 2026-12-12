import OrbitSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K] [DecidableEq K]

abbrev Pattern6 := Bool × Bool × Bool × Bool × Bool × Bool

def edgeMask (w : Pattern6) : Fin 6 → Bool :=
  ![w.1,w.2.1,w.2.2.1,w.2.2.2.1,w.2.2.2.2.1,w.2.2.2.2.2]

def bitSet (w : Pattern6) : EdgeSet := univ.filter fun i => edgeMask w i

theorem bitSet_mem (w : Pattern6) (i : Fin 6) : i ∈ bitSet w ↔ edgeMask w i :=
  ⟨fun h => (mem_filter.mp h).2, fun h => mem_filter.mpr ⟨mem_univ i,h⟩⟩

def maskEquiv : Pattern6 ≃ EdgeSet where
  toFun := bitSet
  invFun S := (decide (0 ∈ S),decide (1 ∈ S),decide (2 ∈ S),
    decide (3 ∈ S),decide (4 ∈ S),decide (5 ∈ S))
  left_inv w := by simp [bitSet_mem,edgeMask]
  right_inv S := by
    ext i
    fin_cases i <;> simp [bitSet_mem,edgeMask]

theorem mask_data (a b c d e f : Bool) :
    let S := maskEquiv (a,b,c,d,e,f)
    S.card = a.toNat + b.toNat + c.toNat + d.toNat + e.toNat + f.toNat ∧
    completePairs S = (f && a).toNat + (e && b).toNat + (d && c).toNat := by
  dsimp only [maskEquiv, Equiv.coe_fn_mk]
  constructor
  · rw [bitSet, card_filter, Fin.sum_univ_succ, Fin.sum_univ_succ, Fin.sum_univ_succ,
      Fin.sum_univ_succ, Fin.sum_univ_succ, Fin.sum_univ_succ]
    simp [edgeMask,Bool.toNat,add_assoc]; rfl
  · simp [completePairs,bitSet_mem,edgeMask,Bool.toNat]

def census (t : ℕ) (f : ℕ → ℕ) :=
  f 0 + 6*f 1 + 15*f 2 + 20*f 3 + (12+3*t)*f 4 + 6*t*f 5 + t^2*f 6

set_option maxHeartbeats 1800000 in
theorem mask_census (t : ℕ) (f : ℕ → ℕ) :
    ∑ S : EdgeSet, t^orbitExponent S * f S.card = census t f := by
  rw [← Equiv.sum_comp maskEquiv (fun S => t^orbitExponent S * f S.card)]
  simp only [Fintype.sum_prod_type, orbitExponent, (mask_data _ _ _ _ _ _).1,
    (mask_data _ _ _ _ _ _).2, Fintype.sum_bool]
  norm_num [census]
  ring

variable [Fintype K]

theorem class_census (f : ℕ → ℕ) :
    ∑ z : Classes K, f (classSupport z).card = census (Fintype.card K-1) f := by
  rw [← Fintype.sum_fiberwise (classSupport (K := K)), ← mask_census]
  apply sum_congr rfl
  intro S _
  have he (z : {z : Classes K // classSupport z = S}) :
      f (classSupport z.val).card = f S.card := by rw [z.property]
  have hc := counts_on (K := K) S
  unfold orbitCount at hc
  rw [Nat.card_eq_fintype_card] at hc
  simp only [he, sum_const, card_univ, smul_eq_mul,hc]

def classesOfSize (K : Type*) [Field K] [DecidableEq K] (n : ℕ) :=
  Nat.card {z : Classes K // (classSupport z).card = n}

theorem size_histogram :
    let t := Fintype.card K-1
    classesOfSize K 0 = 1 ∧ classesOfSize K 1 = 6 ∧ classesOfSize K 2 = 15 ∧
    classesOfSize K 3 = 20 ∧ classesOfSize K 4 = 12+3*t ∧
    classesOfSize K 5 = 6*t ∧ classesOfSize K 6 = t^2 := by
  have h (n : ℕ) : classesOfSize K n = census (Fintype.card K-1) (fun j => if j=n then 1 else 0) := by
    rw [classesOfSize, Nat.card_eq_fintype_card, Fintype.card_subtype, card_filter]
    exact class_census (K := K) (fun j => if j=n then 1 else 0)
  simp only [h]
  norm_num [census]

theorem count_all_orbits :
    let t := Fintype.card K-1
    Nat.card (Classes K) = 54+9*t+t^2 := by
  have h := class_census (K := K) (fun _ => 1)
  simp only [sum_const,card_univ,smul_eq_mul,mul_one] at h
  rw [Nat.card_eq_fintype_card,h]
  unfold census
  ring

#print axioms maskEquiv

#print axioms bitSet_mem
#print axioms mask_data
#print axioms mask_census
#print axioms class_census
#print axioms size_histogram
#print axioms count_all_orbits

end ChebyshevLocal
