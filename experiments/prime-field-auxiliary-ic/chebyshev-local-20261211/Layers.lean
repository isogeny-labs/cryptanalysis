import Sparse

/-! The sixteen square-free coefficients of a polynomial, grouped by degree. -/
noncomputable section
namespace ChebyshevLocal
open MvPolynomial DualNumber TrivSqZeroExt
variable {K : Type*} [Field K]
abbrev Four (K : Type*) := Idx → K
abbrev Six (K : Type*) := Fin 6 → K
abbrev Layers (K : Type*) := K × Four K × Six K × Four K × K

/-- Pairs in lexicographic order. Cubics are indexed by the missing variable. -/
def layers : Box4 K →ₗ[K] Layers K where
  toFun w := (w.fst.fst.fst.fst,
    ![w.snd.fst.fst.fst, w.fst.snd.fst.fst, w.fst.fst.snd.fst, w.fst.fst.fst.snd],
    ![w.snd.snd.fst.fst, w.snd.fst.snd.fst, w.snd.fst.fst.snd,
      w.fst.snd.snd.fst, w.fst.snd.fst.snd, w.fst.fst.snd.snd],
    ![w.fst.snd.snd.snd, w.snd.fst.snd.snd, w.snd.snd.fst.snd, w.snd.snd.snd.fst],
    w.snd.snd.snd.snd)
  map_add' x y := by
    refine Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ rfl))) <;>
      funext i <;> fin_cases i <;> rfl
  map_smul' a x := by
    refine Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ rfl))) <;>
      funext i <;> fin_cases i <;> rfl

theorem box_dim (K : Type*) [Field K] : Module.finrank K (Box4 K) = 16 := by
  rw [dual_dim K (Cube K), cube_dim]

theorem layers_inj : Function.Injective (layers (K := K)) := by
  intro w x h
  have h0 := congrArg Prod.fst h
  have h1 := congrArg (fun z => z.2.1) h
  have h2 := congrArg (fun z => z.2.2.1) h
  have h3 := congrArg (fun z => z.2.2.2.1) h
  have h4 := congrArg (fun z => z.2.2.2.2) h
  apply TrivSqZeroExt.ext <;> apply TrivSqZeroExt.ext <;>
    apply TrivSqZeroExt.ext <;> apply TrivSqZeroExt.ext
  · exact h0
  · exact congrFun h1 3
  · exact congrFun h1 2
  · exact congrFun h2 5
  · exact congrFun h1 1
  · exact congrFun h2 4
  · exact congrFun h2 3
  · exact congrFun h3 0
  · exact congrFun h1 0
  · exact congrFun h2 2
  · exact congrFun h2 1
  · exact congrFun h3 1
  · exact congrFun h2 0
  · exact congrFun h3 2
  · exact congrFun h3 3
  · exact h4

theorem layers_surj : Function.Surjective (layers (K := K)) := by
  apply (LinearMap.injective_iff_surjective_of_finrank_eq_finrank _).mp layers_inj
  rw [box_dim]
  simp [Layers, Four, Six, Idx, Module.finrank_prod, Module.finrank_fintype_fun_eq_card]

def middle (q : Six K) : Four K →ₗ[K] Four K where
  toFun b := ![q 5*b 1 + q 4*b 2 + q 3*b 3, q 5*b 0 + q 2*b 2 + q 1*b 3,
    q 4*b 0 + q 2*b 1 + q 0*b 3, q 3*b 0 + q 1*b 1 + q 0*b 2]
  map_add' x y := by
    funext i
    fin_cases i <;> simp <;> ring
  map_smul' a x := by
    funext i
    fin_cases i <;> simp <;> ring

def lastTerm (q : Six K) (c : Four K) (d a : K) (b : Four K) (r : Six K) :=
  d*a + (c 0*b 0 + c 1*b 1 + c 2*b 2 + c 3*b 3) +
    (q 0*r 5 + q 1*r 4 + q 2*r 3 + q 3*r 2 + q 4*r 1 + q 5*r 0)

