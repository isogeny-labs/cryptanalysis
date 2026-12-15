/-
  LpResidual: the two lemmas the lead's L9 protocol names as deliverables.

  Lean 4 core only (toolchain `leanprover/lean4:v4.35.0`); no Mathlib, no `lake
  require`. Axioms are audited at the end of the file and recorded in
  `lean-receipt.json`.

  1. The union-find cycle lemma, in the form the harvester needs. A spanning
     forest of a graph on `n` vertices with `c` components has exactly `n - c`
     edges, so the first `n - c` edges accepted by union-find build the forest
     and *every later edge closes a cycle*. That is the statement the relation
     collector relies on: a cycle of the large-prime graph is exactly a set of
     partial relations whose large primes cancel, so counting cycle-closing
     edges counts the full relations the partials can yield.

     It is proved here as an invariant of the incremental process the
     implementation actually runs (`unionfind.rs`), which is the form needed:
     `treeEdges + components = n` after any sequence of merges and
     cycle-closures, hence `treeEdges = n - components` and
     `cycleEdges = edges - (n - components)`.

  2. The row weights of the arms. A 1LP relation has weight 3 in the formal sum
     and a 2LP (m4) relation has weight 4 -- *provided* its legs are pairwise
     distinct columns with nonzero coefficients. The hypothesis is not
     cosmetic: `lp_degenerate_legs_cancel` below exhibits a two-leg formal sum
     of weight 0, which is why the harness collapses repeated columns before
     measuring a weight at all.

  Neither lemma is an ECDLP claim, a measurement or a speed claim.
-/

namespace LpResidual

/-! ## 1. The union-find forest/edge-count identity -/

/-- The state of an incremental spanning-forest computation: how many vertices
the graph has, how many components are still disjoint, how many edges have been
accepted into the forest, and how many have closed a cycle. -/
structure Forest where
  /-- Number of vertices. Never changes. -/
  verts : Nat
  /-- Number of disjoint components. -/
  components : Nat
  /-- Edges accepted into the spanning forest. -/
  treeEdges : Nat
  /-- Edges whose endpoints were already connected. -/
  cycleEdges : Nat
deriving Repr, DecidableEq

/-- `n` isolated vertices: `n` components, no edges. -/
def Forest.init (n : Nat) : Forest :=
  { verts := n, components := n, treeEdges := 0, cycleEdges := 0 }

/-- What one edge did. -/
inductive Step where
  /-- Its endpoints were in different components. -/
  | merge
  /-- Its endpoints were already connected. -/
  | cycle
deriving Repr, DecidableEq

/-- Process one edge. A merge is only possible while some component is left to
merge, which mirrors `UnionFind::add_edge`: it can only join two *distinct*
representatives. -/
def Forest.step (f : Forest) : Step → Forest
  | .merge =>
      if 0 < f.components then
        { f with components := f.components - 1, treeEdges := f.treeEdges + 1 }
      else f
  | .cycle => { f with cycleEdges := f.cycleEdges + 1 }

/-- Process a list of edges, oldest first. -/
def Forest.run (f : Forest) : List Step → Forest
  | [] => f
  | s :: ss => (f.step s).run ss

/-- Total edges processed. -/
def Forest.edges (f : Forest) : Nat := f.treeEdges + f.cycleEdges

/-- The invariant: forest edges plus live components is the vertex count. -/
def Forest.Wf (f : Forest) : Prop := f.treeEdges + f.components = f.verts

theorem wf_init (n : Nat) : (Forest.init n).Wf := by
  simp [Forest.Wf, Forest.init]

theorem wf_step (f : Forest) (s : Step) (h : f.Wf) : (f.step s).Wf := by
  unfold Forest.Wf at h ⊢
  cases s with
  | merge =>
      by_cases hc : 0 < f.components
      · rw [Forest.step, ite_eq_left_of_eq_true _ _ (by simpa using hc)]
        show f.treeEdges + 1 + (f.components - 1) = f.verts
        omega
      · rw [Forest.step, ite_eq_right_of_eq_false _ _ (by simpa using hc)]
        exact h
  | cycle =>
      rw [Forest.step]
      exact h

theorem wf_run (f : Forest) : ∀ (ss : List Step), f.Wf → (f.run ss).Wf
  | [], h => h
  | s :: ss, h => wf_run (f.step s) ss (wf_step f s h)

/-- The vertex count never changes. -/
theorem verts_step (f : Forest) (s : Step) : (f.step s).verts = f.verts := by
  cases s with
  | merge =>
      by_cases hc : 0 < f.components <;> simp [Forest.step, hc]
  | cycle => simp [Forest.step]

theorem verts_run (f : Forest) : ∀ ss : List Step, (f.run ss).verts = f.verts
  | [] => rfl
  | s :: ss => by
      rw [Forest.run, verts_run (f.step s) ss, verts_step]

