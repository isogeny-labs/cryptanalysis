//! msolve driver: write the input, run `msolve -g 2 -v 2 -t 1` with a timeout, parse the F4 telemetry.
use crate::arith::sha256_hex;
use crate::json::*;
use crate::systems::Sys;
use std::fs;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default)]
pub struct Round {
    pub deg: u32,
    pub sel: u64,
    pub pairs: u64,
    pub rows: u64,
    pub cols: u64,
    pub dens: f64,
    pub new: u64,
    pub zero: u64,
}

#[derive(Clone, Debug)]
pub struct Tele {
    pub status: String, // sat | unsat | timeout | error
    pub rounds: Vec<Round>,
    pub max_deg: u32,
    pub max_rows: u64,
    pub max_cols: u64,
    pub pairs_red: u64,
    pub rows_red: u64,
    pub cpu_s: f64,
    pub wall_s: f64,
    pub nnz_sum: f64,
    pub nvars: usize,
    pub neqs: usize,
    pub max_in_deg: i32,
    pub input_sha256: String,
    pub note: String,
}

impl Tele {
    pub fn timeout(sys: &Sys, wall: f64, hash: String) -> Tele {
        Tele { status: "timeout".into(), rounds: vec![], max_deg: 0, max_rows: 0, max_cols: 0, pairs_red: 0, rows_red: 0, cpu_s: wall, wall_s: wall, nnz_sum: f64::NAN, nvars: sys.names.len(), neqs: sys.eqs.len(), max_in_deg: sys.max_in_deg(), input_sha256: hash, note: String::new() }
    }
    pub fn to_json(&self) -> J {
        obj(vec![
            ("status", s(&self.status)),
            ("nvars", n(self.nvars as f64)),
            ("neqs", n(self.neqs as f64)),
            ("max_in_deg", n(self.max_in_deg as f64)),
            ("D", n(self.max_deg as f64)),
            ("max_rows", n(self.max_rows as f64)),
            ("max_cols", n(self.max_cols as f64)),
            ("pairs_reduced", n(self.pairs_red as f64)),
            ("rows_reduced", n(self.rows_red as f64)),
            ("nnz_round_sum", n(self.nnz_sum)),
            ("cpu_s", n(self.cpu_s)),
            ("wall_s", n(self.wall_s)),
            ("rounds", J::Arr(self.rounds.iter().map(|r| J::Arr(vec![n(r.deg as f64), n(r.sel as f64), n(r.pairs as f64), n(r.rows as f64), n(r.cols as f64), n(r.dens), n(r.new as f64), n(r.zero as f64)])).collect())),
            ("input_sha256", s(&self.input_sha256)),
            ("note", s(&self.note)),
        ])
    }
}

/// Parse `msolve -v 2` stdout. Round lines look like `  3  1  1  2 x 4  62.50%  1 new  0 zero  0.00 | 0.00`.
pub fn parse_stdout(out: &str) -> (Vec<Round>, u64, u64, u64, u64, Option<f64>) {
    let mut rounds = vec![];
    let (mut mr, mut mc, mut pr, mut rr, mut cpu) = (0, 0, 0, 0, None);
    for line in out.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() >= 10 && t[4] == "x" && t[0].parse::<u32>().is_ok() && t[6].ends_with('%') {
            let g = |i: usize| t[i].parse::<u64>().unwrap_or(0);
            rounds.push(Round { deg: t[0].parse().unwrap_or(0), sel: g(1), pairs: g(2), rows: g(3), cols: g(5), dens: t[6].trim_end_matches('%').parse::<f64>().unwrap_or(0.0) / 100.0, new: g(7), zero: g(9) });
        } else if line.starts_with("max. matrix data") && t.len() >= 6 {
            mr = t[3].parse().unwrap_or(0);
            mc = t[5].parse().unwrap_or(0);
        } else if line.starts_with("#pairs reduced") {
            pr = t.last().and_then(|x| x.parse().ok()).unwrap_or(0);
        } else if line.starts_with("#rows reduced") {
            rr = t.last().and_then(|x| x.parse().ok()).unwrap_or(0);
        } else if line.starts_with("msolve overall time") {
            // ... 0.00 sec (elapsed) / 0.00 sec (cpu)
            if let Some(i) = t.iter().position(|x| *x == "/") {
                cpu = t.get(i + 1).and_then(|x| x.parse().ok());
            }
        }
    }
    (rounds, mr, mc, pr, rr, cpu)
}

