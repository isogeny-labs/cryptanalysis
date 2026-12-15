namespace Frontier

variable {V : Type} {q : Nat}

-- On a projective pencil of q+1 columns, any two different indices
-- generate the two original columns, including when these are dependent.
def Pencil (line : V → V → Fin (q+1) → V) (P : V → Prop) : Prop :=
  ∀ v w i j, i ≠ j → P (line v w i) → P (line v w j) → P v ∧ P w

theorem avoidLine (line : V → V → Fin (q+1) → V)
    (bad : List (V → Prop)) (v w : V)
    (small : bad.length ≤ q)
    (ok : ∀ P ∈ bad, Pencil line P ∧ (¬P v ∨ ¬P w)) :
    ∃ x, ∀ P ∈ bad, ¬P x := by
  classical
  let hit (P : V → Prop) : Nat :=
    if h : ∃ i, P (line v w i) then h.choose.val else q+1
  have witness : ∀ P ∈ bad, ∀ i, P (line v w i) → hit P = i.val := by
    intro P hp i hi
    have ex : ∃ j, P (line v w j) := ⟨i,hi⟩
    simp only [hit,dite_eq_left ex]
    by_cases e : ex.choose = i
    · exact congrArg Fin.val e
    have both := (ok P hp).1 v w _ _ e ex.choose_spec hi
    exact False.elim ((ok P hp).2.elim (fun h => h both.1) (fun h => h both.2))
  apply Classical.byContradiction
  intro none
  have sub : List.range (q+1) ⊆ bad.map hit := by
    intro k hk
    let i : Fin (q+1) := ⟨k,List.mem_range.mp hk⟩
    apply Classical.byContradiction
    intro missing
    apply none
    refine ⟨line v w i, ?_⟩
    intro P hp h
    exact missing (List.mem_map.mpr ⟨P,hp,witness P hp i h⟩)
  have size := List.nodup_range.length_le_of_subset sub
  rw [List.length_range,List.length_map] at size
  omega

theorem simultaneous (line : V → V → Fin (q+1) → V)
    (bad : List (V → Prop)) (small : bad.length ≤ q)
    (proper : ∀ P ∈ bad, Pencil line P ∧ ∃ v, ¬P v) (zero : V) :
    ∃ x, ∀ P ∈ bad, ¬P x := by
  induction bad with
  | nil => exact ⟨zero, by simp⟩
  | cons P ps ih =>
    obtain ⟨v,hv⟩ := ih (by simp at small; omega)
      (fun Q h => proper Q (List.mem_cons_of_mem _ h))
    obtain ⟨w,hw⟩ := (proper P (by simp)).2
    apply avoidLine line (P :: ps) v w small
    intro Q h
    refine ⟨(proper Q h).1,?_⟩
    rcases List.mem_cons.mp h with rfl | h
    · exact .inr hw
    · exact .inl (hv Q h)

end Frontier
#print axioms Frontier.avoidLine
#print axioms Frontier.simultaneous