set_option synthInstance.maxHeartbeats 160000 in
set_option maxHeartbeats 1400000 in
theorem product_layers (w x : Box4 K) (q : Six K) (c : Four K) (d : K)
    (h : layers w = (0,0,q,c,d)) :
    let v := layers x
    layers (LinearMap.mulLeft K w x) = (0,0,v.1 • q, v.1 • c + middle q v.2.1,
      lastTerm q c d v.1 v.2.1 v.2.2.1) := by
  have h0 : w.fst.fst.fst.fst = 0 := congrArg Prod.fst h
  have h1 : w.snd.fst.fst.fst = 0 := congrArg (fun z => z.2.1 0) h
  have h2 : w.fst.snd.fst.fst = 0 := congrArg (fun z => z.2.1 1) h
  have h3 : w.fst.fst.snd.fst = 0 := congrArg (fun z => z.2.1 2) h
  have h4 : w.fst.fst.fst.snd = 0 := congrArg (fun z => z.2.1 3) h
  have hq : (layers w).2.2.1 = q := congrArg (fun z => z.2.2.1) h
  have hc : (layers w).2.2.2.1 = c := congrArg (fun z => z.2.2.2.1) h
  have hd : (layers w).2.2.2.2 = d := congrArg (fun z => z.2.2.2.2) h
  subst q c d
  refine Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ ?_)))
  all_goals try funext i; fin_cases i
  all_goals simp [LinearMap.mulLeft_apply, layers, middle, lastTerm, fst_mul, h0, h1, h2, h3, h4]
  all_goals ring


/-- Read one square-free exponent, in outer-to-inner dual variable order. -/
def pick {A : Type*} (b : Bool) (x : A[ε]) : A := if b then x.snd else x.fst

theorem pick_zero {A : Type*} [Zero A] (b : Bool) : pick b (0 : A[ε]) = 0 := by
  cases b <;> rfl

theorem pick_add {A : Type*} [Add A] (b : Bool) (x y : A[ε]) :
    pick b (x+y) = pick b x + pick b y := by cases b <;> rfl

theorem pick_mul_inl {A : Type*} [CommRing A] (b : Bool) (x : A[ε]) (y : A) :
    pick b (x * inl y) = pick b x * y := by
  cases b <;> simp [pick]

theorem pick_eps {A : Type*} [CommRing A] (x : A[ε]) :
    pick true (x * ε) = pick false x ∧ pick false (x * ε) = 0 := by
  simp [pick]

def bits (a b c d : Bool) : Idx →₀ ℕ :=
  Finsupp.equivFunOnFinite.symm ![a.toNat,b.toNat,c.toNat,d.toNat]

theorem bits_zero (a b c d : Bool) :
    bits a b c d = 0 ↔ a = false ∧ b = false ∧ c = false ∧ d = false := by
  constructor
  · intro h
    have h0 := DFunLike.congr_fun h 0
    have h1 := DFunLike.congr_fun h 1
    have h2 := DFunLike.congr_fun h 2
    have h3 := DFunLike.congr_fun h 3
    simp [bits] at h0 h1 h2 h3
    exact ⟨h0,h1,h2,h3⟩
  · rintro ⟨rfl,rfl,rfl,rfl⟩
    ext i
    fin_cases i <;> simp [bits]

