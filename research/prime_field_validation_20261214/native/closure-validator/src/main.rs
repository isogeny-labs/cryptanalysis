//! closure-validator — independent re-derivation (V2), decision-table check
//! (V4), tag census and msolve re-solve orchestration (V1c) for the merged
//! prime-field closures #2794, #2795 and #2796.
//!
//! Frozen protocol: `research/prime_field_validation_20261214/PROTOCOL.md`.
//! Every expectation this binary compares against is quoted in that file's
//! section 3 or in the reviewed study's own REPORT.md (at printed precision),
//! and the protocol was committed and pushed before this binary ran, so the
//! oracle is frozen rather than fitted.
//!
//! Zero dependencies. Links none of the three producers' crates; the JSON
//! reader, the CSV reader and every statistic are reimplemented here.
//!
//! Usage:
//!   closure-validator rederive <2794-dir> <2795-dir> <2796-dir> [--out DIR]
//!   closure-validator census <label>=<file> ...        (tag / minted-id census)
//!   closure-validator msolve-recheck <2794-dir> <SEEDS.json> <qrs-tower-binary> <scratch-dir> [K]

mod census;
mod ec;
mod json;
mod m2qq;
mod qrs;
mod recheck;
mod report;
mod stats;
mod u3ex;

use report::{tally, Check, Verdict};

/// Any check matching `pred` has verdict FAIL.
fn any_fail(cs: &[Check], pred: impl Fn(&Check) -> bool) -> bool {
    cs.iter().filter(|c| pred(c)).any(|c| c.verdict == Verdict::Fail)
}

fn all_pass(cs: &[Check], pred: impl Fn(&Check) -> bool) -> bool {
    let mut any = false;
    for c in cs.iter().filter(|c| pred(c)) {
        any = true;
        if c.verdict == Verdict::Fail {
            return false;
        }
    }
    any
}
/// A re-derived boolean condition read off a check: true when the check
/// passed and its derived value is neither `false` nor a `0/n` count.
fn flag(cs: &[Check], id: &str) -> bool {
    cs.iter().any(|c| c.id == id && c.verdict == Verdict::Pass && c.derived != "false" && !c.derived.starts_with("0/"))
}

/// V4: a study's reported decision word against the rules of its own
/// protocol, evaluated on the re-derived checks rather than on the report's
/// prose. Every input to a decision is itself a re-derived check above.
fn decision(study: &str, cs: &[Check]) -> Check {
    match study {
        // #2794 PROTOCOL.md section 8: positive (P1 and P2 on development and
        // hold-out); negative (P1 fails or the P2 falsifier fires); obstructed
        // (P1 and P2 hold, P3 growth keeps every arm above rho); inconclusive.
        "2794" => {
            // "negative" needs a P1 miss or the P2 falsifier; missing evidence
            // is not a miss and leaves the word at inconclusive.
            let (p1, p2) = (all_pass(cs, |c| c.id.starts_with("2794.P1.")), all_pass(cs, |c| c.id.starts_with("2794.P2.")));
            let falsifier = cs.iter().any(|c| c.id == "2794.P2.falsifier_fired" && c.derived == "true");
            let keeps = flag(cs, "2794.P3.arms_above_rho");
            let entailed = if any_fail(cs, |c| c.id.starts_with("2794.P1.")) || falsifier {
                "negative-for-this-protocol"
            } else if !(p1 && p2) {
                "inconclusive"
            } else if keeps {
                "obstructed"
            } else {
                "positive-for-this-protocol"
            };
            Check {
                id: "2794.V4.decision".into(),
                what: "decision word entailed by PROTOCOL.md section 8 from the re-derived numbers (P1 holds, P2 holds, falsifier fired, P3 keeps arms above rho)".into(),
                derived: format!("{entailed} (P1 {p1}, P2 {p2}, falsifier {falsifier}, keeps {keeps})"),
                expected: "obstructed".into(),
                verdict: if entailed == "obstructed" { Verdict::Pass } else { Verdict::Fail },
            }
        }
        // #2795 PROTOCOL.md "Decision vocabulary": positive (P1, P2, P3 all
        // hold); negative (P1 fails or the P2 falsifier fires); obstructed
        // (P1-P3 hold but MITM cheaper); inconclusive (P1/P2 hold, P3 partially
        // fails, or cells censored).
        "2795" => {
            let is_p2 = |c: &Check| c.id == "2795.P2.min_ratio" || c.id.contains(".ratio_vs_pr2755");
            let (p1, p2) = (all_pass(cs, |c| c.id.starts_with("2795.P1.")), all_pass(cs, is_p2));
            let recovery = all_pass(cs, |c| c.id.contains(".recovery"));
            let ops = all_pass(cs, |c| c.id.starts_with("2795.P3.ops_condition."));
            let drift_ok = cs.iter().filter(|c| c.id.starts_with("2795.P3.drift_falsifier_fired")).all(|c| c.derived == "0/1")
                && cs.iter().any(|c| c.id.starts_with("2795.P3.drift_falsifier_fired"));
            let p3 = recovery && ops && drift_ok;
            let mitm = flag(cs, "2795.P4.mitm_cheaper");
            let entailed = if any_fail(cs, |c| c.id.starts_with("2795.P1.")) || any_fail(cs, is_p2) {
                "negative-for-this-protocol"
            } else if !(p1 && p2) {
                "inconclusive"
            } else if p3 && mitm {
                "obstructed"
            } else if p3 {
                "positive-for-this-protocol"
            } else {
                "inconclusive"
            };
            Check {
                id: "2795.V4.decision".into(),
                what: "decision word entailed by the frozen vocabulary from the re-derived numbers (P1, P2, P3 = recovery and ops and drift, P4 = MITM cheaper)".into(),
                derived: format!("{entailed} (P1 {p1}, P2 {p2}, P3 {p3}, MITM cheaper {mitm})"),
                expected: "inconclusive".into(),
                verdict: if entailed == "inconclusive" { Verdict::Pass } else { Verdict::Fail },
            }
        }
        // #2796 PROTOCOL.md "Predictions, decision and replication rule":
        // negative (P2 holds, or all flags unreplicated and P1 fires); open
        // lead per the rule; obstructed (a control cannot be built);
        // inconclusive (P1 fails everywhere).
        "2796" => {
            let open = cs.iter().any(|c| c.id == "2796.P2.open_leads" && c.verdict == Verdict::Fail);
            let p2_clean = cs.iter().any(|c| c.id == "2796.P2.ordinary_ge3" && c.derived.starts_with("0/"));
            let cm = all_pass(cs, |c| c.id == "2796.P1.cm_pass" || c.id.starts_with("2796.P1.cm_Ex_z"));
            let planted_fires = cs.iter().any(|c| (c.id == "2796.P1.planted_U3" || c.id == "2796.P1.planted_Ex") && !c.derived.starts_with("0/"));
            let controls_built = cm;
            let entailed = if open {
                "open lead"
            } else if !controls_built {
                "obstructed"
            } else if p2_clean || planted_fires {
                "negative-for-this-protocol"
            } else {
                "inconclusive"
            };
            Check {
                id: "2796.V4.decision".into(),
                what: "decision word entailed by the protocol's rule from the re-derived z-scores (open lead, controls built, P2 clean, planted control fires somewhere)".into(),
                derived: format!("{entailed} (open lead {open}, controls built {controls_built}, P2 clean {p2_clean}, planted fires {planted_fires})"),
                expected: "negative-for-this-protocol".into(),
                verdict: if entailed == "negative-for-this-protocol" { Verdict::Pass } else { Verdict::Fail },
            }
        }
        _ => Check::note("V4.unknown", study),
    }
}

