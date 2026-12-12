import PermutationCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def permSix (s : FourPerm) (q : Six K) : Six K := q ∘ edgeIndex s

def jointOrbit (q r : Six K) : Prop := ∃ s : FourPerm, related (permSix s q) r

theorem edgeAt_perm (s : FourPerm) (a b : Idx) (h : a ≠ b) :
    edgeIndex s (edgeAt a b) = edgeAt (s a) (s b) := by
  have hs (i j : Idx) : edgeAt i j = edgeAt j i := by
    revert i j; decide +kernel
  fin_cases a <;> fin_cases b <;> first | contradiction | rfl | exact hs _ _

theorem edgeIndex_mul (s t : FourPerm) (i : Fin 6) :
    edgeIndex (s*t) i = edgeIndex s (edgeIndex t i) := by
  have h (a b : Idx) (hn : a ≠ b) :
      edgeAt ((s*t) a) ((s*t) b) = edgeIndex s (edgeAt (t a) (t b)) :=
    (edgeAt_perm s _ _ (t.injective.ne hn)).symm
  fin_cases i
  · exact h 0 1 (by decide)
  · exact h 0 2 (by decide)
  · exact h 0 3 (by decide)
  · exact h 1 2 (by decide)
  · exact h 1 3 (by decide)
  · exact h 2 3 (by decide)

omit [Field K] in
theorem permSix_mul (s t : FourPerm) (q : Six K) :
    permSix t (permSix s q) = permSix (s*t) q := by
  funext i; simp only [permSix,Function.comp_apply,edgeIndex_mul]

omit [Field K] in
theorem permSix_one (q : Six K) : permSix 1 q = q := by
  funext i; fin_cases i <;> rfl

def opp (q : Six K) (i : Fin 3) := q (hi i)*q (lo i)

theorem opp_perm {s : FourPerm} {r : ThreePerm} (h : realizes (edgeIndex s) r)
    (q : Six K) (i : Fin 3) : opp (permSix s q) i = opp q (r i) := by
  simp only [opp,permSix,Function.comp_apply]
  rcases h i with ⟨a,b⟩ | ⟨a,b⟩ <;> rw [a,b]
  exact mul_comm _ _

theorem opp_iff (q r : Six K) (t : Kˣ) :
    proportional q r t ↔ ∀ i, opp r i = ↑t * opp q i := by
  constructor
  · rintro ⟨h0,h1,h2⟩ i
    fin_cases i
    · exact h0
    · exact h1
    · exact h2
  · exact fun h => ⟨h 0,h 1,h 2⟩

theorem related_perm (s : FourPerm) {q r : Six K} (h : related q r) :
    related (permSix s q) (permSix s r) := by
  obtain ⟨hz,t,hp⟩ := (orbit_iff _ _).mp h
  obtain ⟨u,hu⟩ := induced_perm s
  apply (orbit_iff _ _).mpr
  refine ⟨fun i => hz (edgeIndex s i),t,(opp_iff _ _ _).mpr ?_⟩
  intro i
  rw [opp_perm hu,opp_perm hu]
  exact (opp_iff _ _ _).mp hp _

theorem joint_equivalence : Equivalence (jointOrbit (K := K)) := by
  refine ⟨fun q => ⟨1, by rw [permSix_one]; exact related_equivalence.refl _⟩,?_,?_⟩
  · rintro q r ⟨s,h⟩
    refine ⟨s⁻¹,?_⟩
    have he := related_perm s⁻¹ (related_equivalence.symm h)
    simpa only [permSix_mul,mul_inv_cancel,permSix_one] using he
  · rintro q r v ⟨s,h⟩ ⟨t,k⟩
    exact ⟨s*t,by rw [← permSix_mul]; exact related_equivalence.trans (related_perm t h) k⟩

def jointSetoid (K : Type*) [Field K] : Setoid (Six K) := ⟨jointOrbit,joint_equivalence⟩
abbrev JointClasses (K : Type*) [Field K] := Quotient (jointSetoid K)
def jointClass (q : Six K) : JointClasses K := Quotient.mk _ q

theorem joint_eq (q r : Six K) : jointClass q = jointClass r ↔ jointOrbit q r := Quotient.eq

theorem perm_class (s : FourPerm) (q : Six K) : jointClass q = jointClass (permSix s q) :=
  (joint_eq _ _).mpr ⟨s,related_equivalence.refl _⟩

theorem related_class {q r : Six K} (h : related q r) : jointClass q = jointClass r :=
  (joint_eq _ _).mpr ⟨1,by rw [permSix_one]; exact h⟩

#print axioms edgeAt_perm
#print axioms edgeIndex_mul
#print axioms permSix_mul
#print axioms permSix_one
#print axioms opp_perm
#print axioms opp_iff
#print axioms related_perm
#print axioms joint_equivalence
#print axioms joint_eq
#print axioms perm_class
#print axioms related_class

end ChebyshevLocal
