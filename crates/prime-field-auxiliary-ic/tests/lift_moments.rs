//! Exact checks of LiftMoments.lean over every smooth shift of the F127 family.
use prime_field_auxiliary_ic::{Backend, CubicTorusBase, Curve, Error, FactorBase};
use std::collections::BTreeSet;

const P: u64 = 127;
const Q: i64 = P as i64;

#[derive(Clone, Copy, Debug)]
enum Family {
    Split(u32),
    NormOne(u8),
    Empty,
}

fn power(x: u64, n: u32) -> u64 {
    (0..n).fold(1, |a, _| a * x % P)
}

fn level(x: u64) -> u64 {
    (x * x * x + (P - 3) * x) % P
}

fn character(x: u64) -> i64 {
    match power(x, 63) {
        0 => 0,
        1 => 1,
        126 => -1,
        _ => unreachable!(),
    }
}

impl Family {
    fn traces(self) -> Vec<u64> {
        match self {
            Self::Split(n) => (1..P)
                .filter(|&z| power(z, n) == 1)
                .map(|z| (z + power(z, n - 1)) % P)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            Self::NormOne(depth) => (0..P)
                .filter(|&x| (0..depth).fold(x, |t, _| (t * t + P - 2) % P) == 2)
                .collect(),
            Self::Empty => Vec::new(),
        }
    }

    fn width(self, curve: Curve<7>, xs: &[u64], twist: bool) -> i64 {
        // Independent reference: enumerate canonical ordinates, including zero.
        let expected: Vec<_> = xs
            .iter()
            .filter_map(|&x| (0..=P / 2).find_map(|y| curve.point(x, y).ok()))
            .collect();
        let built = match self {
            // An odd-order trace set need not be closed under x -> -x.
            Self::Split(n) if twist && n % 2 != 0 => FactorBase::without_maps(curve, xs),
            Self::Split(n) => CubicTorusBase::build(curve, n, false).map(|t| t.base),
            Self::NormOne(depth) => FactorBase::torus_subgroup(curve, depth, None, Backend::Scalar),
            Self::Empty => {
                assert!(expected.is_empty() && xs.is_empty());
                return 0;
            }
        };
        match built {
            Ok(base) => {
                assert_eq!(base.raw_root_count(), xs.len());
                assert_eq!(base.representatives(), expected, "{self:?} {curve:?}");
                base.representatives().len() as i64
            }
            Err(Error::Invalid("factor base contains no rational target points")) => {
                assert!(expected.is_empty(), "{self:?} {curve:?}");
                0
            }
            Err(error) => panic!("{self:?} {curve:?}: {error}"),
        }
    }
}

// Scale the five sums by 2,2,4,4,4 to check the integer identities without division.
fn contribution(a: i64, b: i64) -> [i64; 5] {
    [2 * a, 2 * b, 4 * a * a, 4 * b * b, 4 * a * b]
}

fn predicted(xs: &[u64]) -> [i64; 5] {
    let n = xs.len() as i64;
    let mut collisions = 0;
    let mut bias = 0;
    for &x in xs {
        for &y in xs {
            collisions += i64::from(level(x) == level(y));
            bias += character((level(x) + P - level(y)) % P);
        }
    }
    let first = n * (Q + 1);
    let second = (Q + 1) * (n * n + collisions);
    let cross = (Q + 3) * n * n - (Q - 1) * collisions;
    let mut totals = [first, first, second + 2 * bias, second - 2 * bias, cross];
    // Singular shifts are valid character sums but invalid curve constructors.
    for b in [2, P - 2] {
        let width = |scale: u64| {
            xs.iter()
                .filter(|&&x| character(scale * (level(x) + b) % P) >= 0)
                .count() as i64
        };
        let correction = contribution(width(1), width(P - 1));
        for (total, term) in totals.iter_mut().zip(correction) {
            *total -= term;
        }
    }
    totals
}

#[test]
fn all_smooth_curve_and_aligned_twist_moments() {
    let split = [3, 6, 9, 18, 21, 42, 63, 126].map(Family::Split);
    let norm_one = (1..=7).map(Family::NormOne);
    for family in split.into_iter().chain(norm_one).chain([Family::Empty]) {
        let xs = family.traces();
        let mut aligned: Vec<_> = xs.iter().map(|x| (P - x) % P).collect();
        aligned.sort_unstable();
        let mut totals = [0; 5];
        let mut shifts = 0;
        let mut empty = [0; 2];
        for b in 0..P {
            let curve = Curve::<7>::new(P - 3, b);
            if b == 2 || b == P - 2 {
                assert!(curve.is_err());
                continue;
            }
            let curve = curve.unwrap();
            let twist = curve.quadratic_twist(P - 1).unwrap();
            let original = family.width(curve, &xs, false);
            let opposite = family.width(twist, &aligned, true);
            let zeros = xs.iter().filter(|&&x| (level(x) + b) % P == 0).count();
            assert_eq!(
                original + opposite,
                (xs.len() + zeros) as i64,
                "{family:?} b={b}"
            );
            for (sum, term) in totals.iter_mut().zip(contribution(original, opposite)) {
                *sum += term;
            }
            shifts += 1;
            empty[0] += usize::from(original == 0);
            empty[1] += usize::from(opposite == 0);
        }
        assert_eq!(shifts, 125);
        assert_eq!(totals, predicted(&xs), "{family:?}");
        let [a, b, aa, bb, ab] = totals;
        println!(
            "{family:?} n={} sums={:?} empty={empty:?}",
            xs.len(),
            [a / 2, b / 2, aa / 4, bb / 4, ab / 4]
        );
    }
}