/-- **The forest/edge-count identity.** After any sequence of edges, the forest
holds exactly `n - c` edges, where `n` is the vertex count and `c` the number of
components that survive. -/
theorem spanning_forest_edge_count (n : Nat) (ss : List Step) :
    ((Forest.init n).run ss).treeEdges = n - ((Forest.init n).run ss).components := by
  have h := wf_run (Forest.init n) ss (wf_init n)
  have hv : ((Forest.init n).run ss).verts = n := by
    rw [verts_run]; rfl
  unfold Forest.Wf at h
  rw [hv] at h
  omega

/-- The same identity in additive form, which is the one the implementation
asserts: no subtraction, so it cannot be read off a truncated `Nat`. -/
theorem spanning_forest_edge_count_add (n : Nat) (ss : List Step) :
    ((Forest.init n).run ss).treeEdges + ((Forest.init n).run ss).components = n := by
  have h := wf_run (Forest.init n) ss (wf_init n)
  have hv : ((Forest.init n).run ss).verts = n := by
    rw [verts_run]; rfl
  unfold Forest.Wf at h
  rw [hv] at h
  exact h

/-- **Every edge beyond the forest closes a cycle.** The cycle-closing count is
the total edge count minus `n - c`; so once `n - c` edges have been accepted,
each further edge yields a cycle, and a cycle of the large-prime graph is
exactly a combination of partial relations whose large primes cancel. -/
theorem cycle_edges_are_the_surplus (n : Nat) (ss : List Step) :
    ((Forest.init n).run ss).cycleEdges
      = ((Forest.init n).run ss).edges - (n - ((Forest.init n).run ss).components) := by
  have h := spanning_forest_edge_count n ss
  unfold Forest.edges
  omega

/-- A graph that ends connected (`c = 1`) used exactly `n - 1` forest edges, the
familiar spanning-tree count. -/
theorem connected_uses_n_minus_one (n : Nat) (ss : List Step)
    (hc : ((Forest.init n).run ss).components = 1) :
    ((Forest.init n).run ss).treeEdges + 1 = n := by
  have h := spanning_forest_edge_count_add n ss
  omega

/-- A worked instance, closed by the kernel: five vertices, four merges and
three further edges. Four forest edges, one component, three cycles. -/
example :
    (Forest.init 5).run [.merge, .merge, .merge, .merge, .cycle, .cycle, .cycle]
      = { verts := 5, components := 1, treeEdges := 4, cycleEdges := 3 } := by
  decide

/-! ## 2. Row weight of a partial relation

A relation is a formal sum of legs, each a `(column, coefficient)` pair. The
coefficient of a column is the sum of the legs that land on it, and the weight
is the number of columns where that sum is nonzero -- exactly what
`Harvested::to_row` computes before the row enters the linear algebra. -/

/-- The coefficient of column `c` in a formal sum: legs on `c` are added up. -/
def coeff (es : List (Nat × Int)) (c : Nat) : Int :=
  (es.filter (fun e => e.1 == c)).foldl (fun acc e => acc + e.2) 0

/-- The weight of a formal sum, measured over the columns `cols`: how many of
them carry a nonzero coefficient. -/
def rowWeightOn (es : List (Nat × Int)) (cols : List Nat) : Nat :=
  (cols.filter (fun c => coeff es c != 0)).length

/-- Column labels of a formal sum. -/
def keys (es : List (Nat × Int)) : List Nat := es.map Prod.fst

/-- A column touched by exactly one leg carries that leg's coefficient. -/
theorem coeff_single (c : Nat) (v : Int) : coeff [(c, v)] c = v := by
  simp [coeff]

/-- **A 1LP relation has weight 3**: two base legs and one large prime, on
pairwise distinct columns with nonzero coefficients. This is the row the
`1lp-m3` arm emits. -/
theorem oneLp_row_weight_eq_three
    (b1 b2 q : Nat) (c1 c2 cq : Int)
    (h12 : b1 ≠ b2) (h1q : b1 ≠ q) (h2q : b2 ≠ q)
    (z1 : c1 ≠ 0) (z2 : c2 ≠ 0) (zq : cq ≠ 0) :
    rowWeightOn [(b1, c1), (b2, c2), (q, cq)] [b1, b2, q] = 3 := by
  have e12 : (b2 == b1) = false := by simp [h12.symm]
  have e1q : (q == b1) = false := by simp [h1q.symm]
  have e21 : (b1 == b2) = false := by simp [h12]
  have e2q : (q == b2) = false := by simp [h2q.symm]
  have eq1 : (b1 == q) = false := by simp [h1q]
  have eq2 : (b2 == q) = false := by simp [h2q]
  simp [rowWeightOn, coeff, e12, e1q, e21, e2q, eq1, eq2, z1, z2, zq]

