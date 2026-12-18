//! ECC2K-130 CLI for the Zhang L[1/2] elliptic-net `Omega` indicator.
//!
//! `ca-ecc2k130-l12 --demo-known-multiple 3` loads the exact public
//! ECC2K-130 curve (`F_{2^131}`, `y^2+xy=x^3+1`, prime subgroup order
//! `68056473...129`), forms Q=[3]G, and checks the exact `Omega` indicator.
//!
//! `ca-ecc2k130-l12 --probe <decimal-i>` evaluates `Omega((i,-1))` on the
//! published ECC2K-130 challenge target.  A nonzero value proves
//! `[i]G = Q`; zero says nothing until the full sphere evaluator is used.

use clap::Parser;
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12::{
    ecc2k130_curve, ecc2k130_mul, ecc2k130_schedule, ecc2k130_target, Ecc2k130Omega,
};
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_gpu_e2e::run_zhang_gpu_e2e_verification;
use num_bigint::{BigInt, BigUint};
use std::str::FromStr;

#[derive(Parser, Debug)]
#[command(name = "ca-ecc2k130-l12")]
#[command(about = "ECC2K-130 elliptic-net Omega indicator and Zhang L[1/2] GPU e2e driver")]
struct Cli {
    /// Print the exact public profile and the Section 4.1 schedule.
    #[arg(long)]
    profile: bool,
    /// Check the Omega indicator on Q = [k]G (known multiple, not the target).
    #[arg(long)]
    demo_known_multiple: Option<u64>,
    /// Evaluate Omega((i,-1)) on the published ECC2K-130 target, i decimal.
    #[arg(long)]
    probe: Option<String>,
    /// Run the full end-to-end non-enumerative Zhang GPU / shared-kernel verification suite.
    #[arg(long)]
    gpu_e2e_verify: bool,
}

fn main() {
    let cli = Cli::parse();
    let kc = ecc2k130_curve().expect("exact ECC2K-130 public profile");
    let schedule = ecc2k130_schedule();
    println!(
        "ECC2K-130: y^2+xy=x^3+1 over F_2^{}, #E={}, ell={}",
        kc.n, kc.group_order, kc.subgroup_order
    );
    println!("Section 4.1 schedule: {schedule:?}");

    if let Some(k) = cli.demo_known_multiple {
        let g = kc.curve.generator.clone();
        let q = ecc2k130_mul(&kc, &g, &BigUint::from(k));
        assert!(!q_is_infinity(&q), "Q = [k]G must be finite");
        let mut omega = Ecc2k130Omega::new(&kc, g, q);
        let i = BigInt::from(k);
        let w_zero = omega.net_value(&i).is_zero();
        let om = omega.omega_search(&i);
        println!("known multiple k={k}: W_(k,-1) zero={w_zero}, Omega nonzero={}", !om.is_zero());
        if k > 1 {
            let before = omega.omega_search(&BigInt::from(k - 1));
            println!("control i=k-1: Omega nonzero={}", !before.is_zero());
        }
    }

    if let Some(ref s) = cli.probe {
        let i = BigInt::from_str(s).expect("decimal integer i");
        let target = ecc2k130_target(&kc).expect("published ECC2K-130 target");
        let g = kc.curve.generator.clone();
        let mut omega = Ecc2k130Omega::new(&kc, g, target);
        let om = omega.omega_search(&i);
        println!(
            "challenge target probe i={i}: Omega nonzero={} (nonzero iff [i]G=Q)",
            !om.is_zero()
        );
    }

    if cli.gpu_e2e_verify {
        let rep = run_zhang_gpu_e2e_verification().expect("Zhang GPU e2e verification failed");
        println!(
            "Zhang GPU e2e verification: execution_mode={}, cuda_devices={}, solved_cases={:?}, absent_controls={}, 1d_match={}, 2d_f64={}, 2d_dyadic={}, 2d_direct={}, aa_replay_identical={}, ecc2k130_stage_ok={}",
            rep.provenance.execution_mode,
            rep.provenance.cuda_device_count,
            rep.solved_cases,
            rep.absent_controls_verified,
            rep.section5_to_7_1d_f64_match,
            rep.section5_to_7_2d_f64_hex,
            rep.section5_to_7_2d_dyadic_hex,
            rep.section5_to_7_2d_direct_hex,
            rep.aa_replay_identical,
            rep.ecc2k130_stage_ok
        );
    }

    if !cli.profile && cli.demo_known_multiple.is_none() && cli.probe.is_none() && !cli.gpu_e2e_verify {
        println!("Use --profile, --demo-known-multiple K, --probe I, or --gpu-e2e-verify.");
    }
}

fn q_is_infinity(p: &cryptanalysis_suite::binary_ecc::curve::BinaryPoint) -> bool {
    matches!(p, cryptanalysis_suite::binary_ecc::curve::BinaryPoint::Infinity)
}
