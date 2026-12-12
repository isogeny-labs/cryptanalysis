import Sharpness
import Mathlib.Algebra.DualNumber

/-!
A model of the local quotient by iterated dual numbers. An invertible
coefficient of the outer dual variable reduces the dimension problem to
the kernel of multiplication by a square in the inner algebra.
-/
noncomputable section
namespace ChebyshevLocal
open MvPolynomial DualNumber TrivSqZeroExt
variable {K : Type*} [Field K]
abbrev Cube (K : Type*) := K[ε][ε][ε]
abbrev Box4 (K : Type*) := (Cube K)[ε]

scoped instance (priority := high) dualComm (A : Type*) [CommRing A] : CommRing A[ε] := inferInstance
scoped instance (priority := high) dualAlg (A : Type*) [CommRing A] [Algebra K A] :
    Algebra K A[ε] := inferInstance

section Dual
variable {A B : Type*} [CommRing A] [CommRing B] [Algebra K A] [Algebra K B]

def parts (K A : Type*) [Field K] [CommRing A] [Algebra K A] :
    A[ε] ≃ₗ[K] A × A where
  toFun x := (x.fst,x.snd)
  invFun x := inl x.1 + inr x.2
  left_inv := inl_fst_add_inr_snd_eq
  right_inv x := by simp
  map_add' _ _ := rfl
  map_smul' _ _ := rfl

scoped instance dualFinite [Module.Finite K A] : Module.Finite K A[ε] :=
  Module.Finite.of_surjective (parts K A).symm.toLinearMap (parts K A).symm.surjective

theorem dual_dim (K A : Type*) [Field K] [CommRing A] [Algebra K A] [Module.Finite K A] :
    Module.finrank K A[ε] = Module.finrank K A + Module.finrank K A := by
  rw [(parts K A).finrank_eq, Module.finrank_prod]

def extendDual (f : A →ₐ[K] B) (z : B) (hz : z ^ 2 = 0) : A[ε] →ₐ[K] B :=
  DualNumber.lift ⟨(f,z), by simpa only [sq] using hz, fun _ => Commute.all _ _⟩

@[simp] theorem ext_in (f : A →ₐ[K] B) (z : B) (hz : z ^ 2 = 0) (a : A) :
    extendDual f z hz (inl a) = f a := DualNumber.lift_apply_inl _ _

@[simp] theorem ext_eps (f : A →ₐ[K] B) (z : B) (hz : z ^ 2 = 0) :
    extendDual f z hz ε = z := DualNumber.lift_apply_eps _

theorem inl_sq (x : A) (h : x ^ 2 = 0) : (inl x : A[ε]) ^ 2 = 0 := by
  rw [sq, ← inl_mul, ← sq, h, inl_zero]

theorem inl_mul_eps (a : A) : (inl a * ε : A[ε]) = inr a := by
  exact TrivSqZeroExt.ext (by simp) (by simp)

theorem cover (S : Subalgebra K B) (F : A[ε] →ₐ[K] B) (h : F ε ∈ S)
    (h0 : ∀ x, F (inl x) ∈ S) (x : A[ε]) : F x ∈ S := by
  rw [← inl_fst_add_inr_snd_eq x, ← inl_mul_eps, map_add, map_mul]
  exact S.add_mem (h0 _) (S.mul_mem (h0 _) h)
end Dual

def atom (K : Type*) [Field K] : Idx → Box4 K :=
  ![ε, inl ε, inl (inl ε), inl (inl (inl ε))]

def ev (K : Type*) [Field K] (e : Equiv.Perm Idx) : Pol K →ₐ[K] Box4 K :=
  MvPolynomial.aeval (fun i => atom K (e.symm i))

theorem ev_atom (e : Equiv.Perm Idx) (i : Idx) :
    ev K e (X (e i)) = atom K i := by rw [ev, aeval_X, Equiv.symm_apply_apply]

theorem ev_sq (e : Equiv.Perm Idx) (i : Idx) : ev K e (X i) ^ 2 = 0 := by
  rw [ev, aeval_X]
  generalize e.symm i = j
  rw [sq]
  fin_cases j <;> simp [atom, inl_mul_inl]