set_option synthInstance.maxHeartbeats 160000 in
set_option maxHeartbeats 1200000 in
theorem squarefree_coeff (p : Pol K) (a b c d : Bool) :
    pick d (pick c (pick b (pick a (ev K (Equiv.refl Idx) p)))) =
      p.coeff (bits a b c d) := by
  induction p using MvPolynomial.induction_on generalizing a b c d with
  | C x =>
    rw [ev, aeval_C, coeff_C]
    simp only [eq_comm (a := (0 : Idx →₀ ℕ)), bits_zero]
    cases a <;> cases b <;> cases c <;> cases d <;> simp [pick, dual_snd, dual_fst]
  | add p q hp hq =>
    rw [map_add, pick_add, pick_add, pick_add, pick_add, hp,hq]
    simp
  | mul_X p i hp =>
    have he : ev K (Equiv.refl Idx) (X i) = atom K i := ev_atom (Equiv.refl Idx) i
    rw [map_mul, he]
    fin_cases i
    · cases a
      · simp [atom, pick_eps, pick_zero, coeff_mul_X', bits]
      · have h : bits true b c d = bits false b c d + Finsupp.single 0 1 := by
          ext j
          fin_cases j <;> simp [bits]
        rw [h]
        refine Eq.trans ?_ (coeff_mul_X (bits false b c d) 0 p).symm
        simpa [atom, pick_mul_inl, pick_eps] using hp false b c d
    · cases b
      · simp [atom, pick_mul_inl, pick_eps, pick_zero, coeff_mul_X', bits]
      · have h : bits a true c d = bits a false c d + Finsupp.single 1 1 := by
          ext j
          fin_cases j <;> simp [bits]
        rw [h]
        refine Eq.trans ?_ (coeff_mul_X (bits a false c d) 1 p).symm
        simpa [atom, pick_mul_inl, pick_eps] using hp a false c d
    · cases c
      · simp [atom, pick_mul_inl, pick_eps, pick_zero, coeff_mul_X', bits]
      · have h : bits a b true d = bits a b false d + Finsupp.single 2 1 := by
          ext j
          fin_cases j <;> simp [bits]
        rw [h]
        refine Eq.trans ?_ (coeff_mul_X (bits a b false d) 2 p).symm
        simpa [atom, pick_mul_inl, pick_eps] using hp a b false d
    · cases d
      · simp [atom, pick_mul_inl, pick_eps, coeff_mul_X', bits]
      · have h : bits a b c true = bits a b c false + Finsupp.single 3 1 := by
          ext j
          fin_cases j <;> simp [bits]
        rw [h]
        refine Eq.trans ?_ (coeff_mul_X (bits a b c false) 3 p).symm
        simpa [atom, pick_mul_inl, pick_eps] using hp a b c false

def quadPart (p : Pol K) : Six K :=
  ![p.coeff (bits true true false false),
    p.coeff (bits true false true false),
    p.coeff (bits true false false true),
    p.coeff (bits false true true false),
    p.coeff (bits false true false true),
    p.coeff (bits false false true true)]

def cubicPart (p : Pol K) : Four K :=
  ![p.coeff (bits false true true true),
    p.coeff (bits true false true true),
    p.coeff (bits true true false true),
    p.coeff (bits true true true false)]

def quarticPart (p : Pol K) := p.coeff (bits true true true true)

theorem layer_coefficients (p : Pol K) (hc : constantCoeff p = 0) (hl : ∀ i, lin p i = 0) :
    layers (ev K (Equiv.refl Idx) p) = (0,0,quadPart p,cubicPart p,quarticPart p) := by
  obtain ⟨h0,h1,h2,h3,h4,_⟩ := read_slots (Equiv.refl Idx) p
  refine Prod.ext (h0.trans hc) (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ ?_)))
  · funext i
    fin_cases i
    · exact h1.trans (hl _)
    · exact h2.trans (hl _)
    · exact h3.trans (hl _)
    · exact h4.trans (hl _)
  · funext i
    fin_cases i
    · exact squarefree_coeff p true true false false
    · exact squarefree_coeff p true false true false
    · exact squarefree_coeff p true false false true
    · exact squarefree_coeff p false true true false
    · exact squarefree_coeff p false true false true
    · exact squarefree_coeff p false false true true
  · funext i
    fin_cases i
    · exact squarefree_coeff p false true true true
    · exact squarefree_coeff p true false true true
    · exact squarefree_coeff p true true false true
    · exact squarefree_coeff p true true true false
  · exact squarefree_coeff p true true true true

#print axioms box_dim
#print axioms layers_inj
#print axioms layers_surj
#print axioms product_layers
#print axioms pick_zero
#print axioms pick_add
#print axioms pick_mul_inl
#print axioms pick_eps
#print axioms bits_zero
#print axioms squarefree_coeff
#print axioms layer_coefficients

end ChebyshevLocal
