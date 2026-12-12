import BlockOrders

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {D E : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}

theorem triple_square_dvd {d e : ℕ} (hd : 0 < d) (h : 3 * d^2 ∣ e^2) : 3*d ∣ e := by
  have hde := (Nat.pow_dvd_pow_iff (by decide : 2 ≠ 0)).mp
    (dvd_trans (dvd_mul_left (d^2) 3) h)
  obtain ⟨m,rfl⟩ := hde
  rw [mul_pow,mul_comm 3] at h
  have hm := Nat.prime_three.dvd_of_dvd_pow (Nat.dvd_of_mul_dvd_mul_left (pow_pos hd 2) h)
  rw [mul_comm 3]
  exact mul_dvd_mul_left _ hm

theorem square_dvd_triple {d e : ℕ} (hd : 0 < d) (h : d^2 ∣ 3 * e^2) : d ∣ e := by
  have ht : 3 * d^2 ∣ (3*e)^2 := by
    rw [mul_pow,sq 3,mul_assoc]
    exact mul_dvd_mul_left 3 h
  exact Nat.dvd_of_mul_dvd_mul_left (by decide) (triple_square_dvd hd ht)

theorem small_mono (h : D ≤ E) : smallBlock D ≤ smallBlock E :=
  fun _ ha i => h (ha i)

theorem large_mono (h : D ≤ E) : largeBlock D ≤ largeBlock E :=
  fun _ ha => large_block_iff.mpr fun i j => h (large_block_iff.mp ha i j)

theorem block_cube {a : ↥(productTriples K)} (ha : a ∈ largeBlock D) (i : Fin 3) :
    (a.val i)^3 ∈ D := by
  apply (QuotientGroup.eq_one_iff _).mp
  change QuotientGroup.mk' D (a.val i ^ 3) = 1
  rw [map_pow,ha i 0]
  exact residue_cube ha

variable [Fintype K]

theorem unit_kernel (D : Subgroup Kˣ) :
    (powMonoidHom (α := Kˣ) (Nat.card D)).ker = D := by
  apply IsCyclic.subgroup_eq_iff_card_eq.mpr
  rw [IsCyclic.card_powMonoidHom_ker,Nat.gcd_eq_right D.card_subgroup_dvd_card]

theorem large_le_small (h : 3 * Nat.card D ∣ Nat.card E) : largeBlock D ≤ smallBlock E := by
  intro a ha i
  have ht : (a.val i ^ 3) ^ Nat.card D = 1 := by
    change a.val i ^ 3 ∈ (powMonoidHom (α := Kˣ) (Nat.card D)).ker
    rw [unit_kernel]
    exact block_cube ha i
  rw [← unit_kernel E]
  change a.val i ^ Nat.card E = 1
  obtain ⟨m,hm⟩ := h
  rw [hm,pow_mul,pow_mul,ht,one_pow]

theorem stable_le_iff_dvd (hu : StableBlock U) (hv : StableBlock V) :
    U ≤ V ↔ Nat.card U ∣ Nat.card V := by
  refine ⟨Subgroup.card_dvd_of_le,?_⟩
  obtain ⟨D,rfl|⟨rfl,hd⟩⟩ := stable_cases hu <;>
    obtain ⟨E,rfl|⟨rfl,he⟩⟩ := stable_cases hv
  · rw [small_order,small_order,Nat.pow_dvd_pow_iff (by decide : 2 ≠ 0)]
    exact fun h => small_mono (IsCyclic.subgroup_le_iff_card_dvd.mpr h)
  · rw [small_order,large_order_three he]
    intro h
    apply le_trans _ (small_le_large E)
    exact small_mono (IsCyclic.subgroup_le_iff_card_dvd.mpr (square_dvd_triple Nat.card_pos h))
  · rw [large_order_three hd,small_order]
    exact fun h => large_le_small (triple_square_dvd Nat.card_pos h)
  · rw [large_order_three hd,large_order_three he]
    intro h
    apply large_mono
    exact IsCyclic.subgroup_le_iff_card_dvd.mpr
      ((Nat.pow_dvd_pow_iff (by decide : 2 ≠ 0)).mp (Nat.dvd_of_mul_dvd_mul_left (by decide) h))

#print axioms triple_square_dvd
#print axioms square_dvd_triple
#print axioms small_mono
#print axioms large_mono
#print axioms block_cube
#print axioms unit_kernel
#print axioms large_le_small
#print axioms stable_le_iff_dvd

end Effective
end ChebyshevLocal
