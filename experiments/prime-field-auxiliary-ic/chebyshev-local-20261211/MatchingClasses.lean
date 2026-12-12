import MatchingGroup

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def matchingRelated (a b : KleinClasses K) := a = b ∨ reflectKlein a = b

theorem matching_equivalence : Equivalence (matchingRelated (K := K)) := by
  refine ⟨fun _ => Or.inl rfl,?_,?_⟩
  · rintro a _ (rfl|rfl)
    · exact Or.inl rfl
    · exact Or.inr (reflect_involution a)
  · rintro a _ _ (rfl|rfl) (rfl|rfl)
    · exact Or.inl rfl
    · exact Or.inr rfl
    · exact Or.inr rfl
    · exact Or.inl (reflect_involution a).symm

def matchingSetoid (K : Type*) [Field K] : Setoid (KleinClasses K) :=
  ⟨matchingRelated,matching_equivalence⟩

abbrev MatchingClasses (K : Type*) [Field K] := Quotient (matchingSetoid K)

def matchingClass (a : KleinClasses K) : MatchingClasses K := Quotient.mk _ a
def matchingOf (q : Six K) := matchingClass (kleinClass (diagClass q))

theorem matching_eq (a b : KleinClasses K) :
    matchingClass a = matchingClass b ↔ a = b ∨ reflectKlein a = b := Quotient.eq

theorem matching_diagonal_iff (x y : Classes K) :
    matchingClass (kleinClass x) = matchingClass (kleinClass y) ↔
      ∃ s : MatchingPerm, moveClass s.val x = y := by
  rw [matching_eq]
  change kleinClass x = kleinClass y ∨
    kleinClass (moveClass oddSwap x) = kleinClass y ↔ _
  rw [klein_eq,klein_eq]
  constructor
  · rintro (⟨u,h⟩|⟨u,h⟩)
    · exact ⟨⟨u.val,klein_matching u.property⟩,h⟩
    · rw [move_mul] at h
      exact ⟨⟨oddSwap*u.val,(matching_cosets _).mpr (Or.inr ⟨u,rfl⟩)⟩,h⟩
  · rintro ⟨⟨s,hs⟩,h⟩
    change moveClass s x = y at h
    rcases (matching_cosets s).mp hs with hu|⟨u,rfl⟩
    · exact Or.inl ⟨⟨s,hu⟩,h⟩
    · rw [← move_mul] at h
      exact Or.inr ⟨u,h⟩

theorem matching_vector_iff (q r : Six K) :
    matchingOf q = matchingOf r ↔
      ∃ s : FourPerm, preservesFirst s ∧ ∃ g : Scales K, rescale g (permSix s q) = r := by
  rw [matchingOf,matchingOf,matching_diagonal_iff]
  constructor
  · rintro ⟨s,hs⟩
    rw [move_mk,diag_eq] at hs
    exact ⟨s.val,s.property,hs⟩
  · rintro ⟨s,h,g,hg⟩
    exact ⟨⟨s,h⟩,(diag_eq _ _).mpr ⟨g,hg⟩⟩

def forgetMatching : MatchingClasses K → JointClasses K :=
  Quotient.lift forgetAll (by
    rintro a _ (rfl|rfl)
    · rfl
    · rw [forgetAll,forgetAll,reflect_forget,odd_forget])

theorem forget_matching_vector (q : Six K) :
    forgetMatching (matchingOf q) = jointClass q := rfl

def matchingWeight (b : MatchingClasses K) := classWeight (forgetMatching b)

theorem matching_weight_mk (a : KleinClasses K) :
    matchingWeight (matchingClass a) = kleinWeight a :=
  (forget_weight _).trans (forget_klein_weight a)

theorem matching_vector_weight (q : Six K) :
    matchingWeight (matchingOf q) = (positions q).card := weight_mk q

def matchingMultiplicity (b : MatchingClasses K) := Nat.card {a // matchingClass a = b}

theorem matching_multiplicity (a : KleinClasses K) :
    matchingMultiplicity (matchingClass a) = if byReflection a then 1 else 2 := by
  let S : Finset (KleinClasses K) := {a,reflectKlein a}
  have he : {b // matchingClass b = matchingClass a} ≃ ↥S := by
    apply Equiv.subtypeEquivRight
    intro b
    rw [eq_comm,matching_eq]
    simp only [S,mem_insert,mem_singleton,eq_comm]
  rw [matchingMultiplicity,Nat.card_congr he,Nat.card_eq_fintype_card,Fintype.card_coe]
  by_cases h : reflectKlein a = a
  · simp [byReflection,S,h]
  · simp [byReflection,S,h,Ne.symm h]

theorem matching_one_or_two (b : MatchingClasses K) :
    matchingMultiplicity b = 1 ∨ matchingMultiplicity b = 2 := by
  induction b using Quotient.inductionOn with
  | _ a =>
    change matchingMultiplicity (matchingClass a) = 1 ∨ matchingMultiplicity (matchingClass a) = 2
    rw [matching_multiplicity]
    split <;> simp

#print axioms matching_equivalence
#print axioms matching_eq
#print axioms matching_diagonal_iff
#print axioms matching_vector_iff
#print axioms forget_matching_vector
#print axioms matching_weight_mk
#print axioms matching_vector_weight
#print axioms matching_multiplicity
#print axioms matching_one_or_two

end ChebyshevLocal
