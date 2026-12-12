//! Independent Rust cross-check of the M31/E2/M61 lab curves, using the lab's own
//! committed arithmetic (crates/prime-field-auxiliary-ic, Curve<B> over F_(2^B-1)).
//!
//! Curve parameters and frozen targets come from
//! experiments/prime-field-auxiliary-ic/m34-and-3arm-20261119/protocol_and_targets.json
//! (sha256 5aa4f11447fd3f9a94142c4cf0fb1e2591f4ccb2a853d6539d1efc2a9f6d448d).
//!
//! Checks per curve: generator on curve, [n]G = O, [N]G = O for the full order N,
//! and every frozen public target on its curve.

use prime_field_auxiliary_ic::Curve;

fn main() {
    let mut failures = 0usize;
    let mut checks = 0usize;

    macro_rules! check {
        ($ok:expr, $($arg:tt)*) => {{
            checks += 1;
            if $ok {
                println!("ok   {}", format!($($arg)*));
            } else {
                failures += 1;
                println!("FAIL {}", format!($($arg)*));
            }
        }};
    }

    // ---- M31: E1 over F_(2^31-1), y^2 = x^3 + 2x + 14, n = 2147505293, G = (1, 814455902)
    {
        let c = Curve::<31>::new(2, 14).expect("M31 model");
        check!(c.modulus() == 2147483647, "M31 modulus is 2^31-1");
        let g = c.point(1, 814455902);
        check!(g.is_ok(), "M31 generator (1, 814455902) is on the curve");
        let g = g.unwrap();
        check!(c.mul(Some(g), 2147505293).unwrap().is_none(), "M31 [n]G = O (n = 2147505293)");
        check!(c.mul(Some(g), 1).unwrap().is_some(), "M31 [1]G is not O");
        for (id, (x, y)) in [
            ("E1_T0", (182009950u64, 915165506u64)),
            ("E1_T1", (769631297, 926203049)),
            ("E1_T2", (40032865, 146124178)),
            ("E1_T3", (906269628, 512128678)),
            ("E1_T4", (792897421, 139066788)),
        ] {
            check!(c.contains(c.point(x, y).ok()), "M31 frozen target {} on curve", id);
        }
    }

    // ---- E2: secondary 31-bit curve, y^2 = x^3 + 2x + 36, n = 2147506201, G = (5, 981327015)
    {
        let c = Curve::<31>::new(2, 36).expect("E2 model");
        let g = c.point(5, 981327015);
        check!(g.is_ok(), "E2 generator (5, 981327015) is on the curve");
        let g = g.unwrap();
        check!(c.mul(Some(g), 2147506201).unwrap().is_none(), "E2 [n]G = O (n = 2147506201)");
        for (id, (x, y)) in [
            ("E2_T0", (2141204504u64, 948917377u64)),
            ("E2_T1", (96005614, 998730309)),
        ] {
            check!(c.contains(c.point(x, y).ok()), "E2 frozen target {} on curve", id);
        }
    }

    // ---- M61: E61 over F_(2^61-1), y^2 = x^3 + 3, n = 157632877033, cofactor 14627932
    {
        let c = Curve::<61>::new(0, 3).expect("M61 model");
        check!(c.modulus() == 2305843009213693951, "M61 modulus is 2^61-1");
        let g = c.point(78862349111012854, 1899276942447683421);
        check!(g.is_ok(), "M61 generator is on the curve");
        let g = g.unwrap();
        let n: u64 = 157632877033;
        let cofactor: u64 = 14627932;
        check!(c.mul(Some(g), n).unwrap().is_none(), "M61 [n]G = O (n = 157632877033)");
        let full_order: u64 = 2305843006203085756; // N = n * cofactor, pinned by the Hasse interval
        check!(full_order == n.checked_mul(cofactor).expect("N = n*cofactor fits u64"),
               "M61 full order N = n*cofactor = {}", full_order);
        check!(c.mul(Some(g), full_order).unwrap().is_none(), "M61 [N]G = O (N = {})", full_order);
        check!(c.contains(c.point(2302447294111890504, 1672426170730944676).ok()),
               "M61 frozen target E61_T0 on curve");
    }

    println!("\n{} checks, {} failures", checks, failures);
    if failures > 0 {
        std::process::exit(1);
    }
}