theorem ev_surj (e : Equiv.Perm Idx) : Function.Surjective (ev K e) := by
  let S := (ev K e).range
  have h (i : Idx) : atom K i ∈ S := ⟨X (e i), ev_atom e i⟩
  let F := inlAlgHom K (Cube K) (Cube K)
  let G := F.comp (inlAlgHom K K[ε][ε] K[ε][ε])
  let H := G.comp (inlAlgHom K K[ε] K[ε])
  have b (x : K) : H (inl x) ∈ S := S.algebraMap_mem x
  have c := cover S H (h 3) b
  have d := cover S G (h 2) c
  have f := cover S F (h 1) d
  exact cover S (AlgHom.id K (Box4 K)) (h 0) f

theorem ev_universal {A : Type*} [CommRing A] [Algebra K A]
    (e : Equiv.Perm Idx) (f : Pol K →ₐ[K] A) (h : ∀ i, f (X i) ^ 2 = 0) :
    ∃ F : Box4 K →ₐ[K] A, ∀ p, F (ev K e p) = f p := by
  let L := extendDual (Algebra.ofId K A) _ (h (e 3))
  let M := extendDual L _ (h (e 2))
  let N := extendDual M _ (h (e 1))
  let F := extendDual N _ (h (e 0))
  have he : F.comp (ev K e) = f := by
    apply MvPolynomial.algHom_ext
    intro i
    obtain ⟨j,rfl⟩ := e.surjective i
    rw [AlgHom.comp_apply, ev_atom]
    fin_cases j <;> simp [F,N,M,L,atom]
  exact ⟨F, fun p => DFunLike.congr_fun he p⟩

abbrev mix (p : Pol K) (i j : Idx) := constantCoeff (pderiv i (pderiv j p))

theorem dual_fst {A : Type*} [CommRing A] [Algebra K A] (x : K) :
    (algebraMap K A[ε] x).fst = algebraMap K A x := rfl
theorem dual_snd {A : Type*} [CommRing A] [Algebra K A] (x : K) :
    (algebraMap K A[ε] x).snd = 0 := rfl

set_option maxHeartbeats 800000 in
theorem read_slots (e : Equiv.Perm Idx) (p : Pol K) :
    let v := ev K e p
    v.fst.fst.fst.fst = constantCoeff p ∧
    v.snd.fst.fst.fst = lin p (e 0) ∧
    v.fst.snd.fst.fst = lin p (e 1) ∧
    v.fst.fst.snd.fst = lin p (e 2) ∧
    v.fst.fst.fst.snd = lin p (e 3) ∧
    v.fst.fst.snd.snd = mix p (e 2) (e 3) := by
  induction p using MvPolynomial.induction_on with
  | C a =>
    rw [ev, aeval_C]
    simp [dual_fst, dual_snd, lin, mix]
  | add p q hp hq =>
    obtain ⟨a,b,c,d,f,h⟩ := hp
    obtain ⟨a',b',c',d',f',h'⟩ := hq
    simp only [map_add, fst_add, snd_add, a,b,c,d,f,h,a',b',c',d',f',h']
    simp [lin, mix]
  | mul_X p i hp =>
    obtain ⟨a,b,c,d,f,h⟩ := hp
    obtain ⟨j,rfl⟩ := e.surjective i
    rw [map_mul, ev_atom]
    fin_cases j <;>
      simp [atom, fst_mul, a,b,c,d,f,h, lin, mix, smul_eq_mul]

theorem ev_unit (e : Equiv.Perm Idx) (p : Pol K) (hp : constantCoeff p ≠ 0) :
    IsUnit (ev K e p) := by
  rw [isUnit_iff_isUnit_fst, isUnit_iff_isUnit_fst, isUnit_iff_isUnit_fst,
    isUnit_iff_isUnit_fst, (read_slots e p).1]
  exact hp.isUnit

section Model
variable {A L : Type*} [CommRing A] [Algebra K A] [CommRing L] [Algebra K L]

theorem divide_equation (g : Pol K) (f : Pol K →ₐ[K] A)
    (hs : ∀ i, f (X i) ^ 2 = 0)
    (p : Pol K) (hp : p ∈ equations (squares K) g) : f g ∣ f p := by
  induction hp using Submodule.span_induction with
  | mem x h =>
    rcases h with rfl | ⟨i,rfl⟩
    · exact dvd_refl _
    · rw [squares,map_pow,hs]
      exact dvd_zero _
  | zero => rw [map_zero]; exact dvd_zero _
  | add x y _ _ hx hy => rw [map_add]; exact dvd_add hx hy
  | smul a x _ hx => rw [smul_eq_mul, map_mul]; exact dvd_mul_of_dvd_right hx _

