# Reference diagnostic amendment — fixed five-seed panel

The coordinates-only rho-only follow-up completed its runner but failed the scientific acceptance condition: seed 2026121101 reached the frozen 1,000,000-step cap with `recovered=null` and `verified=false`. Its exact meter ledger is retained. The separate 1,800-second forced-progress retry also completed its timeout path with exit 124 and zero completed-count log lines, so no forced count completed during that diagnostic and no native total is available.

Before any panel outcome, this amendment adds `--rho-panel`, running exactly five seeds 2026121101 through 2026121105, each with the unchanged target, coordinates-only native Curve adapter, exact rho.negation_v2 policy and 1,000,000-step cap. Every row is retained. The panel diagnoses seed dependence; it is not a complete native/rho cell, and no successful seed may be used for a selective speed claim. No native parameter or forced-cell acceptance criterion changes.

`FREEZE-RHO-PANEL.sha256` pins the runner and this amendment before execution.