/// Run msolve on `sys`. `workdir` receives the input file; the output basis is read from the `-o` file.
pub fn run(sys: &Sys, workdir: &str, tag: &str, timeout_s: u64, vmem_kib: u64) -> Tele {
    let text = sys.msolve_text();
    let hash = sha256_hex(text.as_bytes());
    let inp = format!("{workdir}/{tag}.ms");
    let outp = format!("{workdir}/{tag}.out");
    let logp = format!("{workdir}/{tag}.log");
    fs::write(&inp, &text).expect("write msolve input");
    let _ = fs::remove_file(&outp);
    let logf = fs::File::create(&logp).expect("log");
    let t0 = Instant::now();
    let cmd = format!("ulimit -v {vmem_kib}; exec msolve -g 2 -v 2 -t 1 -f '{inp}' -o '{outp}'");
    let mut child = Command::new("sh").arg("-c").arg(cmd).stdout(Stdio::from(logf)).stderr(Stdio::null()).spawn().expect("spawn msolve");
    let tele = loop {
        match child.try_wait() {
            Ok(Some(st)) => {
                let wall = t0.elapsed().as_secs_f64();
                let stdout = fs::read_to_string(&logp).unwrap_or_default();
                let basis = fs::read_to_string(&outp).unwrap_or_default();
                let (rounds, mr, mc, pr, rr, cpu) = parse_stdout(&stdout);
                let max_deg = rounds.iter().map(|r| r.deg).max().unwrap_or(0);
                let nnz: f64 = rounds.iter().map(|r| r.rows as f64 * r.cols as f64 * r.dens).sum();
                let b = basis.trim();
                let unsat = b.lines().any(|l| l.trim() == "[1]:" || l.trim() == "[1]");
                let ok = st.success() && stdout.contains("msolve overall time") && b.ends_with(':') || unsat;
                let status = if !st.success() || !ok { "error" } else if unsat { "unsat" } else { "sat" };
                let note = if status == "error" { format!("exit={:?}; stdout tail: {}", st.code(), stdout.lines().rev().take(3).collect::<Vec<_>>().join(" | ")) } else { String::new() };
                break Tele { status: status.into(), rounds, max_deg, max_rows: mr, max_cols: mc, pairs_red: pr, rows_red: rr, cpu_s: match cpu { Some(c) if c >= 0.02 => c, _ => wall }, wall_s: wall, nnz_sum: nnz, nvars: sys.names.len(), neqs: sys.eqs.len(), max_in_deg: sys.max_in_deg(), input_sha256: hash.clone(), note };
            }
            Ok(None) => {
                if t0.elapsed() > Duration::from_secs(timeout_s) {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Tele::timeout(sys, t0.elapsed().as_secs_f64(), hash.clone());
                }
                std::thread::sleep(Duration::from_millis(4));
            }
            Err(e) => {
                let mut t = Tele::timeout(sys, 0.0, hash.clone());
                t.status = "error".into();
                t.note = e.to_string();
                break t;
            }
        }
    };
    let _ = fs::remove_file(&outp);
    let _ = fs::remove_file(&logp);
    if tele.status == "error" || std::env::var("QRS_KEEP_INPUT").is_err() {
        // inputs are reproducible from the cell key (replay); keep only errors
        if tele.status != "error" {
            let _ = fs::remove_file(&inp);
        }
    }
    tele
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_sample() {
        let out = "  3       1       1       2 x 4          62.50%        1 new       0 zero         0.00 | 0.00         \n  4       1       1       4 x 5          50.00%        0 new       1 zero         0.00 | 0.00\nmax. matrix data                  3 x 7 (38.095%)\n#pairs reduced                    2\n#rows reduced                     7\nmsolve overall time           0.01 sec (elapsed) /  0.02 sec (cpu)\n";
        let (r, mr, mc, pr, rr, cpu) = parse_stdout(out);
        assert_eq!(r.len(), 2);
        assert_eq!((r[0].deg, r[0].rows, r[0].cols, r[1].zero), (3, 2, 4, 1));
        assert_eq!((mr, mc, pr, rr), (3, 7, 2, 7));
        assert_eq!(cpu, Some(0.02));
    }
}