/-- **A 2LP (m4) relation has weight 4**: two base legs and two large primes, on
pairwise distinct columns with nonzero coefficients. This is the row the
`2lp-m4` arm emits. -/
theorem twoLp_row_weight_eq_four
    (b1 b2 q1 q2 : Nat) (c1 c2 d1 d2 : Int)
    (h12 : b1 ≠ b2) (h1q1 : b1 ≠ q1) (h1q2 : b1 ≠ q2)
    (h2q1 : b2 ≠ q1) (h2q2 : b2 ≠ q2) (hq : q1 ≠ q2)
    (z1 : c1 ≠ 0) (z2 : c2 ≠ 0) (w1 : d1 ≠ 0) (w2 : d2 ≠ 0) :
    rowWeightOn [(b1, c1), (b2, c2), (q1, d1), (q2, d2)] [b1, b2, q1, q2] = 4 := by
  have a12 : (b2 == b1) = false := by simp [h12.symm]
  have a13 : (q1 == b1) = false := by simp [h1q1.symm]
  have a14 : (q2 == b1) = false := by simp [h1q2.symm]
  have a21 : (b1 == b2) = false := by simp [h12]
  have a23 : (q1 == b2) = false := by simp [h2q1.symm]
  have a24 : (q2 == b2) = false := by simp [h2q2.symm]
  have a31 : (b1 == q1) = false := by simp [h1q1]
  have a32 : (b2 == q1) = false := by simp [h2q1]
  have a34 : (q2 == q1) = false := by simp [hq.symm]
  have a41 : (b1 == q2) = false := by simp [h1q2]
  have a42 : (b2 == q2) = false := by simp [h2q2]
  have a43 : (q1 == q2) = false := by simp [hq]
  simp [rowWeightOn, coeff, a12, a13, a14, a21, a23, a24, a31, a32, a34, a41,
    a42, a43, z1, z2, w1, w2]

/-- **The distinctness hypothesis is necessary.** Two legs on one column with
opposite coefficients contribute weight 0, not 2. That is why the harvester adds
up repeated columns before a weight is measured at all, and it is the exact
scope of the two theorems above: they describe a relation whose legs land on
distinct abscissae, which is the generic case and not a guaranteed one. The gap
this leaves open is recorded in `REPORT.md`: the formal statements do not prove
that a harvested row's legs *are* distinct, only what its weight is when they
are. -/
theorem lp_degenerate_legs_cancel (c : Nat) (v : Int) :
    rowWeightOn [(c, v), (c, -v)] [c] = 0 := by
  have hz : v + -v = 0 := by omega
  simp [rowWeightOn, coeff, hz]

/-- A 1LP row really is lighter than a 2LP (m4) row, which is the fill statement
the report reads: admitting a second large prime costs one more nonzero in every
row it produces. -/
theorem oneLp_lighter_than_twoLp
    (b1 b2 q1 q2 : Nat) (c1 c2 d1 d2 : Int)
    (h12 : b1 ≠ b2) (h1q1 : b1 ≠ q1) (h1q2 : b1 ≠ q2)
    (h2q1 : b2 ≠ q1) (h2q2 : b2 ≠ q2) (hq : q1 ≠ q2)
    (z1 : c1 ≠ 0) (z2 : c2 ≠ 0) (w1 : d1 ≠ 0) (w2 : d2 ≠ 0) :
    rowWeightOn [(b1, c1), (b2, c2), (q1, d1)] [b1, b2, q1] + 1
      = rowWeightOn [(b1, c1), (b2, c2), (q1, d1), (q2, d2)] [b1, b2, q1, q2] := by
  rw [oneLp_row_weight_eq_three b1 b2 q1 c1 c2 d1 h12 h1q1 h2q1 z1 z2 w1,
    twoLp_row_weight_eq_four b1 b2 q1 q2 c1 c2 d1 d2 h12 h1q1 h1q2 h2q1 h2q2 hq
      z1 z2 w1 w2]

/-! ## Axiom audit

No `sorry`, no `admit`, no `sorryAx`, no custom axiom encoding any research
claim, no kernel bypass, no `native_decide`. -/

#print axioms wf_init
#print axioms wf_step
#print axioms wf_run
#print axioms verts_step
#print axioms verts_run
#print axioms spanning_forest_edge_count
#print axioms spanning_forest_edge_count_add
#print axioms cycle_edges_are_the_surplus
#print axioms connected_uses_n_minus_one
#print axioms coeff_single
#print axioms oneLp_row_weight_eq_three
#print axioms twoLp_row_weight_eq_four
#print axioms lp_degenerate_legs_cancel
#print axioms oneLp_lighter_than_twoLp

end LpResidual
