/-
  Large-prime residual relations: the elimination identities the pipeline of
  `research/prime_field_large_prime_residual_20261214` relies on.

  Zero dependencies: Lean 4 core only (toolchain `leanprover/lean4:v4.35.0`), no
  Mathlib. Congruence modulo the subgroup order `r` is written as the core
  divisibility `(r : Int) ∣ (a - b)`, so nothing here needs `ZMod`.

  What is formalised, and why it is the load-bearing mathematics of the lead:

  * A relation collected by the harness is
        `⟨S_i, L_i, c_i⟩`  meaning  `S_i · x + L_i · ℓ ≡ c_i  (mod r)`,
    where `x` are the unknown logarithms of the base ("small") points, `ℓ` the
    unknown logarithms of the large primes, and `c_i` the known multiplier.
    The harness never learns `ℓ`. The only way a partial relation can ever
    contribute a usable row is for an integer combination to annihilate the
    whole auxiliary block, and the theorems below are exactly the statement
    that this is sound and that it is sound *whatever* `ℓ` is.

  * `dot_wrows` is the associativity `(wᵀ M) · ℓ = w · (M ℓ)`. It is what turns
    "the weights kill every auxiliary *column*" into "the unknown auxiliary
    logarithms drop out", which is the step the pipeline actually needs:
    column-wise annihilation is checkable, knowledge of `ℓ` is not.

  * `single_large_prime_elimination` is the two-row case, the subtraction that
    merges two partials sharing one large prime.

  * `large_prime_cycle_elimination` is the general case: any weight vector that
    annihilates the auxiliary block columnwise sends a list of partial
    relations to a relation in the base block alone. A cycle in the
    large-prime graph is one such weight vector; nothing in the proof mentions
    cycles, which is why the harness needs no cycle finder and gets the same
    rows from ordinary elimination with the auxiliary columns pivoted first.

  * `merged_row_support_subset` bounds the fill: a merged row is zero at every
    base column where every source row was zero. This is the formal content of
    the fill measurements in `REPORT.md` -- merging cannot create support out
    of nothing, so all measured fill comes from the union of the source
    supports.

  Nothing here is an ECDLP claim, a measurement or a speed claim. These are
  identities about integer linear algebra modulo `r`.
-/

namespace LargePrimeResidual

/-! ## Vectors and matrices as lists -/

/-- Inner product, truncating at the shorter list. -/
def dot : List Int → List Int → Int
  | a :: as, b :: bs => a * b + dot as bs
  | _, _ => 0

/-- Scale a vector. -/
def smul (c : Int) : List Int → List Int
  | [] => []
  | x :: xs => c * x :: smul c xs

/-- Add two vectors, keeping the tail of the longer one. -/
def vadd : List Int → List Int → List Int
  | [], ys => ys
  | xs, [] => xs
  | x :: xs, y :: ys => (x + y) :: vadd xs ys

/-- `wᵀ M`: the weighted sum of the rows of `M`. -/
def wrows : List Int → List (List Int) → List Int
  | w :: ws, m :: ms => vadd (smul w m) (wrows ws ms)
  | _, _ => []

/-- A collected relation: the base-block row, the auxiliary-block row, and the
known right-hand side. -/
structure Relation where
  /-- Coefficients on the base ("small") columns. -/
  small : List Int
  /-- Coefficients on the auxiliary ("large prime") columns. -/
  aux : List Int
  /-- The known multiplier `a` of `R = [a] G`. -/
  rhs : Int

/-- `S_i · x + L_i · ℓ ≡ c_i (mod r)`: the relation holds at the assignment
`(x, ℓ)` of base and auxiliary logarithms. -/
def Relation.Holds (r : Int) (x l : List Int) (rel : Relation) : Prop :=
  r ∣ (dot rel.small x + dot rel.aux l - rel.rhs)

/-! ## Linearity of the inner product -/

