# Lane 6 proof map / no-new-theorem statement

No new mathematical theorem is introduced by this lane. The work is a bounded empirical falsifier and an accounting/rank census on previously specified public and toy inputs. It does not claim a new asymptotic split law, a generalized-Jacobian isomorphism, a Miller-recurrence proof, an ECDLP speedup, or a security impossibility result. `[pcc:unverified]`

The selected coefficient formulas were already formalized in `crypto:research/prime_field_new_leads_execution_20261210/PROOF_MAP.md` and its scoped `SelectedSection` Lean project:

| Existing statement | Exact scope | Lane-6 use | Remaining gap |
|---|---|---|---|
| `SelectedSection.selected_v` | Over a field, solves `r*v+alpha=0` for `v=-alpha/r`, with `r≠0` | Matches the implemented first jet coefficient | Jet-power extraction and geometry are not Lean hypotheses discharged there |
| `SelectedSection.selected_u` | Solves the two stated scalar coefficient equations for the implemented `u`, with `r≠0` and `2≠0` | Matches the implemented second jet coefficient | Miller correctness, divisor identity, rigidification, and generalized-Jacobian geometry remain outside Lean |

The inversion-pairing argument and finite factorial parity bound are read from `crypto:research/generalized_jacobian_degree_three_census_20261209/SECTION_SYMMETRY.md`; this lane tests their finite-sample interpretation but does not restate them as a new Lean result. The projected-success collapse in `cryptanalysis:research/gj_section_smoothness_20261209/PREFLIGHT.md` is likewise prior work: lane 6 measures whether a selected representation finds the same projected decomposition more cheaply, not whether the fiber enlarges that set. The exact small-control and S59 outputs are producer-side Rust evidence, not independent verification or PCC standing. No Lean module, custom axiom, or proof claim is added here.