theorem mult_model [Module.Finite K A] (g : Pol K) (f : Pol K →ₐ[K] A)
    (hs : ∀ i, f (X i) ^ 2 = 0) (hu : ∀ d, constantCoeff d ≠ 0 → IsUnit (f d))
    (hf : Function.Surjective f) (q : Pol K →ₐ[K] L) (F : A →ₐ[K] L)
    (hF : ∀ p, F (f p) = q p) (hz : q g = 0)
    (hker : ∀ p, q p = 0 → ∃ d, constantCoeff d ≠ 0 ∧ d * p ∈ equations (squares K) g)
    (hfrac : ∀ z : L, ∃ p d, constantCoeff d ≠ 0 ∧ z * q d = q p) :
    Module.rank K L = ↑(Module.finrank K (LinearMap.ker (LinearMap.mulLeft K (f g)))) := by
  have hsurj : Function.Surjective F.toLinearMap := by
    intro z
    obtain ⟨p,d,hd,h⟩ := hfrac z
    obtain ⟨b,hb⟩ := (hu d hd).exists_right_inv
    refine ⟨f p * b, ?_⟩
    change F (f p * b) = z
    rw [map_mul,hF,← h,← hF,mul_assoc,← map_mul,hb,map_one,mul_one]
  have he : LinearMap.ker F.toLinearMap = LinearMap.range (LinearMap.mulLeft K (f g)) := by
    ext a
    change F a = 0 ↔ ∃ b, f g * b = a
    constructor
    · obtain ⟨p,rfl⟩ := hf a
      rw [hF]
      intro h
      obtain ⟨d,hd,hp⟩ := hker p h
      obtain ⟨b,hb⟩ := divide_equation g f hs _ hp
      rw [map_mul] at hb
      obtain ⟨c,hc⟩ := (hu d hd).exists_left_inv
      refine ⟨b*c, ?_⟩
      rw [← mul_assoc, ← hb, mul_comm _ c, ← mul_assoc, hc, one_mul]
    · rintro ⟨b,rfl⟩
      rw [map_mul,hF,hz,zero_mul]
  let _ := Module.Finite.of_surjective _ hsurj
  rw [← Module.finrank_eq_rank, ← (F.toLinearMap.quotKerEquivOfSurjective hsurj).finrank_eq, he]
  have h1 := (LinearMap.mulLeft K (f g)).finrank_range_add_finrank_ker
  have h2 := (LinearMap.range (LinearMap.mulLeft K (f g))).finrank_quotient_add_finrank
  congr 1
  omega

end Model

def locEval (g : Pol K) := IsScalarTower.toAlgHom K (Pol K) (SqQ g)

theorem local_clear (g p : Pol K) (hp : locEval g p = 0) :
    ∃ d, constantCoeff d ≠ 0 ∧ d * p ∈ equations (squares K) g := by
  change Ideal.Quotient.mk (localIdeal (squares K) g)
    (algebraMap (Pol K) (AtPoint K) p) = 0 at hp
  exact (IsLocalization.algebraMap_mem_map_algebraMap_iff (denoms K) (AtPoint K)
      (equations (squares K) g) p).mp (Ideal.Quotient.eq_zero_iff_mem.mp hp)

theorem local_fraction (g : Pol K) (z : SqQ g) :
    ∃ p d, constantCoeff d ≠ 0 ∧ z * locEval g d = locEval g p := by
  obtain ⟨w,rfl⟩ := Ideal.Quotient.mk_surjective z
  obtain ⟨⟨p,d⟩,hd⟩ := IsLocalization.surj (denoms K) w
  let q := Ideal.Quotient.mk (localIdeal (squares K) g)
  refine ⟨p,d.val,d.property,?_⟩
  change q w * q (algebraMap (Pol K) (AtPoint K) d.val) = q (algebraMap (Pol K) (AtPoint K) p)
  rw [← map_mul]
  exact congrArg q hd

theorem ev_inverse (e : Equiv.Perm Idx) (d : Pol K) (hd : constantCoeff d ≠ 0) :
    ∃ p, ev K e (d*p) = ev K e 1 := by
  obtain ⟨x,hx⟩ := (ev_unit e d hd).exists_right_inv
  obtain ⟨p,rfl⟩ := ev_surj e x
  exact ⟨p, by rw [map_mul,map_one]; exact hx⟩

