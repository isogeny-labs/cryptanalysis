//! Cross-check the suite's net against the commit's reference implementation.
//!
//! The reference is `experiments/ec-dlog-sqrt12/check_net.py`; its net
//! values for the F_47 example are:
//!
//!   one base (P,)   W((n,)) for n = 0..8 : 0 1 28 22 1 24 42 32 9
//!   two bases (P,Q) W((a,b)) for a = 0..3, b = 0..3:
//!     a=0: 0 1 36 35
//!     a=1: 1 1 25 21
//!     a=2: 28 46 44 0
//!     a=3: 22 31 32 10
//!
//! If these agree, the suite's net is the paper's net and the polar
//! identity must hold; if they do not, the residual seen in the gate
//! search is an artefact of the suite's net, not of the convention.

use crate::cryptanalysis::ecdlp_l12::{Curve, Fp, Net1, Net2, Point};

#[test]
fn net_values_against_the_commit_reference() {
    let p = 47u64;
    let curve = Curve::new(p, 44, 33, 28, 0, 0);
    let pt_p = Point::Affine {
        x: Fp::new(p, 0),
        y: Fp::new(p, 0),
    };
    let pt_q = Point::Affine {
        x: Fp::new(p, 26),
        y: Fp::new(p, 43),
    };
    let mut net1 = Net1::new(&curve, pt_p);
    let mut net2 = Net2::new(&curve, pt_p, pt_q);

    let want_one: Vec<u64> = vec![0, 1, 28, 22, 1, 24, 42, 32, 9];
    let got_one: Vec<u64> = (0..9).map(|n| net1.w(n).v).collect();
    println!("one base  rust: {:?}", got_one);
    println!("one base  ref : {:?}", want_one);
    assert_eq!(got_one, want_one, "the one-base net differs from the reference");

    let want_two: Vec<Vec<u64>> = vec![
        vec![0, 1, 36, 35],
        vec![1, 1, 25, 21],
        vec![28, 46, 44, 0],
        vec![22, 31, 32, 10],
    ];
    for a in 0..4i64 {
        let got: Vec<u64> = (0..4).map(|b| net2.w(a, b).v).collect();
        println!("two bases a={} rust: {:?}", a, got);
        assert_eq!(got, want_two[a as usize], "the two-base net differs at a={}", a);
    }
}
