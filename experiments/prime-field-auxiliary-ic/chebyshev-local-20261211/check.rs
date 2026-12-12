//! Standalone arithmetic check for ChebyshevLocal.example7.
const P: u32 = 7;

fn translated_membership(x: u32) -> Vec<u32> {
    let mut poly = vec![x, 1];
    for _ in 0..3 {
        let mut next = vec![0; 2 * poly.len() - 1];
        next[0] = P - 1;
        for (i, a) in poly.iter().enumerate() {
            for (j, b) in poly.iter().enumerate() {
                next[i + j] = (next[i + j] + 2 * a * b) % P;
            }
        }
        poly = next;
    }
    poly[0] = (poly[0] + P - 1) % P;
    poly
}

// A bit records one occurrence of a variable. Repeated variables kill a product.
fn rank(terms: &[usize]) -> usize {
    let mut matrix = [[0u32; 16]; 16];
    for column in 0..16 {
        for &term in terms {
            if column & term == 0 {
                let entry = &mut matrix[column | term][column];
                *entry = (*entry + 1) % P;
            }
        }
    }
    let mut r = 0;
    for col in 0..16 {
        let Some(pivot) = (r..16).find(|&i| matrix[i][col] != 0) else {
            continue;
        };
        matrix.swap(r, pivot);
        let row = matrix[r];
        for other in &mut matrix[r + 1..] {
            let factor = other[col];
            for j in col..16 {
                other[j] = (row[col] * other[j] + P * P - factor * row[j]) % P;
            }
        }
        r += 1;
    }
    r
}

fn main() {
    for x in [0, 2, 5, 0] {
        let poly = translated_membership(x);
        assert_eq!(&poly[..2], &[0, 0]);
        assert_ne!(poly[2], 0);
        println!("x={x} first nonzero term {} Y^2", poly[2]);
    }
    // Endpoints have simple roots, so the square-zero model would be wrong there.
    for x in [1, 6] {
        let poly = translated_membership(x);
        assert_eq!(poly[0], 0);
        assert_ne!(poly[1], 0);
    }
    assert_eq!(rank(&[]), 0);
    assert_eq!(rank(&[0]), 16);
    assert_eq!(rank(&[1]), 8);
    let r = rank(&[1, 2, 4, 8, 1 | 2]);
    assert_eq!(r, 10);
    println!(
        "multiplication rank {r}, square-zero quotient dimension {}",
        16 - r
    );
}