@[simp] theorem dot_nil_left (l : List Int) : dot [] l = 0 := by
  cases l <;> rfl

@[simp] theorem dot_nil_right (v : List Int) : dot v [] = 0 := by
  cases v <;> rfl

@[simp] theorem smul_nil (c : Int) : smul c ([] : List Int) = [] := rfl

@[simp] theorem wrows_nil_left (M : List (List Int)) : wrows [] M = [] := by
  cases M <;> rfl

@[simp] theorem wrows_nil_right (w : List Int) : wrows w [] = [] := by
  cases w <;> rfl

theorem dot_smul (c : Int) : ∀ (v l : List Int), dot (smul c v) l = c * dot v l
  | [], l => by simp
  | _ :: _, [] => by simp [smul]
  | x :: xs, z :: zs => by
      show c * x * z + dot (smul c xs) zs = c * (x * z + dot xs zs)
      rw [dot_smul c xs zs]
      grind

theorem dot_vadd : ∀ (a b l : List Int), dot (vadd a b) l = dot a l + dot b l
  | [], b, l => by simp [vadd]
  | x :: xs, [], l => by simp [vadd]
  | x :: xs, y :: ys, [] => by simp
  | x :: xs, y :: ys, z :: zs => by
      show (x + y) * z + dot (vadd xs ys) zs = (x * z + dot xs zs) + (y * z + dot ys zs)
      rw [dot_vadd xs ys zs]
      grind

/-- **Associativity: `(wᵀ M) · ℓ = w · (M ℓ)`.**

This is the identity that lets the pipeline eliminate the large primes without
ever knowing their logarithms: the left-hand side is a statement about the
*columns* of the auxiliary block, which the elimination can check, and the
right-hand side is the contribution of the unknown logarithms `ℓ`, which it
cannot. -/
theorem dot_wrows :
    ∀ (w : List Int) (M : List (List Int)) (l : List Int),
      dot (wrows w M) l = dot w (M.map (fun row => dot row l))
  | [], M, l => by simp
  | _ :: _, [], l => by simp
  | w :: ws, m :: ms, l => by
      show dot (vadd (smul w m) (wrows ws ms)) l
          = w * dot m l + dot ws (ms.map (fun row => dot row l))
      rw [dot_vadd, dot_smul, dot_wrows ws ms l]

/-! ## Entries, and what it means for a combined row to vanish

A combination that kills the auxiliary block produces a row of **zeros**, not
the empty list, so the vanishing hypothesis of the elimination theorems is
stated entrywise. (Writing it as `= []` would be a strictly stronger and wrong
hypothesis: `wrows [1,1,-1] [[1,1],[1,2],[2,3]]` is `[0,0]`, never `[]`.) -/

/-- The `i`-th entry of a list of integers, or `0` past its end. -/
def entry : List Int → Nat → Int
  | [], _ => 0
  | x :: _, 0 => x
  | _ :: xs, (n + 1) => entry xs n

@[simp] theorem entry_nil (i : Nat) : entry [] i = 0 := by cases i <;> rfl

/-- A vector all of whose entries are zero. True of `[]` and of `[0, 0]` alike. -/
def IsZeroVec (v : List Int) : Prop := ∀ i, entry v i = 0

theorem isZeroVec_nil : IsZeroVec [] := fun i => by simp

theorem entry_smul (c : Int) : ∀ (v : List Int) (i : Nat),
    entry (smul c v) i = c * entry v i
  | [], i => by simp
  | _ :: _, 0 => rfl
  | _ :: xs, (n + 1) => entry_smul c xs n

theorem entry_vadd : ∀ (a b : List Int) (i : Nat),
    entry (vadd a b) i = entry a i + entry b i
  | [], _, i => by simp [vadd]
  | _ :: _, [], i => by simp [vadd]
  | _ :: _, _ :: _, 0 => rfl
  | _ :: as, _ :: bs, (n + 1) => entry_vadd as bs n

