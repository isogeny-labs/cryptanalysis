import FourCycleWords

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def fourObstruction (H : Subgroup FourPerm) (c : CubeColors K) :=
  ∃ s : FourPerm, vertexRow s = 4 ∧ H = Subgroup.zpowers s ∧ flips s c

theorem flip_twice {s : FourPerm} {c : CubeColors K} (hf : flips s c) (i : Idx) :
    c (s (s i)) = c i := by
  have he (j : Idx) : c (s j) = invColor (c j) := congrFun hf j
  rw [he,he,inv_color_twice]

theorem neighbor_flips {s b : FourPerm} {c : CubeColors K} (hf : flips s c)
    (hb : ∀ i, b i = s i ∨ b i = s⁻¹ i) : flips b c := by
  funext i
  change c (b i) = invColor (c i)
  rcases hb i with e|e
  · rw [e]
    exact congrFun hf i
  · rw [e,← flip_twice hf (s⁻¹ i)]
    simpa using (congrFun hf i : c (s i) = invColor (c i))

theorem weak_forces_cyclic (H : Subgroup FourPerm) (c : CubeColors K)
    (ho : orderOf (coloredMap H c).val = 3) (hn : ¬ strong (coloredMap H c).val)
    (s : H) (hf : flips s.val c) : vertexRow s.val = 4 ∧ H = Subgroup.zpowers s.val := by
  have bad (b : FourPerm) (hb : b ∈ H) (hs : b^2 = 1) (h : flips b c) : False :=
    hn ((strong_colored H c ho).mpr ⟨⟨b,hb⟩,Subtype.ext hs,h⟩)
  have hr : vertexRow s.val = 4 := by
    rcases permutation_options s.val with h|h|h
    · exact (bad _ s.property h hf).elim
    · exfalso
      apply bad 1 H.one_mem (one_pow _)
      funext i
      change c i = invColor (c i)
      have he : s.val (s.val (s.val i)) = i := congrArg (fun f : FourPerm => f i) h
      have ht := flip_twice hf (s.val i)
      rw [he] at ht
      exact ht.trans (congrFun hf i)
    · exact h
  refine ⟨hr,le_antisymm ?_ (Subgroup.zpowers_le.mpr s.property)⟩
  intro t ht
  have hs := Subgroup.mem_zpowers s.val
  rcases neighbor_table s.val t hr with rfl|rfl|rfl|rfl|⟨k,he,hk⟩
  · exact (Subgroup.zpowers _).one_mem
  · exact hs
  · exact (Subgroup.zpowers _).mul_mem hs hs
  · exact (Subgroup.zpowers _).mul_mem ((Subgroup.zpowers _).mul_mem hs hs) hs
  · exact (bad _ (neighbor_mem _ _ s.property ht k) (by rw [pow_two]; exact he)
      (neighbor_flips hf hk)).elim

theorem cyclic_no_strong (H : Subgroup FourPerm) (c : CubeColors K)
    (ho : orderOf (coloredMap H c).val = 3) (h : fourObstruction H c) :
    ¬ strong (coloredMap H c).val := by
  obtain ⟨s,hs,he,hf⟩ := h
  intro hx
  obtain ⟨w,hw,hc⟩ := (strong_colored H c ho).mp hx
  have hm : w.val ∈ Subgroup.zpowers s := he ▸ w.property
  have hs2 := (four_data s hs).2.1
  have hw2 : w.val*w.val = 1 := congrArg Subtype.val (show w*w = 1 by rw [← pow_two,hw])
  have heq : c = invColor ∘ c := by
    have ht (i : Idx) : c (w.val i) = c i := by
      rcases four_powers s hs w.val hm with e|e|e|e
      · rw [e]; rfl
      · exact (hs2 (by rw [pow_two,← e,hw2])).elim
      · rw [e]; exact flip_twice hf i
      · have hr : s*s*s*s = 1 := by simpa only [pow_succ,pow_zero,one_mul] using
          (four_data s hs).1
        rw [e] at hw2
        have ha : s*s*s = s⁻¹ := mul_eq_one_iff_eq_inv.mp hr
        rw [ha,← pow_two,inv_pow,inv_eq_one] at hw2
        exact (hs2 hw2).elim
    exact (funext ht).symm.trans hc
  apply three_not_self ho
  rw [colored_inverse,← heq]

theorem colored_obstruction (H : Subgroup FourPerm) (c : CubeColors K)
    (ho : orderOf (coloredMap H c).val = 3) :
    IsConj (coloredMap H c).val (coloredMap H c).val⁻¹ ∧ ¬ strong (coloredMap H c).val ↔
      fourObstruction H c := by
  constructor
  · rintro ⟨hr,hn⟩
    obtain ⟨w,hw⟩ := (real_colored H c).mp ((real_mk _).mpr hr)
    obtain ⟨hs,he⟩ := weak_forces_cyclic H c ho hn w hw
    exact ⟨w.val,hs,he,hw⟩
  · intro h
    refine ⟨(real_mk _).mp ((real_colored H c).mpr ?_),cyclic_no_strong H c ho h⟩
    obtain ⟨s,_,he,hf⟩ := h
    exact ⟨⟨s,by rw [he]; exact Subgroup.mem_zpowers _⟩,hf⟩

#print axioms flip_twice
#print axioms neighbor_flips
#print axioms weak_forces_cyclic
#print axioms cyclic_no_strong
#print axioms colored_obstruction

end Effective
end ChebyshevLocal
