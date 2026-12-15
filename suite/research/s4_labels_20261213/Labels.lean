import Std

namespace GridLabels
open Lean.Grind

variable {K V : Type} [CommRing K]

-- A row is a finite linear combination of candidate rows. The determinant
-- functional at a fixed row position respects these combinations.
def combine (add : V → V → V) (scale : K → V → V) (zero : V) :
    List (K × V) → V
  | [] => zero
  | (c,x)::xs => add (scale c x) (combine add scale zero xs)

theorem pick (add : V → V → V) (scale : K → V → V) (zero : V)
    (f : V → K) (hz : f zero = 0)
    (hlin : ∀ a x y, f (add (scale a x) y) = a*f x + f y)
    (xs : List (K × V)) (hn : f (combine add scale zero xs) ≠ 0) :
    ∃ p ∈ xs, f p.2 ≠ 0 := by
  induction xs with
  | nil => exact False.elim (hn hz)
  | cons p ps ih =>
    rcases p with ⟨a,x⟩
    by_cases hx : f x = 0
    · have h : f (combine add scale zero ps) ≠ 0 := by
        intro he
        apply hn
        rw [combine, hlin, hx, he]
        grind
      obtain ⟨q,hq,hf⟩ := ih h
      exact ⟨q,List.mem_cons_of_mem _ hq,hf⟩
    · exact ⟨(a,x),List.mem_cons_self,hx⟩

inductive Chosen : List (List (K × V)) → List V → Prop where
  | nil : Chosen [] []
  | cons {xs : List (K × V)} {v : V} {rows vs} :
      (∃ c, (c,v) ∈ xs) → Chosen rows vs → Chosen (xs::rows) (v::vs)

-- Rows are processed in order, appending choices to the fixed prefix.
theorem selectRows (add : V → V → V) (scale : K → V → V) (zero : V)
    (det : List V → K) (hz : ∀ l r, det (l ++ zero :: r) = 0)
    (hlin : ∀ l r a x y, det (l ++ add (scale a x) y :: r) =
      a * det (l ++ x :: r) + det (l ++ y :: r))
    (rows : List (List (K × V))) (pre : List V)
    (hn : det (pre ++ rows.map (combine add scale zero)) ≠ 0) :
    ∃ chosen : List V, Chosen rows chosen ∧
      det (pre ++ chosen) ≠ 0 := by
  induction rows generalizing pre with
  | nil => exact ⟨[], .nil, hn⟩
  | cons row rows ih =>
    let rest := rows.map (combine add scale zero)
    obtain ⟨⟨c,v⟩,hv,hne⟩ := pick add scale zero
      (fun x => det (pre ++ x :: rest)) (hz pre rest) (hlin pre rest) row hn
    have hs : det ((pre ++ [v]) ++ rest) ≠ 0 := by
      simpa only [List.append_assoc, List.singleton_append] using hne
    obtain ⟨vs,hvs,hf⟩ := ih (pre ++ [v]) hs
    exact ⟨v::vs, .cons ⟨c,hv⟩ hvs, by simpa using hf⟩

end GridLabels

#print axioms GridLabels.pick
#print axioms GridLabels.selectRows
