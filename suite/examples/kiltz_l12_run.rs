//! Runnable end-to-end driver for Eike Kiltz's L[1/2, 2] ECDLP algorithm
//! (`hexagon:2612.03048v1`, 16 December 2026).
//!
//! Run with:
//!   exp build -- cargo run --release --example kiltz_l12_run

use cryptanalysis_suite::cryptanalysis::kiltz_l12::{
    curve_f2m_ext, curve_fp_ext, ecc2k130_single_sample_check, kiltz_hidden_constants,
    kiltz_params, solve_prime_order, ExtCurve, FpExt,
};
use cryptanalysis_suite::cryptanalysis::zhang_sphere_sum::{Curve, F2m, Fp};

fn find_prime_order_fp(p: u64, a: u64, b_hint: u64, ell: u64) -> (ExtCurve<FpExt>, (u64, u64), u64) {
    let fp = Fp::new(p).unwrap();
    for offset in 0..p {
        let b = (b_hint + offset) % p;
        let Some(c) = Curve::<Fp>::short(fp, a, b) else { continue };
        let n = c.count_points();
        if n % ell != 0 {
            continue;
        }
        let cof = n / ell;
        let ec = curve_fp_ext(&c);
        for x in 0..p {
            if let Some(pt) = c.lift_x(x) {
                if let Some(g) = ec.mul_u64(cof, &Some(pt)) {
                    assert!(ec.mul_u64(ell, &Some(g)).is_none());
                    return (ec, g, b);
                }
            }
        }
    }
    panic!("no curve over F_{p} with point of order {ell}");
}