/-- A vector whose entries all vanish contributes nothing to any inner
product. This is what makes the entrywise hypothesis usable. -/
theorem dot_eq_zero_of_isZeroVec : ∀ (v l : List Int), IsZeroVec v → dot v l = 0
  | [], l, _ => by simp
  | _ :: _, [], _ => by simp
  | x :: xs, z :: zs, h => by
      have hx : x = 0 := h 0
      have htail : IsZeroVec xs := fun i => h (i + 1)
      show x * z + dot xs zs = 0
      rw [dot_eq_zero_of_isZeroVec xs zs htail, hx]
      grind

/-- A weight vector that annihilates the auxiliary block columnwise annihilates
the auxiliary contribution at **every** assignment of the auxiliary
logarithms. -/
theorem aux_contribution_vanishes
    (w : List Int) (L : List (List Int)) (l : List Int)
    (hcols : IsZeroVec (wrows w L)) :
    dot w (L.map (fun row => dot row l)) = 0 := by
  rw [← dot_wrows]
  exact dot_eq_zero_of_isZeroVec _ l hcols

/-- `r ∣ a → r ∣ c * a`, proved from the witness so the file needs no library. -/
theorem dvd_scale {r a : Int} (c : Int) (h : r ∣ a) : r ∣ c * a := by
  obtain ⟨k, hk⟩ := h
  exact ⟨c * k, by grind⟩

/-! ## The elimination identities -/

/-- **Single large prime.** Two partial relations sharing one large prime, with
coefficients `c₁` and `c₂` on it, combine by `c₂ · (row 1) - c₁ · (row 2)` into
a relation in which that large prime no longer appears -- whatever its unknown
logarithm `t` was.

`s₁, s₂` stand for the base-block contributions `S_i · x`, which the identity
does not need to unfold. -/
theorem single_large_prime_elimination
    (r s₁ s₂ c₁ c₂ t v₁ v₂ : Int)
    (h₁ : r ∣ (s₁ + c₁ * t - v₁))
    (h₂ : r ∣ (s₂ + c₂ * t - v₂)) :
    r ∣ (c₂ * s₁ - c₁ * s₂ - (c₂ * v₁ - c₁ * v₂)) := by
  have h : r ∣ (c₂ * (s₁ + c₁ * t - v₁) - c₁ * (s₂ + c₂ * t - v₂)) :=
    Int.dvd_sub (dvd_scale c₂ h₁) (dvd_scale c₁ h₂)
  have e : c₂ * (s₁ + c₁ * t - v₁) - c₁ * (s₂ + c₂ * t - v₂)
      = c₂ * s₁ - c₁ * s₂ - (c₂ * v₁ - c₁ * v₂) := by grind
  rwa [e] at h

/-- The weighted combination of a list of relations satisfies the weighted
combination of their congruences. Stated with the auxiliary block still
present; `large_prime_cycle_elimination` then discharges it. -/
theorem weighted_combination_holds (r : Int) (x l : List Int) :
    ∀ (w : List Int) (rels : List Relation),
      (∀ rel ∈ rels, rel.Holds r x l) →
      r ∣ (dot (wrows w (rels.map Relation.small)) x
            + dot (wrows w (rels.map Relation.aux)) l
            - dot w (rels.map Relation.rhs))
  | [], rels, _ => by simp
  | _ :: _, [], _ => by simp
  | w :: ws, rel :: rels, hall => by
      have hrel : r ∣ (dot rel.small x + dot rel.aux l - rel.rhs) :=
        hall rel (by simp)
      have hrest : r ∣ (dot (wrows ws (rels.map Relation.small)) x
            + dot (wrows ws (rels.map Relation.aux)) l
            - dot ws (rels.map Relation.rhs)) :=
        weighted_combination_holds r x l ws rels
          (fun s hs => hall s (by simp [hs]))
      have hsum : r ∣ (w * (dot rel.small x + dot rel.aux l - rel.rhs)
            + (dot (wrows ws (rels.map Relation.small)) x
              + dot (wrows ws (rels.map Relation.aux)) l
              - dot ws (rels.map Relation.rhs))) :=
        Int.dvd_add (dvd_scale w hrel) hrest
      show r ∣ (dot (vadd (smul w rel.small) (wrows ws (rels.map Relation.small))) x
            + dot (vadd (smul w rel.aux) (wrows ws (rels.map Relation.aux))) l
            - (w * rel.rhs + dot ws (rels.map Relation.rhs)))
      rw [dot_vadd, dot_smul, dot_vadd, dot_smul]
      have e : w * (dot rel.small x + dot rel.aux l - rel.rhs)
            + (dot (wrows ws (rels.map Relation.small)) x
              + dot (wrows ws (rels.map Relation.aux)) l
              - dot ws (rels.map Relation.rhs))
          = (w * dot rel.small x + dot (wrows ws (rels.map Relation.small)) x)
            + (w * dot rel.aux l + dot (wrows ws (rels.map Relation.aux)) l)
            - (w * rel.rhs + dot ws (rels.map Relation.rhs)) := by grind
      rwa [e] at hsum

