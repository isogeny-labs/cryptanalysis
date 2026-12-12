import PartitionSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {D E : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}

def AdmissibleSize (n k : ℕ) :=
  (∃ d : ℕ, d ∣ n ∧ k = d^2) ∨ (∃ d : ℕ, 3*d ∣ n ∧ k = 3*d^2)

variable [Fintype K]

theorem size_units (K : Type*) [Field K] [Fintype K] :
    Nat.card Kˣ = Fintype.card K - 1 := by
  rw [Nat.card_eq_fintype_card,Fintype.card_units]

theorem size_index_iff (D : Subgroup Kˣ) :
    3 ∣ D.index ↔ 3 * Nat.card D ∣ Nat.card Kˣ := by
  rw [← D.card_mul_index,mul_comm 3]
  exact ⟨mul_dvd_mul_left _,Nat.dvd_of_mul_dvd_mul_left Nat.card_pos⟩

theorem units_of_size {d : ℕ} (hd : d ∣ Nat.card Kˣ) :
    ∃ D : Subgroup Kˣ, Nat.card D = d := by
  refine ⟨(powMonoidHom (α := Kˣ) d).ker,?_⟩
  rw [IsCyclic.card_powMonoidHom_ker,Nat.gcd_eq_right hd]

theorem stable_size (hu : StableBlock U) : AdmissibleSize (Nat.card Kˣ) (Nat.card U) := by
  obtain ⟨D,rfl|⟨rfl,hd⟩⟩ := stable_cases hu
  · exact Or.inl ⟨_,D.card_subgroup_dvd_card,small_order D⟩
  · exact Or.inr ⟨_,(size_index_iff D).mp hd,large_order_three hd⟩

theorem realize_size {k : ℕ} (hk : AdmissibleSize (Nat.card Kˣ) k) :
    ∃ U : Subgroup ↥(productTriples K), StableBlock U ∧ Nat.card U = k := by
  rcases hk with ⟨d,hd,rfl⟩|⟨d,hd,rfl⟩
  · obtain ⟨D,rfl⟩ := units_of_size hd
    exact ⟨smallBlock D,small_stable D,small_order D⟩
  · obtain ⟨D,rfl⟩ := units_of_size (dvd_trans (dvd_mul_left d 3) hd)
    exact ⟨largeBlock D,large_stable D,large_order_three ((size_index_iff D).mpr hd)⟩

variable {h : ThreeVertex H}
variable (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem size_spectrum (x : OrientedLift K h) (k : ℕ) :
    (∃ R, InvariantRelation R ∧ classSize R x = k) ↔
      AdmissibleSize (Fintype.card K - 1) k := by
  rw [← size_units K]
  constructor
  · rintro ⟨R,hr,rfl⟩
    rw [recover_relation hc hq hr,class_size_block hc]
    exact stable_size (origin_stable hc hq hr)
  · intro hk
    obtain ⟨U,hu,rfl⟩ := realize_size hk
    exact ⟨blockRelation h U,stable_relation hc hq hu,class_size_block hc U x⟩

include hc hq in
theorem unique_size_spectrum (x : OrientedLift K h) (k : ℕ) :
    (∃! R, InvariantRelation R ∧ classSize R x = k) ↔
      AdmissibleSize (Fintype.card K - 1) k := by
  rw [← size_spectrum hc hq x k]
  refine ⟨ExistsUnique.exists,?_⟩
  rintro ⟨R,hr,rfl⟩
  exact ⟨R,⟨hr,rfl⟩,fun _ hs => partition_unique hc hq hs.1 hr x hs.2⟩

#print axioms size_units
#print axioms size_index_iff
#print axioms units_of_size
#print axioms stable_size
#print axioms realize_size
#print axioms size_spectrum
#print axioms unique_size_spectrum

end Effective
end ChebyshevLocal