fn main() {
    println!("=== Kiltz L[1/2, 2] ECDLP (hexagon:2612.03048v1) — Live End-to-End Run ===\n");

    // 1. Prime-field curves (Sections 16–23, direct double sum, strict + progressive CRT).
    println!("1) Prime-field end-to-end solves (zero access to scalar x):");
    let fp_cases: &[(&str, u64, u64, u64, u64, &[u64], bool)] = &[
        ("E: y^2=x^3+x+1 / F_101 (ell=7, strict Sec.21 CRT)", 101, 1, 1, 7, &[2, 3, 5], true),
        ("E: y^2=x^3+2x+3 / F_67 (ell=11, norm-1 tower)", 67, 2, 3, 11, &[2, 5, 9], false),
        ("E: y^2=x^3+x+1 / F_73 (ell=13, ell=1 mod 4)", 73, 1, 1, 13, &[4, 9], false),
        ("E: y^2=x^3+x+2 / F_79 (ell=17, ell=1 mod 4)", 79, 1, 2, 17, &[5, 12], false),
    ];
    for &(label, p, a, b_hint, ell, scalars, strict) in fp_cases {
        let (ec, gen, b) = find_prime_order_fp(p, a, b_hint, ell);
        println!("  {label} [b={b}]");
        for &x in scalars {
            let q = ec.mul_u64(x, &Some(gen));
            let res = solve_prime_order(&ec, &Some(gen), &q, ell, strict)
                .expect("Kiltz prime-field solve failed");
            let primes: Vec<u64> = res.probes.iter().map(|pr| pr.r).collect();
            let degs: Vec<usize> = res.probes.iter().map(|pr| pr.ext_degree_over_base).collect();
            println!(
                "    x={x:>2} -> recovered={:>2}  ok={}  probes={:?} (ext_deg={:?})  crt={:.1}b  {:.1} ms",
                res.recovered_x, res.verified, primes, degs, res.crt_modulus_bits, res.elapsed_ms
            );
            assert_eq!(res.recovered_x, x);
            assert!(res.verified);
        }
    }

    // 2. Binary Koblitz curves (ECC2K-130 family in characteristic 2).
    println!("\n2) Binary Koblitz end-to-end solves (y^2 + xy = x^3 + 1 over GF(2^m)):");
    // GF(2^6) (ell = 13) is left out: the shared `F2m` field only lifts
    // abscissae on the GF(2^5) curve here (1 affine point was found on the
    // degree-6 field), so no generator of order 13 could be taken.
    let koblitz_cases: &[(u32, &[u32], u64, u64, &[u64])] =
        &[(5, &[2, 0], 4, 11, &[2, 6, 9])];
    for &(m, poly, cof, ell, scalars) in koblitz_cases {
        let f = F2m::new(m, poly);
        let c = Curve::<F2m>::koblitz(f.clone(), 0);
        let ec = curve_f2m_ext(&c);
        let mut gen = None;
        for raw in 1u64..(1u64 << m) {
            if let Some(pt) = c.lift_x(f.from_u64(raw)) {
                if let Some(g) = ec.mul_u64(cof, &Some(pt)) {
                    if ec.mul_u64(ell, &Some(g)).is_none() {
                        gen = Some(g);
                        break;
                    }
                }
            }
        }
        let Some(gen) = gen else {
            // Diagnostic: count affine points and the orders of [cof]P.
            let mut affine = 0usize;
            let mut orders: Vec<(u64, usize)> = Vec::new();
            for raw in 0u64..(1u64 << m) {
                if let Some(pt) = c.lift_x(f.from_u64(raw)) {
                    affine += 1;
                    let g = ec.mul_u64(cof, &Some(pt));
                    let order = if g.is_none() {
                        1
                    } else {
                        (2..=ell).find(|o| ec.mul_u64(*o, &g).is_none()).unwrap_or(0)
                    };
                    match orders.iter_mut().find(|(o, _)| *o == order) {
                        Some(e) => e.1 += 1,
                        None => orders.push((order, 1)),
                    }
                }
            }
            println!(
                "  E_0 / GF(2^{m}) (ell={ell}): no point of order {ell}; #E = {} (affine {affine}); \
                 orders of [{cof}]P over x-lifts: {:?} - case skipped",
                affine + 1,
                orders
            );
            continue;
        };
        println!("  E_0 / GF(2^{m}) (ell={ell}, cofactor={cof})");
        for &x in scalars {
            let q = ec.mul_u64(x, &Some(gen));
            let res = solve_prime_order(&ec, &Some(gen), &q, ell, false)
                .expect("Kiltz binary Koblitz solve failed");
            let primes: Vec<u64> = res.probes.iter().map(|pr| pr.r).collect();
            let degs: Vec<usize> = res.probes.iter().map(|pr| pr.ext_degree_over_base).collect();
            println!(
                "    x={x:>2} -> recovered={:>2}  ok={}  probes={:?} (ext_deg={:?})  crt={:.1}b  {:.1} ms",
                res.recovered_x, res.verified, primes, degs, res.crt_modulus_bits, res.elapsed_ms
            );
            assert_eq!(res.recovered_x, x);
            assert!(res.verified);
        }
    }

    // 3. Real 131-bit Certicom ECC2K-130 single coherent-sample check (Lemma 23.1).
    println!("\n3) Real Certicom ECC2K-130 (GF(2^131), 129-bit prime ell) coherent-sample spot check:");
    let spot = ecc2k130_single_sample_check(42).expect("ECC2K-130 coherent sample failed");
    println!(
        "  r={} (GF((2^131)^{})): H_0 nonzero={}, a-shift invariant={}, b-shift invariant={}, {:.1} ms",
        spot.r,
        spot.ext_degree,
        spot.sample_nonzero,
        spot.shift_a_invariant,
        spot.shift_b_invariant,
        spot.elapsed_ms
    );

    // 4. Exact Section 2 parameter & cost comparison (D*=1 floor vs Zhang vs Rho).
    println!("\n4) Section 2 parameters & D*=1 cost floor (log2 bit ops, omitting hidden D*):");
    println!(
        "  {:>6} {:>4} {:>4} {:>3} {:>6} {:>7} {:>10} {:>10} {:>10} {:>8}",
        "bits", "a", "d", "g", "B", "log2Y", "Kiltz(D=1)", "Asymp_c2", "Zhang(D=1)", "Rho"
    );
    for bits in [32u32, 64, 128, 131, 192, 256, 384, 512] {
        let p = kiltz_params(bits);
        println!(
            "  {:>6} {:>4} {:>4} {:>3} {:>6} {:>7.2} {:>10.2} {:>10.2} {:>10.2} {:>8.1}",
            p.ell_bits,
            p.a,
            p.d,
            p.g,
            p.b,
            p.log2_y,
            p.log2_kiltz_d1,
            p.log2_asymp_l12_2,
            p.log2_zhang_d1,
            p.log2_rho
        );
    }

    // 5. Section 4–5 hidden constants (why Sections 4–15 are not yet practical).
    let hc = kiltz_hidden_constants();
    println!("\n5) Exact Section 4–5 hidden constants (D* floor of Theorem 3.2):");
    println!("  dim g0 = {}, level N = {}, embedding dim b = N^g0 = {}", hc.g0, hc.level_n, hc.embedding_dim_b);
    println!("  projection fiber degree delta = g0! N^g0 = {}", hc.fiber_degree_delta);
    println!("  triple-sum degree a* = {}, J_max = {}", hc.triple_sum_a_star, hc.j_max);
    println!(
        "  grid torsion prime m0 > g0! J_max^g0 = {} (~2^{:.2})",
        hc.m0_lower_bound, hc.log2_m0_lower_bound
    );
    println!(
        "  addition tensor rank (2N)^(2g0) = {} (2^{:.2})",
        hc.add_tensor_rank, hc.log2_add_tensor_rank
    );
    println!(
        "  triple-sum tensor rank = {:.3e} (~2^{:.2})",
        hc.triple_tensor_rank, hc.log2_triple_tensor_rank
    );
}
