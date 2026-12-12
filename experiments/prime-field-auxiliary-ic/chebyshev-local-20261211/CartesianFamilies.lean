import AllocationCriteria

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} [Fintype ι] [Nonempty ι]
variable {F : ι → OrientedLift K h → OrientedLift K h → Prop}
variable (o : OrientedLift K h)
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

abbrev PrimeAssignment (K : Type*) [Field K] [Fintype K] (ι : Type*) :=
  ↥(Fintype.card K - 1).primeFactors → ι

abbrev CartesianFamilies (K : Type*) [Field K] (h : ThreeVertex H)
    (ι : Type*) [Fintype ι] :=
  {F : ι → OrientedLift K h → OrientedLift K h → Prop //
    ∃ hf : ∀ i, InvariantRelation (F i), Function.Bijective (tupleProjection hf)}

include hc hq in
theorem cartesian_iff_allocation (hf : ∀ i, InvariantRelation (F i)) :
    Function.Bijective (tupleProjection hf) ↔
      ∃! f : PrimeAssignment K ι, (fun i => classSize (F i) o) = coordinateSize f := by
  have hn : Fintype.card K - 1 ≠ 0 := by omega
  rw [tuple_bijective_iff hf o hc hq]
  constructor
  · rintro ⟨hg,hl⟩
    have hd (i : ι) : classSize (F i) o ∣ (Fintype.card K - 1)^2 :=
      ((size_bounds hn).mp ((size_spectrum hc hq o _).mp ⟨F i,hf i,rfl⟩)).1
    obtain ⟨f,he⟩ := allocation_of_sizes hn hd hg hl
    exact ⟨f,he,fun g hg' => coordinate_injective (hg'.symm.trans he)⟩
  · rintro ⟨f,he,_⟩
    have ht (i : ι) : classSize (F i) o = coordinateSize f i := congrFun he i
    exact ⟨by rw [he]; exact allocated_gcd hn f,fun i j hij => by
      rw [ht,ht]
      exact allocated_lcm hn f i j hij⟩

include hc hq in
theorem realize_assignment (f : PrimeAssignment K ι) :
    ∃! p : CartesianFamilies K h ι, (fun i => classSize (p.val i) o) = coordinateSize f := by
  have hn : Fintype.card K - 1 ≠ 0 := by omega
  have ht (i : ι) :=
    (size_spectrum hc hq o (coordinateSize f i)).mpr
      (Or.inl ⟨_,coordinate_dvd hn f i,rfl⟩)
  choose R hr he using ht
  have hb := (cartesian_iff_allocation o hc hq hr).mpr
    ⟨f,funext he,fun g hg => coordinate_injective (hg.symm.trans (funext he))⟩
  refine ⟨⟨R,hr,hb⟩,funext he,?_⟩
  intro q hq'
  obtain ⟨hs,_⟩ := q.property
  exact Subtype.ext (funext fun i => partition_unique hc hq (hs i) (hr i) o
    ((congrFun hq' i).trans (he i).symm))

include hc hq in
theorem family_assignment (p : CartesianFamilies K h ι) :
    ∃! f : PrimeAssignment K ι, (fun i => classSize (p.val i) o) = coordinateSize f := by
  obtain ⟨hf,hb⟩ := p.property
  exact (cartesian_iff_allocation o hc hq hf).mp hb

def cartesianEquiv : CartesianFamilies K h ι ≃ PrimeAssignment K ι where
  toFun p := (family_assignment o hc hq p).choose
  invFun f := (realize_assignment o hc hq f).choose
  left_inv p := by
    let f := (family_assignment o hc hq p).choose
    exact (realize_assignment o hc hq f).unique (realize_assignment o hc hq f).choose_spec.1
      (family_assignment o hc hq p).choose_spec.1
  right_inv f := by
    let p := (realize_assignment o hc hq f).choose
    exact (family_assignment o hc hq p).unique (family_assignment o hc hq p).choose_spec.1
      (realize_assignment o hc hq f).choose_spec.1

#print axioms cartesian_iff_allocation
#print axioms realize_assignment
#print axioms family_assignment

end Effective
end ChebyshevLocal