fn cmd_rederive(args: &[String]) -> i32 {
    if args.len() < 3 {
        eprintln!("usage: closure-validator rederive <2794-dir> <2795-dir> <2796-dir> [--out DIR]");
        return 2;
    }
    let out_dir = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1)).cloned();

    let studies: Vec<(&str, Result<Vec<Check>, String>)> =
        vec![("2794", qrs::run(&args[0])), ("2795", m2qq::run(&args[1])), ("2796", u3ex::run(&args[2]))];

    let mut all_json = vec![];
    let mut exit = 0;
    for (name, res) in studies {
        println!("\n===== PR #{name} =====");
        match res {
            Err(e) => {
                println!("ERROR {e}");
                all_json.push(format!("{{\"study\":\"{name}\",\"error\":\"{}\"}}", e.replace('"', "\\\"")));
                exit = 1;
            }
            Ok(mut cs) => {
                let d = decision(name, &cs);
                cs.push(d);
                for c in &cs {
                    println!("{}", c.line());
                }
                let (p, f, n, u) = tally(&cs);
                println!("-- PR #{name}: {p} pass, {f} fail, {n} note, {u} unfalsifiable");
                if f > 0 {
                    exit = 1;
                }
                let body: Vec<String> = cs.iter().map(|c| c.json()).collect();
                all_json.push(format!(
                    "{{\"study\":\"{name}\",\"pass\":{p},\"fail\":{f},\"note\":{n},\"unfalsifiable\":{u},\"checks\":[{}]}}",
                    body.join(",")
                ));
            }
        }
    }

    if let Some(dir) = out_dir {
        let doc = format!(
            "{{\"schema\":\"closure-validation/v1\",\"tag\":\"[pcc:unverified]\",\"studies\":[{}]}}\n",
            all_json.join(",")
        );
        let p = format!("{dir}/validation-summary.json");
        if let Err(e) = std::fs::write(&p, doc) {
            eprintln!("could not write {p}: {e}");
            exit = 1;
        } else {
            println!("\nwrote {p}");
        }
    }
    exit
}

