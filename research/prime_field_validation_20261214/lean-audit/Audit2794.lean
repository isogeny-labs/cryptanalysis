-- Validation audit driver for PR #2794 (research/prime_field_validation_20261214, V3).
-- Copied next to QrsNorm.lean as an untracked file at the merge commit and run with
-- `lake env lean Audit2794.lean`; the receipt is lean-audit/receipt-2794.txt.
import QrsNorm
#print axioms QrsNorm.f
#print axioms QrsNorm.norm_vanishes_at_xR
#print axioms QrsNorm.C2
#print axioms QrsNorm.m2_divides
#print axioms QrsNorm.m2_monic
#print axioms QrsNorm.C3
#print axioms QrsNorm.m3_divides
#print axioms QrsNorm.C4
#print axioms QrsNorm.m4_divides
#print axioms QrsNorm.kum
#print axioms QrsNorm.dick
#print axioms QrsNorm.kum_split
#print axioms QrsNorm.dick_split
#print axioms QrsNorm.split_factors_bezout