set_option maxHeartbeats 600000 in
theorem via_local {A : Type*} [CommRing A] [Algebra K A] [Module.Finite K A]
    (g : Pol K) (f : Pol K →ₐ[K] A)
    (hs : ∀ i, f (X i) ^ 2 = 0) (hu : ∀ d, constantCoeff d ≠ 0 → ∃ p, f (d*p) = f 1)
    (hf : Function.Surjective f) (h : ∃ F : A →ₐ[K] SqQ g, ∀ p, F (f p) = locEval g p) :
    Module.rank K (SqQ g) = ↑(Module.finrank K (LinearMap.ker (LinearMap.mulLeft K (f g)))) := by
  obtain ⟨F,hF⟩ := h
  have unit (d) (hd : constantCoeff d ≠ 0) : IsUnit (f d) := by
    obtain ⟨p,hp⟩ := hu d hd
    rw [map_mul,map_one] at hp
    exact ⟨⟨f d, f p, hp, by rwa [mul_comm]⟩, rfl⟩
  exact mult_model (A := A) (L := SqQ g) g f hs unit hf (locEval g) F hF
    (inc_zero g g (Ideal.subset_span (Set.mem_insert g _))) (local_clear g) (local_fraction g)

set_option maxHeartbeats 600000 in
theorem box_rank (g : Pol K) (e : Equiv.Perm Idx) :
    Module.rank K (SqQ g) =
      ↑(Module.finrank K (LinearMap.ker (LinearMap.mulLeft K (ev K e g)))) := by
  exact via_local (A := Box4 K) g (ev K e) (ev_sq (K := K) e) (ev_inverse (K := K) e) (ev_surj (K := K) e)
    (ev_universal (A := SqQ g) e (locEval g) (inc_sq g))

