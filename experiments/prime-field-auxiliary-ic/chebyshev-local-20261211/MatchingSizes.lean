import KleinWidth

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def kleinOf (q : Six K) := kleinClass (diagClass q)

abbrev KleinVectors (a : KleinClasses K) := {r : Six K // kleinOf r = a}

def kleinSize (q : Six K) := Nat.card (KleinVectors (kleinOf q))
def matchingSize (q : Six K) := Nat.card {r : Six K // matchingOf r = matchingOf q}

def reflectVectors (a : KleinClasses K) : KleinVectors a ≃ KleinVectors (reflectKlein a) := by
  refine Equiv.subtypeEquiv (relabelling oddSwap) ?_
  intro r
  change kleinOf r = a ↔ reflectKlein (kleinOf r) = reflectKlein a
  exact (Function.Involutive.injective reflect_involution).eq_iff.symm

theorem reflect_vectors_apply (a : KleinClasses K) (r : KleinVectors a) :
    (reflectVectors a r).val = permSix oddSwap r.val := rfl

theorem matching_equal_sizes (a b : KleinClasses K) (h : matchingClass a = matchingClass b) :
    Nat.card (KleinVectors b) = Nat.card (KleinVectors a) := by
  rcases (matching_eq a b).mp h with rfl|rfl
  · rfl
  · exact (Nat.card_congr (reflectVectors a)).symm

theorem klein_equal_sizes (q : Six K) (x : Classes K) (h : kleinClass x = kleinOf q) :
    Nat.card {r : Six K // diagClass r = x} = orbitSize q := by
  obtain ⟨s,rfl⟩ := (klein_eq (diagClass q) x).mp h.symm
  symm
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (relabelling s.val) ?_
  intro r
  change related q r ↔ moveClass s.val (diagClass r) = moveClass s.val (diagClass q)
  have hi : Function.Injective (moveClass (K := K) s.val) := (diagPerm s.val).injective
  rw [hi.eq_iff,← diag_eq,eq_comm]

def kleinSizeAt (t : ℕ) (S : EdgeSet) := kleinWidth S * t^(S.card - orbitExponent S)

variable [Fintype K]

theorem klein_diagonal_size (q : Six K) :
    kleinSize q = kleinWidth (positions q) * orbitSize q := by
  rw [← klein_width q]
  exact selected_fibers diagClass (fun x => kleinClass x = kleinOf q) _ (klein_equal_sizes q)

theorem klein_size (q : Six K) :
    kleinSize q = kleinSizeAt (Fintype.card K-1) (positions q) := by
  rw [klein_diagonal_size,orbit_size,kleinSizeAt]

theorem klein_size_support {q r : Six K} (h : positions q = positions r) :
    kleinSize q = kleinSize r := by rw [klein_size,klein_size,h]

theorem matching_size [DecidableEq K] (q : Six K) :
    matchingSize q = kleinSize q * directMatching q := by
  rw [direct_matching,mul_comm]
  exact selected_fibers kleinOf (fun a => matchingClass a = matchingOf q) _ (fun a ha =>
    matching_equal_sizes (kleinOf q) a ha.symm)

theorem matching_size_direct [inst : DecidableEq K] (q : Six K) :
    matchingSize q = kleinSizeAt (Fintype.card K-1) (positions q) * directMatching q := by
  have hi : inst = Classical.typeDecidableEq K := Subsingleton.elim _ _
  subst inst
  rw [matching_size,klein_size]
  rfl

#print axioms reflect_vectors_apply
#print axioms matching_equal_sizes
#print axioms klein_equal_sizes
#print axioms klein_diagonal_size
#print axioms klein_size
#print axioms klein_size_support
#print axioms matching_size
#print axioms matching_size_direct

end ChebyshevLocal
