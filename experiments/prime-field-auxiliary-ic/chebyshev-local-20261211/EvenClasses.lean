import FivePolynomials

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- The alternating group on the four vertices is the kernel of the sign.
def evenSubgroup : Subgroup FourPerm := Equiv.Perm.sign.ker
abbrev EvenPerm := ↥evenSubgroup

theorem even_mem (s : FourPerm) :
    s ∈ evenSubgroup ↔ Equiv.Perm.sign s = 1 := Iff.rfl

def evenRelated (x y : Classes K) : Prop := ∃ s : EvenPerm, moveClass s.val x = y

theorem even_equivalence : Equivalence (evenRelated (K := K)) := by
  refine ⟨fun z => ⟨1,move_one z⟩,?_,?_⟩
  · rintro x _ ⟨s,rfl⟩
    exact ⟨s⁻¹,move_inv s.val x⟩
  · rintro x _ _ ⟨s,rfl⟩ ⟨u,rfl⟩
    exact ⟨s*u,(move_mul s.val u.val x).symm⟩

def evenSetoid (K : Type*) [Field K] : Setoid (Classes K) :=
  ⟨evenRelated,even_equivalence⟩

abbrev EvenClasses (K : Type*) [Field K] := Quotient (evenSetoid K)

def evenClass (x : Classes K) : EvenClasses K := Quotient.mk _ x

theorem even_eq (x y : Classes K) : evenClass x = evenClass y ↔ evenRelated x y :=
  Quotient.eq

theorem even_vector_iff (q r : Six K) :
    evenClass (diagClass q) = evenClass (diagClass r) ↔
      ∃ s : FourPerm, Equiv.Perm.sign s = 1 ∧ ∃ g : Scales K, rescale g (permSix s q) = r := by
  rw [even_eq]
  constructor
  · rintro ⟨s,hs⟩
    rw [move_mk,diag_eq] at hs
    exact ⟨s.val,s.property,hs⟩
  · rintro ⟨s,h,g,hg⟩
    exact ⟨⟨s,h⟩,(diag_eq _ _).mpr ⟨g,hg⟩⟩

theorem even_invariant (s : EvenPerm) (x : Classes K) :
    evenClass (moveClass s.val x) = evenClass x := ((even_eq _ _).mpr ⟨s,rfl⟩).symm

def evenWeight : EvenClasses K → ℕ :=
  Quotient.lift (fun x => (classSupport x).card) (by
    rintro x _ ⟨s,rfl⟩
    exact (move_size s.val x).symm)

theorem even_weight_mk (x : Classes K) :
    evenWeight (evenClass x) = (classSupport x).card := rfl

def evenRow (i : Fin 5) := i = 0 ∨ i = 2 ∨ i = 3

theorem even_rep (i : Fin 5) :
    Equiv.Perm.sign (cycleRep i) = 1 ↔ evenRow i := by
  fin_cases i <;> norm_num [cycleRep,liftsList,evenRow,Equiv.Perm.sign_mul,
    Equiv.Perm.sign_swap (show (1 : Idx) ≠ 2 by decide),
    Equiv.Perm.sign_swap (show (0 : Idx) ≠ 3 by decide),
    Equiv.Perm.sign_swap (show (0 : Idx) ≠ 1 by decide),
    Equiv.Perm.sign_swap (show (2 : Idx) ≠ 3 by decide)]

theorem even_row_iff (s : FourPerm) : s ∈ evenSubgroup ↔ evenRow (vertexRow s) := by
  obtain ⟨u,hu⟩ := row_conjugate s
  have he : Equiv.Perm.sign s = Equiv.Perm.sign (cycleRep (vertexRow s)) := by
    calc
      _ = Equiv.Perm.sign (u⁻¹ * cycleRep (vertexRow s) * u) := congrArg _ hu
      _ = _ := by rw [map_mul,map_mul,map_inv,mul_comm _ (Equiv.Perm.sign u),
        ← mul_assoc,mul_inv_cancel,one_mul]
  rw [even_mem,he,even_rep]

open Polynomial

theorem even_rows (f : Fin 5 → ℕ[X]) :
    ∑ s : EvenPerm, f (vertexRow s.val) = f 0 + 3*f 2 + 8*f 3 := by
  rw [← sum_subtype (univ.filter (fun s : FourPerm => s ∈ evenSubgroup))
    (by simp) (fun s => f (vertexRow s)),sum_filter]
  simp only [even_row_iff]
  have h := row_multiplicities (fun i => if evenRow i then f i else 0)
  simpa [evenRow] using h

theorem even_card : Fintype.card EvenPerm = 12 := by
  have h := even_rows (fun _ => 1)
  simp only [sum_const,card_univ,nsmul_eq_mul,mul_one] at h
  norm_num at h
  exact_mod_cast h

#print axioms even_mem
#print axioms even_equivalence
#print axioms even_eq
#print axioms even_vector_iff
#print axioms even_invariant
#print axioms even_weight_mk
#print axioms even_rep
#print axioms even_row_iff
#print axioms even_rows
#print axioms even_card

end ChebyshevLocal