/-- Eliminate the pivot directly on the kernel. -/
theorem dual_kernel (K : Type*) [Field K] {A : Type*} [CommRing A] [Algebra K A]
    (w : A[ε]) (hv : IsUnit w.snd) :
    Module.finrank K (LinearMap.ker (LinearMap.mulLeft K w)) =
      Module.finrank K (LinearMap.ker (LinearMap.mulLeft K (w.fst ^ 2))) := by
  let W := LinearMap.ker (LinearMap.mulLeft K w)
  let f : W →ₗ[K] A :=
    { toFun := fun z => z.val.snd
      map_add' := fun _ _ => rfl
      map_smul' := fun _ _ => rfl }
  have aux (x : W) : w.fst * x.val.fst = 0 ∧ w.fst * x.val.snd + w.snd * x.val.fst = 0 := by
    have h : w * x.val = 0 := x.property
    exact ⟨congrArg fst h, congrArg snd h⟩
  have hi : Function.Injective f := by
    intro x y h
    change x.val.snd = y.val.snd at h
    apply Subtype.ext
    refine TrivSqZeroExt.ext ?_ h
    apply hv.mul_left_cancel
    apply add_left_cancel (a := w.fst * y.val.snd)
    rw [← h, (aux x).2, h, (aux y).2]
  have hr : LinearMap.range f = LinearMap.ker (LinearMap.mulLeft K (w.fst ^ 2)) := by
    ext y
    change (∃ x, f x = y) ↔ w.fst ^ 2 * y = 0
    constructor
    · rintro ⟨x,rfl⟩
      change w.fst ^ 2 * x.val.snd = 0
      linear_combination w.fst * (aux x).2 - w.snd * (aux x).1
    · intro h
      obtain ⟨b,hb⟩ := hv.exists_right_inv
      let x : A[ε] := inl (-b * w.fst * y) + inr y
      have hx : w * x = 0 := by
        apply TrivSqZeroExt.ext
        · simp [x]
          linear_combination b * h
        · rw [DualNumber.snd_mul]
          simp only [x, fst_add, snd_add, fst_inl, fst_inr, snd_inl, snd_inr, zero_add,
            add_zero, snd_zero]
          linear_combination -w.fst*y*hb
      exact ⟨⟨x,hx⟩, by change x.snd = y; simp [x]⟩
  rw [← hr, LinearMap.finrank_range_of_inj hi]

def socle (a : K) : Cube K := inr (inr (inr a))

theorem cube_square (u : Cube K) (hc : u.fst.fst.fst = 0)
    (hl : u.fst.snd.fst = 0) (hm : u.fst.fst.snd = 0) :
    u ^ 2 = socle (2 * u.snd.fst.fst * u.fst.snd.snd) := by
  rw [sq]
  apply TrivSqZeroExt.ext <;> apply TrivSqZeroExt.ext <;> apply TrivSqZeroExt.ext <;>
    simp only [fst_mul, DualNumber.snd_mul, fst_add, snd_add, socle, fst_inr, snd_inr,
      fst_zero, snd_zero, hc,hl,hm] <;> ring

theorem socle_mul (a : K) (x : Cube K) :
    socle a * x = socle (a * x.fst.fst.fst) := by
  apply TrivSqZeroExt.ext <;> apply TrivSqZeroExt.ext <;> apply TrivSqZeroExt.ext <;>
    simp only [fst_mul, DualNumber.snd_mul, fst_add, snd_add, socle, fst_inr, snd_inr,
      fst_zero, snd_zero] <;> ring

def residue (K : Type*) [Field K] : Cube K →ₗ[K] K where
  toFun v := v.fst.fst.fst
  map_add' _ _ := rfl
  map_smul' _ _ := rfl

theorem cube_dim (K : Type*) [Field K] : Module.finrank K (Cube K) = 8 := by
  unfold Cube
  rw [dual_dim K K[ε][ε], dual_dim K K[ε], dual_dim K K, Module.finrank_self]

theorem socle_kernel (a : K) [DecidableEq K] :
    Module.finrank K (LinearMap.ker (LinearMap.mulLeft K (socle a))) =
      if a = 0 then 8 else 7 := by
  split
  · rename_i ha
    rw [ha]
    have h : socle (0 : K) = 0 := by simp [socle]
    rw [h, LinearMap.mulLeft_zero_eq_zero, LinearMap.ker_zero, finrank_top, cube_dim]
  · rename_i ha
    have hk : LinearMap.ker (LinearMap.mulLeft K (socle a)) = LinearMap.ker (residue K) := by
      ext x
      change socle a * x = 0 ↔ x.fst.fst.fst = 0
      rw [socle_mul]
      constructor
      · intro hz
        have he : a * x.fst.fst.fst = 0 :=
          congrArg (fun y : Cube K => y.snd.snd.snd) hz
        exact (mul_eq_zero.mp he).resolve_left ha
      · intro hx
        simp [hx,socle]
    have hr : LinearMap.range (residue K) = ⊤ := by
      apply LinearMap.range_eq_top.mpr
      exact fun x => ⟨inl (inl (inl x)),rfl⟩
    have h := (residue K).finrank_range_add_finrank_ker
    rw [hr, finrank_top, Module.finrank_self, cube_dim] at h
    rw [hk]
    omega

set_option maxHeartbeats 1200000 in
theorem sparse_rank [DecidableEq K] (g : Pol K) (hg : constantCoeff g = 0)
    (h₂ : (2 : K) ≠ 0) (e : Equiv.Perm Idx)
    (ha : lin g (e 0) ≠ 0) (hc : lin g (e 2) = 0) (hd : lin g (e 3) = 0) :
    Module.rank K (SqQ g) =
      if lin g (e 1) * mix g (e 2) (e 3) = 0 then 8 else 7 := by
  obtain ⟨h0,h1,hb,hc',hd',hm⟩ := read_slots e g
  have hv : IsUnit (ev K e g).snd := by
    rw [isUnit_iff_isUnit_fst, isUnit_iff_isUnit_fst, isUnit_iff_isUnit_fst,h1]
    exact ha.isUnit
  have hs := cube_square (ev K e g).fst (h0.trans hg) (hc'.trans hc) (hd'.trans hd)
  rw [box_rank g e, dual_kernel K _ hv, hs, hb, hm, socle_kernel, mul_assoc]
  by_cases h : lin g (e 1) * mix g (e 2) (e 3) = 0
  · simp [h]
  · rw [ite_eq_right (mul_ne_zero h₂ h), ite_eq_right h]
    norm_num

#print axioms dual_dim
#print axioms ext_in
#print axioms ext_eps
#print axioms inl_sq
#print axioms inl_mul_eps
#print axioms cover
#print axioms ev_atom
#print axioms ev_sq
#print axioms ev_surj
#print axioms ev_universal
#print axioms dual_fst
#print axioms dual_snd
#print axioms read_slots
#print axioms ev_unit
#print axioms divide_equation
#print axioms mult_model
#print axioms local_clear
#print axioms local_fraction
#print axioms ev_inverse
#print axioms via_local
#print axioms box_rank
#print axioms dual_kernel
#print axioms cube_square
#print axioms socle_mul
#print axioms cube_dim
#print axioms socle_kernel
#print axioms sparse_rank

end ChebyshevLocal
