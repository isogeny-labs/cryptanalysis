use qrs_tower::exp::*;
use qrs_tower::json::*;
use std::collections::HashMap;

fn usage() -> ! {
    eprintln!(
        "qrs-tower <cmd> [--key value ...]\n\
         cmd: cell | bijection | staircase | holdout | bilinear | rho | p256-probe | summarize | svg | replay\n\
         common: --out DIR (data dir, default data) --work DIR --timeout S --reps N --budget S --vmem KIB\n\
         cell: --inst K1|D1|K3 --m M --t T --arm pkm|bil|expE|sharedF|quad|split1|split2 [--rank 0] [--target unsat|sat]"
    );
    std::process::exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
    }
    let cmd = args[1].clone();
    let mut kv: HashMap<String, String> = HashMap::new();
    let mut i = 2;
    while i + 1 < args.len() {
        kv.insert(args[i].trim_start_matches("--").to_string(), args[i + 1].clone());
        i += 2;
    }
    let get = |k: &str, d: &str| kv.get(k).cloned().unwrap_or_else(|| d.to_string());
    let out = get("out", "data");
    let work = get("work", &format!("/tmp/qrs-work-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::create_dir_all(&work).unwrap();
    let o = Opts { work: work.clone(), timeout: get("timeout", "60").parse().unwrap(), reps: get("reps", "3").parse().unwrap(), vmem_kib: get("vmem", "4194304").parse().unwrap(), cell_budget_s: get("cell-budget", "240").parse().unwrap() };
    let budget: f64 = get("budget", "14400").parse().unwrap();
    match cmd.as_str() {
        "cell" => {
            let ins = inst(&get("inst", "K1"));
            let (m, t): (usize, u32) = (get("m", "2").parse().unwrap(), get("t", "3").parse().unwrap());
            let spec = Spec { inst: Box::leak(get("inst", "K1").into_boxed_str()), m, t, arms: vec![Box::leak(get("arm", "expE").into_boxed_str())], rank: get("rank", "0").parse().unwrap(), phase: "adhoc" };
            let _ = ins;
            run_specs(&[spec], &format!("{out}/cell.jsonl"), &o, budget, "cell");
            println!("{}", std::fs::read_to_string(format!("{out}/cell.jsonl")).unwrap().lines().last().unwrap_or(""));
        }
        "bijection" => bijection(&format!("{out}/bijection.jsonl"), &o),
        "staircase" => run_specs(&dev_specs(), &format!("{out}/staircase.jsonl"), &o, budget, "staircase"),
        "holdout" => run_specs(&holdout_specs(), &format!("{out}/holdout.jsonl"), &o, budget, "holdout"),
        "bilinear" => run_specs(&bilinear_specs(), &format!("{out}/bilinear.jsonl"), &o, budget, "bilinear"),
        "rho" => rho_panel(&format!("{out}/rho.jsonl"), &["K1", "D1", "K3"]),
        "p256-probe" => {
            // NIST P-256 prime: msolve is asked for a one-equation system over it; the receipt records the refusal or acceptance.
            let p = "115792089210356248762697446949407573530086143415290314195533631308867097853951";
            let txt = format!("x\n{p}\nx^2-3\n");
            let f = format!("{work}/p256.ms");
            std::fs::write(&f, txt).unwrap();
            let r = std::process::Command::new("msolve").args(["-g", "2", "-v", "0", "-t", "1", "-f", &f, "-o", &format!("{work}/p256.out")]).output().unwrap();
            let j = obj(vec![
                ("exp", s("p256-probe")),
                ("prime_decimal", s(p)),
                ("exit_code", n(r.status.code().unwrap_or(-1) as f64)),
                ("stdout", s(&String::from_utf8_lossy(&r.stdout))),
                ("stderr", s(&String::from_utf8_lossy(&r.stderr))),
                ("output_file_exists", J::Bool(std::path::Path::new(&format!("{work}/p256.out")).exists())),
            ]);
            std::fs::write(format!("{out}/p256-probe.json"), j.to_string()).unwrap();
            println!("{}", j.to_string());
        }
        "summarize" => {
            let j = summarize(&out);
            std::fs::write(get("results", "results-summary.json"), j.to_string()).unwrap();
            let p1 = j.get("p1").unwrap();
            println!("P1 pass={} agree {}/{}", p1.gb("pass"), p1.gn("agree"), p1.gn("total"));
            let p2 = j.get("p2").unwrap();
            println!("P2 dev {}/{} holdout {}/{} falsifier_fired={}", p2.gn("dev_ok"), p2.gn("dev_counted"), p2.gn("holdout_ok"), p2.gn("holdout_counted"), p2.gb("falsifier_fired"));
            let p4 = j.get("p4").unwrap();
            println!("P4 bil slower {}/{}", p4.gn("bil_slower_cells"), p4.gn("cells_compared"));
        }
        "svg" => std::fs::write(get("svg", "report.svg"), svg(&out)).unwrap(),
        "replay" => {
            let mut tot = (0, 0);
            for f in ["bijection", "staircase", "holdout", "bilinear"] {
                let p = format!("{out}/{f}.jsonl");
                if std::path::Path::new(&p).exists() {
                    let (a, b) = replay(&p);
                    println!("replay {f}: input hashes match {a}, mismatch {b}");
                    tot = (tot.0 + a, tot.1 + b);
                }
            }
            if tot.1 > 0 {
                std::process::exit(1);
            }
        }
        _ => usage(),
    }
}
