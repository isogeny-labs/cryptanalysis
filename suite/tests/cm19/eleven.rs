//! Direct divisibility witness on the fixed CM19 curve over F_(7^11).
use serde_json::json;
const SIZE: i64 = 7i64.pow(11);
type Element = [i64; 11];
type Point = Option<(Element, Element)>;
#[derive(Clone, Copy)]
struct Field {
    a: i64,
    b: i64,
}

fn digits(mut n: i64) -> Element {
    std::array::from_fn(|_| {
        let x = n % 7;
        n /= 7;
        x
    })
}
fn plus(x: Element, y: Element) -> Element {
    std::array::from_fn(|i| (x[i] + y[i]) % 7)
}
fn scale(n: i64, x: Element) -> Element {
    x.map(|v| (n * v).rem_euclid(7))
}
impl Field {
    fn mul(self, x: Element, y: Element) -> Element {
        let mut p = [0; 21];
        for (i, u) in x.iter().enumerate() {
            for (j, v) in y.iter().enumerate() {
                p[i + j] += u * v;
            }
        }
        // X^11 = aX+b. No product has degree above 20.
        for i in 11..=20 {
            p[i - 10] += self.a * p[i];
            p[i - 11] += self.b * p[i];
        }
        std::array::from_fn(|i| p[i] % 7)
    }
    fn pow(self, mut x: Element, mut n: i64) -> Element {
        let mut y = digits(1);
        while n > 0 {
            if n % 2 == 1 {
                y = self.mul(y, x);
            }
            x = self.mul(x, x);
            n /= 2;
        }
        y
    }
    fn irreducible(self) -> bool {
        // Factors of X^(7^11)-X have degree one or eleven.
        self.pow(digits(7), SIZE) == digits(7)
            && (0..7i64).all(|x| (x.pow(11) - self.a * x - self.b) % 7 != 0)
    }
    fn rhs(self, x: Element) -> Element {
        plus(self.pow(x, 3), plus(scale(2, x), digits(6)))
    }
    fn checked(self, x: Element, y: Element) -> Point {
        assert_eq!(self.mul(y, y), self.rhs(x));
        Some((x, y))
    }
    fn pi(self, p: Point) -> Point {
        let (x, y) = p?;
        self.checked(self.pow(x, 7), self.pow(y, 7))
    }
    fn add(self, p: Point, q: Point) -> Point {
        let (Some((x, y)), Some((u, v))) = (p, q) else {
            return p.or(q);
        };
        if x == u && plus(y, v) == digits(0) {
            return None;
        }
        let (n, d) = if x == u {
            assert_eq!(y, v);
            (plus(scale(3, self.mul(x, x)), digits(2)), scale(2, y))
        } else {
            (plus(v, scale(-1, y)), plus(u, scale(-1, x)))
        };
        let slope = self.mul(n, self.pow(d, SIZE - 2));
        assert_eq!(self.mul(slope, d), n);
        let z = plus(self.mul(slope, slope), scale(-1, plus(x, u)));
        self.checked(
            z,
            plus(self.mul(slope, plus(x, scale(-1, z))), scale(-1, y)),
        )
    }
    fn times(self, mut n: i64, mut p: Point) -> Point {
        let mut r = None;
        while n > 0 {
            if n % 2 == 1 {
                r = self.add(r, p);
            }
            p = self.add(p, p);
            n /= 2;
        }
        r
    }
}

#[test]
fn cm19_eleven_obstruction() {
    let f = (1..7)
        .flat_map(|a| (1..7).map(move |b| Field { a, b }))
        .find(|f| f.irreducible())
        .unwrap();
    let (mut prev, mut curr) = (2i64, -3i64);
    for _ in 2..=11 {
        (prev, curr) = (curr, -3 * curr - 7 * prev);
    }
    let order = SIZE + 1 - curr;
    assert_eq!(order % 121, 0);
    let cofactor = order / 121;
    assert_ne!(cofactor % 11, 0);
    let (index, s) = (0..128)
        .find_map(|i| {
            let x = digits(i);
            let r = f.rhs(x);
            let y = f.pow(r, (SIZE + 1) / 4);
            if f.mul(y, y) != r {
                return None;
            }
            let s = f.times(cofactor, f.checked(x, y));
            f.times(11, s).map(|_| (i, s))
        })
        .expect("no witness in fixed range");
    let mut points = vec![None];
    for i in 1..=121 {
        let p = f.add(points[i - 1], s);
        assert_eq!(p.is_none(), i == 121);
        assert_eq!(p, f.times(i as i64, s));
        points.push(p);
    }
    let mut fixed = 0;
    for (i, &p) in points[..121].iter().enumerate() {
        let mut q = p;
        let mut tr = None;
        for _ in 0..11 {
            tr = f.add(tr, q);
            q = f.pi(q);
        }
        assert_eq!(q, p);
        assert_eq!(f.pi(p), points[23 * i % 121]);
        assert_eq!(tr, points[11 * i % 121]);
        assert_eq!(f.pi(p) == p, i % 11 == 0);
        fixed += usize::from(f.pi(p) == p);
    }
    assert_eq!(fixed, 11);
    println!(
        "{}",
        json!({"a":f.a,"b":f.b,"order":order,"cofactor":cofactor,"index":index,"S":s,"eleven_S":points[11],"fixed":fixed,"checked":121})
    );
}

// Companion arithmetic only. The columns are the images of 1 and pi.
type Matrix = [i64; 4];
const ID: Matrix = [1, 0, 0, 1];
const PI: Matrix = [0, -7, 1, -3];