/-- **The general elimination, the theorem the lead rests on.**

Let `rels` be partial relations that each hold at the (unknown) assignment
`(x, ℓ)`, and let `w` be weights that annihilate the auxiliary block
*columnwise* (`wrows w (map aux rels) = []`). Then the combined row is a
relation in the base columns alone, valid modulo `r`, and its validity does not
depend on `ℓ` at all.

A cycle in the large-prime graph supplies such a `w`; so does any left-kernel
vector the elimination discovers. The proof never mentions cycles, which is why
the harness needs no cycle finder: pivoting the auxiliary columns out first
produces exactly these combinations. -/
theorem large_prime_cycle_elimination
    (r : Int) (x l : List Int) (w : List Int) (rels : List Relation)
    (hall : ∀ rel ∈ rels, rel.Holds r x l)
    (hcols : IsZeroVec (wrows w (rels.map Relation.aux))) :
    r ∣ (dot (wrows w (rels.map Relation.small)) x - dot w (rels.map Relation.rhs)) := by
  have h := weighted_combination_holds r x l w rels hall
  rw [dot_eq_zero_of_isZeroVec _ l hcols] at h
  simpa using h

/-- Soundness of the merge is independent of the auxiliary logarithms: the same
`w` discharges every assignment `ℓ'`, not only the true one. This is the
statement that the harness may eliminate a large prime it will never learn. -/
theorem elimination_independent_of_aux_logs
    (r : Int) (x : List Int) (w : List Int) (rels : List Relation)
    (hcols : IsZeroVec (wrows w (rels.map Relation.aux)))
    (l l' : List Int)
    (hall : ∀ rel ∈ rels, rel.Holds r x l)
    (_hall' : ∀ rel ∈ rels, rel.Holds r x l') :
    r ∣ (dot (wrows w (rels.map Relation.small)) x - dot w (rels.map Relation.rhs))
    ∧ dot w ((rels.map Relation.aux).map (fun row => dot row l))
        = dot w ((rels.map Relation.aux).map (fun row => dot row l')) := by
  refine ⟨large_prime_cycle_elimination r x l w rels hall hcols, ?_⟩
  rw [aux_contribution_vanishes w (rels.map Relation.aux) l hcols,
    aux_contribution_vanishes w (rels.map Relation.aux) l' hcols]

/-! ## Fill: a merge creates no new support -/

/-- **The merged row creates no support out of nothing.**

If every source row is zero at base column `i`, the weighted combination is
zero there too. So the fill a merge produces is contained in the union of the
supports of its sources, and the fill growth the report measures is exactly the
growth of that union -- never an artefact of the elimination inventing
columns. -/
theorem merged_row_support_subset (i : Nat) :
    ∀ (w : List Int) (M : List (List Int)),
      (∀ row ∈ M, entry row i = 0) → entry (wrows w M) i = 0
  | [], M, _ => by simp
  | _ :: _, [], _ => by simp
  | w :: ws, m :: ms, h => by
      show entry (vadd (smul w m) (wrows ws ms)) i = 0
      rw [entry_vadd, entry_smul, h m (by simp),
        merged_row_support_subset i ws ms (fun row hr => h row (by simp [hr]))]
      simp

/-! ## Worked sanity checks, closed by computation -/

/-- Two partials sharing one large prime: `3t + x₁ ≡ 10` and `5t + x₂ ≡ 20`
modulo `101` give `5x₁ - 3x₂ ≡ 5·10 - 3·20 = -10`. This is the exact numeric
case the Rust unit test
`la::tests::a_single_shared_large_prime_merges_into_a_base_row` asserts. -/
example (x₁ x₂ t : Int)
    (h₁ : (101 : Int) ∣ (x₁ + 3 * t - 10))
    (h₂ : (101 : Int) ∣ (x₂ + 5 * t - 20)) :
    (101 : Int) ∣ (5 * x₁ - 3 * x₂ - (5 * 10 - 3 * 20)) :=
  single_large_prime_elimination 101 x₁ x₂ 3 5 t 10 20 h₁ h₂

/-- A three-row cycle over two auxiliary columns: the weights `(1, 1, -1)`
annihilate both columns of the auxiliary rows `[1,1], [1,2], [2,3]`, which is
the configuration of the Rust unit test
`la::tests::a_three_cycle_of_double_large_prime_rows_reaches_the_base`.
Checked by the kernel (`decide`); this file uses no `native_decide` anywhere,
so no reported theorem depends on compiled evaluation. -/
example : wrows [1, 1, -1] [[1, 1], [1, 2], [2, 3]] = [0, 0] := by decide

/-- The vanishing hypothesis of `large_prime_cycle_elimination` holds for that
configuration, so the combined row really is a base-block relation valid
modulo `r`, whatever the two large primes' logarithms were. -/
example (r : Int) (x l s0 s1 s2 : List Int) (c0 c1 c2 : Int)
    (rels : List Relation)
    (hrels : rels = [Relation.mk s0 [1, 1] c0, Relation.mk s1 [1, 2] c1,
                     Relation.mk s2 [2, 3] c2])
    (hall : ∀ rel ∈ rels, rel.Holds r x l) :
    r ∣ (dot (wrows [1, 1, -1] (rels.map Relation.small)) x
          - dot [1, 1, -1] (rels.map Relation.rhs)) := by
  refine large_prime_cycle_elimination r x l [1, 1, -1] rels hall ?_
  subst hrels
  have hz : wrows [1, 1, -1] [[1, 1], [1, 2], [2, 3]] = [0, 0] := by decide
  intro i
  show entry (wrows [1, 1, -1] [[1, 1], [1, 2], [2, 3]]) i = 0
  rw [hz]
  match i with
  | 0 => rfl
  | 1 => rfl
  | (_ + 2) => simp [entry]

/-! ## Axiom audit

Every reported theorem of this file is printed with its axiom dependencies
below; the receipt `lean-receipt.json` records the output. No `sorry`, no
`admit`, no `sorryAx`, no custom axiom encoding any research claim, no kernel
bypass and no `native_decide`. -/

#print axioms dot_smul
#print axioms dot_vadd
#print axioms dot_wrows
#print axioms dot_eq_zero_of_isZeroVec
#print axioms aux_contribution_vanishes
#print axioms dvd_scale
#print axioms single_large_prime_elimination
#print axioms weighted_combination_holds
#print axioms large_prime_cycle_elimination
#print axioms elimination_independent_of_aux_logs
#print axioms entry_smul
#print axioms entry_vadd
#print axioms merged_row_support_subset

end LargePrimeResidual
