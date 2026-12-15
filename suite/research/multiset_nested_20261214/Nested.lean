namespace Nested

-- Both coefficient lists and value lists are vectors over 13 symbols.
abbrev Vec (n : Nat) := Fin n → Fin 13

theorem enumerate (n : Nat) : ∃ l : List (Vec n), ∀ x, x ∈ l := by
  induction n with
  | zero =>
    refine ⟨[fun i => Fin.elim0 i], ?_⟩
    intro x
    apply List.mem_singleton.mpr
    funext i
    exact Fin.elim0 i
  | succ n ih =>
    obtain ⟨l, covers⟩ := ih
    let cons (a : Fin 13) (v : Vec n) : Vec (n+1) :=
      fun i => Fin.cases (motive := fun _ => Fin 13) a v i
    refine ⟨(List.finRange 13).flatMap (fun a => l.map (cons a)), ?_⟩
    intro x
    refine List.mem_flatMap.mpr ⟨x 0, List.mem_finRange _, ?_⟩
    refine List.mem_map.mpr ⟨fun i => x i.succ, covers _, ?_⟩
    funext i
    cases i using Fin.cases <;> simp [cons]

theorem uniqueList {α : Type} (l : List α) :
    ∃ s : List α, s.Nodup ∧ l ⊆ s := by
  classical
  induction l with
  | nil => exact ⟨[], by simp, by simp⟩
  | cons x xs ih =>
    obtain ⟨s,nd,h⟩ := ih
    by_cases hx : x ∈ s
    · refine ⟨s,nd,?_⟩
      intro z hz
      rcases List.mem_cons.mp hz with rfl | hz
      · exact hx
      · exact h hz
    · refine ⟨x :: s,List.nodup_cons.mpr ⟨hx,nd⟩,?_⟩
      intro z hz
      exact List.mem_cons.mpr ((List.mem_cons.mp hz).imp_right (fun q => h q))

-- Full rank with exactly as many columns as sites forbids any collision.
theorem square {n : Nat} (ev : Vec n → Vec n)
    (full : ∀ b, ∃ x, ev x = b) (x y : Vec n) (eq : ev x = ev y) : x = y := by
  classical
  obtain ⟨l,cover⟩ := enumerate n
  obtain ⟨s,nd,sub⟩ := uniqueList l
  have allMem : ∀ z, z ∈ s := fun z => sub (cover z)
  by_cases h : x = y
  · exact h
  have inc : s ⊆ (s.erase x).map ev := by
    intro b _
    obtain ⟨z,rfl⟩ := full b
    apply List.mem_map.mpr
    by_cases hz : z = x
    · subst z
      exact ⟨y,(List.mem_erase_of_ne (Ne.symm h)).mpr (allMem y),eq.symm⟩
    exact ⟨z,(List.mem_erase_of_ne hz).mpr (allMem z),rfl⟩
  have small := nd.length_le_of_subset inc
  rw [List.length_map,List.length_erase_of_mem (allMem x)] at small
  have pos : 0 < s.length := List.length_pos_of_mem (allMem x)
  omega

-- At n=56, j designates either auxiliary monomial. An old cubic
-- has coefficient zero there. The unit column has coefficient one.
theorem noCubic (ev : Vec 56 → Vec 56) (full : ∀ b, ∃ x, ev x = b)
    (j : Fin 56) (aux old : Vec 56) (ha : aux j = 1) (ho : old j = 0) :
    ev aux ≠ ev old := by
  intro eq
  have e := congrFun (square ev full aux old eq) j
  rw [ha,ho] at e
  contradiction

end Nested
#print axioms Nested.enumerate
#print axioms Nested.uniqueList
#print axioms Nested.square
#print axioms Nested.noCubic