fn product([a, b, c, d]: Matrix, [e, f, g, h]: Matrix, n: i64) -> Matrix {
    [a * e + b * g, a * f + b * h, c * e + d * g, c * f + d * h].map(|x| x.rem_euclid(n))
}
fn power(mut a: Matrix, mut k: i64, n: i64) -> Matrix {
    let mut r = ID;
    while k > 0 {
        if k % 2 == 1 {
            r = product(r, a, n);
        }
        a = product(a, a, n);
        k /= 2;
    }
    r
}
fn root(mut r: i64, n: i64) -> i64 {
    let mut m = 11;
    while m < n {
        let lifts: Vec<_> = (0..11)
            .map(|i| r + i * m)
            .filter(|x| (x * x + 3 * x + 7) % (11 * m) == 0)
            .collect();
        assert_eq!(lifts.len(), 1);
        r = lifts[0];
        m *= 11;
    }
    r
}
#[test]
fn cm19_minimum_exponent() {
    for v in 0..=6 {
        let d = 11i64.pow(v);
        let exponent = 11 * d;
        let n = 11 * exponent;
        let g = power(PI, d, n);
        let [a, b, c, h] = g;
        let det = ((a - 1) * (h - 1) - b * c).rem_euclid(n);
        assert_eq!(det % exponent, 0);
        assert_ne!(det, 0);
        let column = |r: i64| [r + 3, 0, 1, 0];
        let l = root(1, n);
        let s = column(l);
        let t = column(root(7, n));
        let reduce = |x: Matrix| x.map(|z| z.rem_euclid(exponent));
        assert_eq!(product(PI, s, n), s.map(|z| z * l % n));
        assert_eq!(product(g, s, exponent), reduce(s));
        assert_ne!(product(g, s, n), s);
        assert_ne!(product(g, t, 11), t.map(|z| z % 11));
        for u in [1, 2, 5, 10, 13] {
            let whole = power(PI, d * u, n);
            assert_eq!(product(whole, s, exponent), reduce(s));
            assert_ne!(product(whole, s, n), s);
            let mut trace = [0; 4];
            for _ in 0..u {
                let next = product(g, trace, n);
                trace = std::array::from_fn(|i| (next[i] + ID[i]) % n);
            }
            let inv = (0..u)
                .map(|i| 1 + i * exponent)
                .find(|x| x % u == 0)
                .unwrap()
                / u;
            let projection = trace.map(|x| x * inv % exponent);
            assert_eq!(product(projection, s, exponent), reduce(s));
            assert_eq!(product(whole, t, 11) == t.map(|x| x % 11), u == 10);
            if u == 10 {
                let other = t.map(|x| x * d % exponent);
                assert_ne!(other, [0; 4]);
                assert_eq!(product(projection, other, exponent), [0; 4]);
            }
        }
        println!(
            "{}",
            json!({"v":v,"degree":d,"exponent":exponent,"det_next_digit":det/exponent,"lift":l,"multipliers":[1,2,5,10,13]})
        );
    }
}

#[test]
fn cm19_intermediate_domains() {
    use std::collections::BTreeSet;
    let l = root(1, 121);
    let r = root(7, 121);
    assert_eq!(power(PI, 110, 121), ID);
    assert_ne!(power(PI, 11, 121), ID);
    // In the quotient by <(11,0)> the kernel of second projection
    // has prime order. Each subgroup is cyclic or includes this kernel.
    let mut domains = BTreeSet::new();
    for i in 0..11 {
        for j in 0..121 {
            let line: BTreeSet<_> = (0..121).map(|t| (t * i % 11, t * j % 121)).collect();
            domains.insert(line);
            let step = if j == 0 {
                121
            } else if j % 11 == 0 {
                11
            } else {
                1
            };
            let full = (0..11)
                .flat_map(|x| (0..121).step_by(step).map(move |y| (x, y)))
                .collect();
            domains.insert(full);
        }
    }
    assert_eq!(domains.len(), 26);
    let mut totals = [[0; 2]; 2];
    let mut max = [0; 2];
    for sub in domains {
        let stable = sub
            .iter()
            .all(|&(x, y)| sub.contains(&(l * x % 11, r * y % 121)));
        let div = sub.iter().find(|&&(x, y)| x == 1 && y % 11 == 0);
        if let Some(&(x, y)) = div {
            assert_eq!((11 * x % 121, 11 * y % 121), (11, 0));
        }
        let slope = (0..11).find(|&k| sub.iter().all(|&(x, y)| (x - k * y) % 11 == 0));
        assert_eq!(slope.is_some(), div.is_none());
        let size = 11 * sub.len();
        if let Some(k) = slope {
            let retract = |x: i64, y: i64| (x - k * y).rem_euclid(121);
            for &(x, y) in &sub {
                for t in 0..11 {
                    let p = x + 11 * t;
                    let z = retract(p, y);
                    assert_eq!(z % 11, 0);
                    assert_eq!(retract(z, 0), z);
                    assert_eq!(retract(11 * t, 0), 11 * t);
                }
            }
            assert!(size <= 1331);
            max[usize::from(stable)] += usize::from(size == 1331);
        }
        totals[usize::from(stable)][usize::from(slope.is_some())] += 1;
        println!(
            "{}",
            json!({"domain_size":size,"stable":stable,"slope":slope,"division":div})
        );
    }
    assert_eq!(totals, [[10, 10], [3, 3]]);
    assert_eq!(max, [10, 1]);
}
