//! Independent ranks of evaluation columns and of sums with P_2.
use std::{env, fs, path::Path};
const N: usize = 455;
type Row = [u8; N];
#[derive(Clone)]
struct Space {
    piv: Vec<Option<Row>>,
    rank: usize,
}
impl Space {
    fn empty() -> Self {
        Self {
            piv: vec![None; N],
            rank: 0,
        }
    }
    fn insert(&mut self, mut v: Row) {
        if self.rank == N {
            return;
        }
        for i in 0..N {
            if v[i] == 0 {
                continue;
            }
            if let Some(p) = &self.piv[i] {
                let a = 13 - v[i];
                for j in i..N {
                    v[j] = (v[j] + a * p[j]) % 13;
                }
            } else {
                let inv = (1..13).find(|x| x * v[i] % 13 == 1).unwrap();
                for x in &mut v[i..] {
                    *x = *x * inv % 13;
                }
                self.piv[i] = Some(v);
                self.rank += 1;
                return;
            }
        }
    }
}
fn product(x: &Row, y: &Row) -> Row {
    std::array::from_fn(|j| x[j] * y[j] % 13)
}
fn main() {
    let arg = env::args().nth(1).unwrap();
    let d = Path::new(&arg);
    let input = fs::read(d.join("eval.bin")).unwrap();
    let mut values = input
        .chunks_exact(N)
        .map(|x| -> Row { x.try_into().unwrap() });
    let b: Vec<Row> = values.by_ref().take(N).collect();
    let factors: Vec<Row> = values.by_ref().take(33).collect();
    let mut base = Space::empty();
    for v in &b[..91] {
        base.insert(*v);
    }
    assert_eq!(base.rank, 91);
    let rows = fs::read(d.join("rows.bin")).unwrap();
    assert_eq!(rows.len(), 13 * 33 * N);
    let mut rows = rows.chunks_exact(N);
    let mut report = String::from("t,k,d3,q3,d4,q4,d5,q5\n");
    for t in 0..13 {
        let q = values.next().unwrap();
        let m = q.iter().filter(|&&x| x != 0).count();
        let mut direct = vec![Space::empty(); 3];
        let mut joined = vec![base.clone(); 3];
        for (i, f) in factors.iter().enumerate() {
            let y = product(&q, f);
            let row = rows.next().unwrap();
            assert!(row[91..].iter().any(|&x| x != 0));
            let mut sum = [0u32; N];
            for (&c, v) in row.iter().zip(&b) {
                assert!(c < 13);
                for j in 0..N {
                    sum[j] += c as u32 * v[j] as u32;
                }
            }
            assert!((0..N).all(|j| sum[j] % 13 == y[j] as u32));
            report.push_str(&format!("{t},{}", i + 1));
            for (s, w) in [1, 13, 91].into_iter().enumerate() {
                if direct[s].rank < m {
                    for v in &b[..w] {
                        let col = product(&y, v);
                        direct[s].insert(col);
                        joined[s].insert(col);
                    }
                }
                let r = direct[s].rank;
                assert!(r <= m);
                report.push_str(&format!(",{r},{}", 91 + r - joined[s].rank));
            }
            report.push('\n');
        }
        assert_eq!((direct[1].rank, direct[2].rank), (m, m));
    }
    assert!(values.next().is_none() && rows.next().is_none());
    fs::write(d.join("independent.csv"), report).unwrap();
}
