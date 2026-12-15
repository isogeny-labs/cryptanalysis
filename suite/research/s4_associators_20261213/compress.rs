// Input is exactly the square row stream from #2842. No grid or parameter.
use std::{env, fs};
const S: usize = 57;
const H: usize = 1596;
const D: usize = S + H;
type Vector = [u8; S];
type Tail = Vec<(usize, u8)>;
const INV: [u8; 13] = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12];

fn pair(i: usize, j: usize) -> usize {
    assert!(1 <= i && i <= j && j < S);
    (i - 1) * (2 * S - i) / 2 + j - i
}
fn col(k: usize) -> usize {
    if k < H {
        k + S
    } else {
        D - 1 - k
    }
}
fn unit(i: usize) -> Vector {
    let mut v = [0; S];
    v[i] = 1;
    v
}

fn main() {
    let args: Vec<String> = env::args().collect();
    assert_eq!(args.len(), 3);
    let bytes = fs::read(&args[1]).unwrap();
    assert!(bytes.len() == D * D && bytes.iter().all(|&x| x < 13));
    let (mut scale, mut forward, mut back, mut inv) = (0u64, 0u64, 0u64, 0u64);
    let mut piv: Vec<Option<Tail>> = vec![None; D];
    for src in bytes.chunks_exact(D) {
        let mut a = [0; D];
        for k in 0..D {
            a[k] = src[col(k)]
        }
        for k in 0..D {
            let x = a[k];
            if x == 0 {
                continue;
            }
            if let Some(tail) = &piv[k] {
                forward += tail.len() as u64;
                for &(j, y) in tail {
                    a[j] = ((a[j] as u16 + 169 - (x * y) as u16) % 13) as u8
                }
            } else {
                let c = INV[x as usize];
                inv += 1;
                let tail: Tail = (k + 1..D)
                    .filter(|&j| a[j] != 0)
                    .map(|j| (j, a[j] * c % 13))
                    .collect();
                scale += tail.len() as u64;
                piv[k] = Some(tail);
                break;
            }
        }
    }
    assert!(piv[..H].iter().all(Option::is_some));
    let free: Vec<_> = (0..S).filter(|&i| piv[D - 1 - i].is_none()).collect();
    let dep: Vec<_> = (0..S).filter(|&i| piv[D - 1 - i].is_some()).collect();
    let n = free.len();
    let mut map = vec![[0; S]; S];
    let mut rhs = vec![[0; S]; H];
    if n == 0 {
        for i in 0..S {
            map[i] = unit(i)
        }
        for i in 1..S {
            rhs[pair(i, i)] = unit(0)
        }
        rhs[pair(1, 1)] = unit(2);
    } else {
        assert_eq!(free[0], 0);
        let mut nf = vec![[0; S]; D];
        for (j, &i) in free.iter().enumerate() {
            nf[D - 1 - i] = unit(j)
        }
        for k in (0..D).rev() {
            if let Some(tail) = &piv[k] {
                let mut v = [0; S];
                for &(i, x) in tail {
                    for j in 0..n {
                        let y = nf[i][j];
                        if y != 0 {
                            v[j] = ((v[j] as u16 + 169 - (x * y) as u16) % 13) as u8;
                            back += 1
                        }
                    }
                }
                nf[k] = v;
            }
        }
        for i in 0..S {
            map[i] = nf[D - 1 - i]
        }
        for (j, &i) in dep.iter().enumerate() {
            map[i][n + j] = 1
        }
        for i in 1..n {
            for j in i..n {
                rhs[pair(i, j)] = nf[pair(free[i], free[j])]
            }
        }
        for i in n..S {
            rhs[pair(i, i)] = unit(if i + 1 == S { n } else { i + 1 })
        }
        if n == S - 1 {
            let a = &mut rhs[pair(1, 1)];
            a[n] = (14 - a[0]) % 13;
        }
    }
    let stream: Vec<_> = map.iter().chain(&rhs).flatten().copied().collect();
    fs::write(&args[2], stream).unwrap();
    println!(
        "{n},{scale},{forward},{back},{inv},{}",
        u8::from(n == S - 1)
    )
}
