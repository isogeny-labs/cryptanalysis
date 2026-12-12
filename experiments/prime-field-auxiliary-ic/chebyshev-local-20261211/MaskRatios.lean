import StableMasks

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def pairsFixed (p : ThreePerm) (S : EdgeSet) : Prop :=
  ∀ i ∈ livePairs S, p i = i

-- Give one edge of pair i the value x. All other present edges have value one.
def markedVec (S : EdgeSet) (i : Fin 3) (x : Kˣ) : Six K :=
  fillSupport S (fun e => if e.val = hi i then x else 1)

theorem marked_support (S : EdgeSet) (i : Fin 3) (x : Kˣ) :
    positions (markedVec S i x) = S := fill_positions _ _

theorem marked_opp (S : EdgeSet) (i : Fin 3) (x : Kˣ) (j : Fin 3) :
    opp (markedVec S i x) j =
      if j ∈ livePairs S then (if j = i then (x : K) else 1) else 0 := by
  have hd : lo j ≠ hi i := (show ∀ a b, lo a ≠ hi b by decide +kernel) j i
  have he : hi j = hi i ↔ j = i := (show ∀ a b, hi a = hi b ↔ a = b by decide +kernel) j i
  by_cases ha : hi j ∈ S <;> by_cases hb : lo j ∈ S <;>
    simp [opp,markedVec,fillSupport,livePairs,ha,hb,hd,he,apply_ite Units.val]

def markedClass (S : EdgeSet) (i : Fin 3) (x : Kˣ) : MaskClasses K S :=
  ⟨diagClass (markedVec S i x),marked_support _ _ _⟩

theorem marked_injective {S : EdgeSet} {i j : Fin 3} (hi : i ∈ livePairs S)
    (hj : j ∈ livePairs S) (hne : i ≠ j) :
    Function.Injective (markedClass (K := K) S i) := by
  intro x y he
  have hd : diagClass (markedVec S i x) = diagClass (markedVec S i y) :=
    congrArg Subtype.val he
  rw [diag_eq,orbit_iff] at hd
  obtain ⟨_,u,hu⟩ := hd
  rw [opp_iff] at hu
  have hj' := hu j
  have hi' := hu i
  simp only [marked_opp,hj,hi,ite_true,ite_eq_right hne.symm,mul_one] at hj' hi'
  exact Units.ext (by rw [hi',← hj',one_mul])

theorem marked_bijective [Fintype K] {S : EdgeSet} {i j : Fin 3} (hne : i ≠ j)
    (hp : livePairs S = {i,j}) : Function.Bijective (markedClass (K := K) S i) := by
  rw [Fintype.bijective_iff_injective_and_card]
  refine ⟨marked_injective (j := j) (by simp [hp]) (by simp [hp]) hne,?_⟩
  rw [Fintype.card_units,← Nat.card_eq_fintype_card (α := MaskClasses K S)]
  change _ = orbitCount K S
  rw [counts_on,orbitExponent,← live_card,hp]
  simp [hne]

theorem pair_exchange {s : FourPerm} {p : ThreePerm} {S : EdgeSet} {i j : Fin 3}
    (h : realizes (edgeIndex s) p) (hs : maskStable s S) (hne : i ≠ j)
    (hp : livePairs S = {i,j}) (hf : ¬ pairsFixed p S) :
    p i = j ∧ p j = i := by
  have ha : p i = i ∨ p i = j := by
    have hm := (live_stable h hs i).mpr (by simp [hp])
    simpa [hp] using hm
  have hb : p j = i ∨ p j = j := by
    have hm := (live_stable h hs j).mpr (by simp [hp])
    simpa [hp] using hm
  have hd := p.injective.ne hne
  rcases ha with ha | ha <;> rcases hb with hb | hb
  · exact (hd (ha.trans hb.symm)).elim
  · apply False.elim
    apply hf
    intro k hk
    simp only [hp,mem_insert,mem_singleton] at hk
    rcases hk with rfl | rfl <;> assumption
  · exact ⟨ha,hb⟩
  · exact (hd (ha.trans hb.symm)).elim

theorem marked_action {s : FourPerm} {p : ThreePerm} {S : EdgeSet} {i j : Fin 3}
    (h : realizes (edgeIndex s) p) (hs : maskStable s S) (hne : i ≠ j)
    (hp : livePairs S = {i,j}) (x : Kˣ) :
    moveClass s (markedClass S i x).val =
      (markedClass S i (if pairsFixed p S then x else x⁻¹)).val := by
  let y := if pairsFixed p S then x else x⁻¹
  change diagClass (permSix s (markedVec S i x)) = diagClass (markedVec S i y)
  rw [diag_eq,orbit_iff]
  constructor
  · intro e
    apply not_iff_not.mp
    change markedVec S i y e ≠ 0 ↔ markedVec S i x (edgeIndex s e) ≠ 0
    have hm (z : Kˣ) (a : Fin 6) : markedVec S i z a ≠ 0 ↔ a ∈ S := by
      have hw := Finset.ext_iff.mp (marked_support S i z) a
      simpa only [positions,mem_filter,mem_univ,true_and] using hw
    rw [hm,hm,hs]
  · refine ⟨if pairsFixed p S then 1 else x⁻¹,?_⟩
    rw [opp_iff]
    intro k
    simp only [opp_perm h,marked_opp,live_stable h hs]
    by_cases hk : k ∈ livePairs S
    · simp only [hk,ite_true]
      by_cases hf : pairsFixed p S
      · simp [y,hf,hf k hk]
      obtain ⟨ha,hb⟩ := pair_exchange h hs hne hp hf
      simp only [hp,mem_insert,mem_singleton] at hk
      rcases hk with rfl | rfl <;> simp [y,hf,ha,hb,hne.symm]
    · simp [hk]

#print axioms marked_support
#print axioms marked_opp
#print axioms marked_injective
#print axioms marked_bijective
#print axioms pair_exchange
#print axioms marked_action

end ChebyshevLocal
