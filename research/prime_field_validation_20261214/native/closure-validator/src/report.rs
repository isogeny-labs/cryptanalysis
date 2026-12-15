//! One validation check and its verdict.
//!
//! A check is PASS only when the re-derived value matches the expectation
//! frozen in `PROTOCOL.md` section 3. A check with no frozen expectation is a
//! NOTE: it is recorded, never counted as a pass.

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Pass,
    Fail,
    /// Re-derived, but no frozen expectation to compare against.
    Note,
    /// The committed evidence does not contain what the headline would need.
    Unfalsifiable,
}

impl Verdict {
    pub fn tag(&self) -> &'static str {
        match self {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::Note => "NOTE",
            Verdict::Unfalsifiable => "UNFALSIFIABLE",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Check {
    pub id: String,
    pub what: String,
    pub derived: String,
    pub expected: String,
    pub verdict: Verdict,
}

impl Check {
    /// "k of n", against a frozen "expect_k of expect_n".
    pub fn counts(id: &str, what: &str, k: usize, n: usize, ek: usize, en: usize) -> Check {
        Check {
            id: id.into(),
            what: what.into(),
            derived: format!("{k}/{n}"),
            expected: format!("{ek}/{en}"),
            verdict: if k == ek && n == en { Verdict::Pass } else { Verdict::Fail },
        }
    }

    /// A value against a frozen value, within an absolute tolerance. The bound
    /// is inclusive and carries a relative slack of 1e-9, so a value that is
    /// exactly half a printed unit away (55.875 against "55.88") is not failed
    /// by binary rounding of the decimal.
    pub fn approx(id: &str, what: &str, got: f64, want: f64, tol: f64) -> Check {
        let ok = within(got, want, tol);
        Check {
            id: id.into(),
            what: what.into(),
            derived: format!("{got:.4}"),
            expected: format!("{want} +/- {tol}"),
            verdict: if ok { Verdict::Pass } else { Verdict::Fail },
        }
    }

    /// A value against a number quoted in a report at `decimals` printed
    /// decimals: tolerance is half a unit of the last printed digit, inclusive.
    pub fn prec(id: &str, what: &str, got: f64, want: f64, decimals: usize) -> Check {
        let tol = half_unit(decimals);
        let ok = within(got, want, tol);
        Check {
            id: id.into(),
            what: what.into(),
            derived: format!("{got:.4}"),
            expected: format!("{want} (printed at {decimals} dp) +/- {tol}"),
            verdict: if ok { Verdict::Pass } else { Verdict::Fail },
        }
    }

    /// A value that must lie in a frozen closed range whose endpoints are
    /// printed at `decimals` decimals.
    pub fn range(id: &str, what: &str, got: f64, lo: f64, hi: f64, decimals: usize) -> Check {
        let tol = half_unit(decimals);
        let ok = got >= lo - tol - 1e-9 && got <= hi + tol + 1e-9;
        Check {
            id: id.into(),
            what: what.into(),
            derived: format!("{got:.4}"),
            expected: format!("[{lo}, {hi}] (+/- {tol} at {decimals} dp)"),
            verdict: if ok { Verdict::Pass } else { Verdict::Fail },
        }
    }

    /// Recorded, with no frozen expectation.
    pub fn note(id: &str, text: &str) -> Check {
        Check { id: id.into(), what: text.into(), derived: String::new(), expected: String::new(), verdict: Verdict::Note }
    }

    /// The evidence needed is not committed.
    pub fn unfalsifiable(id: &str, what: &str, why: &str) -> Check {
        Check { id: id.into(), what: what.into(), derived: why.into(), expected: String::new(), verdict: Verdict::Unfalsifiable }
    }

    pub fn line(&self) -> String {
        if self.derived.is_empty() && self.expected.is_empty() {
            format!("{:<14} {:<38} {}", self.verdict.tag(), self.id, self.what)
        } else if self.expected.is_empty() {
            format!("{:<14} {:<38} {} [{}]", self.verdict.tag(), self.id, self.what, self.derived)
        } else {
            format!("{:<14} {:<38} {}: derived {} vs frozen {}", self.verdict.tag(), self.id, self.what, self.derived, self.expected)
        }
    }

    pub fn json(&self) -> String {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
        format!(
            "{{\"id\":\"{}\",\"what\":\"{}\",\"derived\":\"{}\",\"expected\":\"{}\",\"verdict\":\"{}\"}}",
            esc(&self.id), esc(&self.what), esc(&self.derived), esc(&self.expected), self.verdict.tag()
        )
    }
}

/// Inclusive comparison with a relative slack, so a decimal that is exactly
/// on the bound is not turned into a failure by binary representation.
pub fn within(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol + 1e-9 * want.abs().max(1.0)
}

/// Half a unit of the last printed digit.
fn half_unit(decimals: usize) -> f64 {
    0.5 * 10f64.powi(-(decimals as i32))
}

/// Count verdicts in a slice of checks: (pass, fail, note, unfalsifiable).
pub fn tally(cs: &[Check]) -> (usize, usize, usize, usize) {
    let f = |v: Verdict| cs.iter().filter(|c| c.verdict == v).count();
    (f(Verdict::Pass), f(Verdict::Fail), f(Verdict::Note), f(Verdict::Unfalsifiable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_need_both_numerator_and_denominator() {
        assert_eq!(Check::counts("x", "w", 200, 200, 200, 200).verdict, Verdict::Pass);
        assert_eq!(Check::counts("x", "w", 199, 200, 200, 200).verdict, Verdict::Fail);
        // a right numerator over a wrong denominator is still a failure: 200/300
        // would mean 100 rows went missing.
        assert_eq!(Check::counts("x", "w", 200, 300, 200, 200).verdict, Verdict::Fail);
    }

    #[test]
    fn tolerance_boundaries_are_inclusive() {
        assert_eq!(Check::approx("x", "w", 21.595, 21.59, 0.005).verdict, Verdict::Pass);
        assert_eq!(Check::approx("x", "w", 21.60, 21.59, 0.005).verdict, Verdict::Fail);
        // exactly half a printed unit: 55.875 against "55.88" is a rounding match
        assert_eq!(Check::approx("x", "w", 55.875, 55.88, 0.005).verdict, Verdict::Pass);
        assert_eq!(Check::prec("x", "w", 55.875, 55.88, 2).verdict, Verdict::Pass);
        assert_eq!(Check::prec("x", "w", 35.88, 36.0, 0).verdict, Verdict::Pass);
        assert_eq!(Check::prec("x", "w", 35.49, 36.0, 0).verdict, Verdict::Fail);
        assert_eq!(Check::range("x", "w", 330.0, 330.0, 430.0, 0).verdict, Verdict::Pass);
        assert_eq!(Check::range("x", "w", 430.1, 330.0, 430.0, 0).verdict, Verdict::Pass, "inside half a printed unit");
        assert_eq!(Check::range("x", "w", 430.6, 330.0, 430.0, 0).verdict, Verdict::Fail);
    }

    #[test]
    fn a_note_is_not_a_pass() {
        let cs = vec![Check::note("a", "recorded"), Check::counts("b", "w", 1, 1, 1, 1)];
        assert_eq!(tally(&cs), (1, 0, 1, 0), "a NOTE must not be counted as a PASS");
    }

    #[test]
    fn json_escapes() {
        let c = Check::note("i\"d", "a \\ b\nc");
        assert!(c.json().contains("i\\\"d"));
        assert!(c.json().contains("a \\\\ b\\nc"));
    }
}
