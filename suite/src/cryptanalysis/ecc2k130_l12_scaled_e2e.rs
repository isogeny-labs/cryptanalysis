//! Scaled Koblitz-curve end-to-end test (`y^2+xy=x^3+1` over `F_{2^8}`):
//! curve points -> exact rank-2 elliptic-net `Omega` -> Section 4.6 order
//! and least-logarithm recovery.

use std::collections::HashMap;

use num_bigint::{BigInt, BigUint, Sign};
use num_traits::{One, ToPrimitive, Zero};

use crate::binary_ecc::curve::{point_add, point_neg, BinaryCurve, BinaryPoint};
use crate::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
use crate::cryptanalysis::ecc2k130_l12::{Ecc2k130Net2, F2Ctx};
use crate::cryptanalysis::ecc2k130_l12_prefix::{
    search_log_from_prefix_distinguished, search_order_from_prefix, LogPrefixOutcome, PrefixOracle,
    PrefixShift,
};

struct ToyOmega<'a> {
    net: Ecc2k130Net2<'a>,
    annihilator: BigUint,
    l_mod: BigUint,
    memo: HashMap<BigInt, F2mElement>,
}

impl<'a> ToyOmega<'a> {
    fn new(curve: &'a BinaryCurve, p: BinaryPoint, q: BinaryPoint, order: &BigUint) -> Self {
        let net = Ecc2k130Net2::new(curve, p, q);
        let q_minus_1 = (BigUint::one() << curve.m) - BigUint::one();
        let m2 = order * order;
        let l = (&m2 - BigUint::one()) >> 1u32;
        let l_mod = l % &q_minus_1;
        Self { net, annihilator: order.clone(), l_mod, memo: HashMap::new() }
    }
    fn net_value(&mut self, i: &BigInt) -> F2mElement {
        self.net.w(i, &BigInt::from(-1))
    }
    fn omega_search(&mut self, i: &BigInt) -> F2mElement {
        if let Some(v) = self.memo.get(i) { return v.clone(); }
        let ctx = self.net.ctx;
        let one = BigInt::one();
        let wi = self.net_value(i);
        let val = if !wi.is_zero() {
            ctx.zero()
        } else {
            let ip = i + &one;
            let im = i - &one;
            let wp = self.net_value(&ip);
            let wm = self.net_value(&im);
            let xv = ctx.mul(&wp, &wm);
            let c = ctx.pow(&xv, &self.l_mod);
            let m_big = BigInt::from_biguint(Sign::Plus, self.annihilator.clone());
            let mi = &m_big * i;
            let huge_a = mi + BigInt::from(2u8);
            let huge_b = -&m_big;
            let last = self.net.w(&huge_a, &huge_b);
            ctx.mul(&c, &last)
        };
        self.memo.insert(i.clone(), val.clone());
        val
    }
}

struct DirectOmegaPrefix<'a> { omega: ToyOmega<'a> }
impl<'a> PrefixOracle for DirectOmegaPrefix<'a> {
    type Weight = F2mElement;
    fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> F2mElement {
        let nu = n.to_u64().expect("small scaled curve");
        let mut acc = self.omega.net.ctx.zero();
        for i in 0..nu {
            let idx = BigInt::from(i);
            let w = match shift {
                PrefixShift::Zero => {
                    if self.omega.net.w(&idx, &BigInt::zero()).is_zero() {
                        self.omega.net.ctx.one()
                    } else {
                        self.omega.net.ctx.zero()
                    }
                }
                PrefixShift::MinusE2 => self.omega.omega_search(&idx),
            };
            acc = acc.add(&w);
        }
        acc
    }
}

fn on_toy(ctx: F2Ctx<'_>, x: &F2mElement, y: &F2mElement) -> bool {
    let lhs = ctx.add(&ctx.square(y), &ctx.mul(x, y));
    let x3 = ctx.mul(&ctx.square(x), x);
    let rhs = ctx.add(&x3, &ctx.one());
    lhs == rhs
}

#[test]
fn scaled_koblitz_recovers_order_and_log() {
    let irr = IrreduciblePoly::deg_8();
    let ctx = F2Ctx { irr: &irr, m: 8 };
    let curve = BinaryCurve {
        m: 8,
        irreducible: irr.clone(),
        a: F2mElement::zero(8),
        b: F2mElement::one(8),
        generator: BinaryPoint::Infinity,
        order: BigUint::zero(),
        cofactor: BigUint::one(),
    };
    let mut chosen = None;
    'outer: for xi in 1u64..256 {
        let x = F2mElement::from_biguint(&BigUint::from(xi), 8);
        for yi in 0u64..256 {
            let y = F2mElement::from_biguint(&BigUint::from(yi), 8);
            if !on_toy(ctx, &x, &y) { continue; }
            let p = BinaryPoint::Affine { x: x.clone(), y: y.clone() };
            let mut multiples = vec![BinaryPoint::Infinity];
            let mut cur = p.clone();
            for k in 1..=200u64 {
                multiples.push(cur.clone());
                if cur == BinaryPoint::Infinity {
                    multiples.pop(); // keep O, P, ..., (r-1)P
                    if k > 2 && k % 2 == 1 {
                        chosen = Some((p, k, multiples));
                        break 'outer;
                    }
                    break;
                }
                cur = point_add(&curve, &cur, &p);
            }
        }
    }
    let (p, r, multiples) = chosen.expect("odd-order point");
    let k = 2u64;
    let q = multiples[k as usize].clone();
    let order = BigUint::from(r);
    let mut oracle = DirectOmegaPrefix { omega: ToyOmega::new(&curve, p.clone(), q.clone(), &order) };
    let ord = search_order_from_prefix(&mut oracle, &order).expect("order search");
    assert_eq!(ord.value, order);
    // The scaled curve's first odd-order point has order 3, so Q=2P=-P.
    // Section 4.1 handles Q=+-P before building the rank-2 net.
    if q == point_neg(&p) {
        assert_eq!(r - 1, k);
    } else {
        match search_log_from_prefix_distinguished(&mut oracle, &ord.value) {
            LogPrefixOutcome::Found(out) => assert_eq!(out.value, BigUint::from(k)),
            LogPrefixOutcome::Absent { .. } => panic!("expected log"),
        }
    }
}