fn cmd_census(args: &[String]) -> i32 {
    let mut exit = 0;
    for a in args {
        let (label, path) = match a.split_once('=') {
            Some(x) => x,
            None => {
                eprintln!("census: expected <label>=<file>, got {a}");
                return 2;
            }
        };
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{label}: {path}: {e}");
                exit = 1;
                continue;
            }
        };
        let r = census::census(&text);
        println!("===== {label} ({path}) =====");
        println!("{}", r.report());
        if r.minted_ids > 0 {
            exit = 1;
        }
    }
    exit
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let code = match args.get(1).map(|s| s.as_str()) {
        Some("rederive") => cmd_rederive(&args[2..]),
        Some("census") => cmd_census(&args[2..]),
        Some("msolve-recheck") => recheck::run(&args[2..]),
        _ => {
            eprintln!("usage: closure-validator rederive|census|msolve-recheck ...");
            2
        }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(id: &str, v: Verdict, derived: &str) -> Check {
        Check { id: id.into(), what: String::new(), derived: derived.into(), expected: String::new(), verdict: v }
    }

    #[test]
    fn t2794_obstructed_when_p1_p2_hold_and_arms_kept_above_rho() {
        let cs = vec![
            c("2794.P1.agree", Verdict::Pass, "200/200"),
            c("2794.P2.violations", Verdict::Pass, "0/0"),
            c("2794.P2.falsifier_fired", Verdict::Pass, "false"),
            c("2794.P3.arms_above_rho", Verdict::Pass, "true"),
        ];
        assert_eq!(decision("2794", &cs).verdict, Verdict::Pass);
    }

    #[test]
    fn t2794_negative_when_bijection_fails_or_falsifier_fires() {
        let base = vec![
            c("2794.P1.agree", Verdict::Pass, "200/200"),
            c("2794.P2.violations", Verdict::Pass, "0/0"),
            c("2794.P2.falsifier_fired", Verdict::Pass, "false"),
            c("2794.P3.arms_above_rho", Verdict::Pass, "true"),
        ];
        let mut bij = base.clone();
        bij[0] = c("2794.P1.agree", Verdict::Fail, "199/200");
        let d = decision("2794", &bij);
        assert_eq!(d.verdict, Verdict::Fail);
        assert!(d.derived.starts_with("negative"));
        let mut fis = base.clone();
        fis[2] = c("2794.P2.falsifier_fired", Verdict::Fail, "true");
        assert!(decision("2794", &fis).derived.starts_with("negative"));
        // the hard-coded `true` of the earlier version is gone: without the
        // P3 check nothing keeps the arms above rho and "obstructed" is not entailed
        let mut no_p3 = base.clone();
        no_p3.pop();
        assert_eq!(decision("2794", &no_p3).verdict, Verdict::Fail);
    }

    #[test]
    fn t2795_inconclusive_requires_the_drift_falsifier_to_have_fired() {
        let fired = vec![
            c("2795.P1.total_mismatches", Verdict::Pass, "0/0"),
            c("2795.P3.drift_falsifier_fired.x", Verdict::Pass, "1/1"),
        ];
        assert_eq!(decision("2795", &fired).verdict, Verdict::Pass);

        // Had the drift stayed inside the band with everything else holding, the
        // entailed word would be obstructed (MITM cheaper), not inconclusive.
        let not_fired = vec![
            c("2795.P1.total_mismatches", Verdict::Pass, "0/0"),
            c("2795.P2.min_ratio", Verdict::Pass, "21.59"),
            c("2795.e2e.x.recovery", Verdict::Pass, "16/16"),
            c("2795.P3.ops_condition.x", Verdict::Pass, "137.1x"),
            c("2795.P3.drift_falsifier_fired.x", Verdict::Pass, "0/1"),
            c("2795.P4.mitm_cheaper", Verdict::Pass, "8/8"),
        ];
        let d = decision("2795", &not_fired);
        assert_eq!(d.verdict, Verdict::Fail);
        assert!(d.derived.starts_with("obstructed"));
    }

    #[test]
    fn t2796_negative_only_with_no_open_lead_and_a_firing_control() {
        let none = vec![
            c("2796.P2.open_leads", Verdict::Pass, "0/0"),
            c("2796.P2.ordinary_ge3", Verdict::Pass, "4/4"),
            c("2796.P1.cm_pass", Verdict::Pass, "2/2"),
            c("2796.P1.planted_Ex", Verdict::Pass, "14/15"),
        ];
        assert_eq!(decision("2796", &none).verdict, Verdict::Pass);
        let some = vec![c("2796.P2.open_leads", Verdict::Fail, "1/1")];
        let d = decision("2796", &some);
        assert_eq!(d.verdict, Verdict::Fail, "an open lead must break the negative reading");
        assert!(d.derived.starts_with("open lead"));
        // no control fires anywhere: the vocabulary gives inconclusive, not negative
        let blind = vec![
            c("2796.P2.open_leads", Verdict::Pass, "0/0"),
            c("2796.P2.ordinary_ge3", Verdict::Pass, "4/4"),
            c("2796.P1.cm_pass", Verdict::Pass, "0/2"),
            c("2796.P1.planted_Ex", Verdict::Fail, "0/15"),
        ];
        let d = decision("2796", &blind);
        assert!(d.derived.starts_with("inconclusive"), "{}", d.derived);
    }
}
