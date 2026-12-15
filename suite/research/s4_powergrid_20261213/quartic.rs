// Audit only. Expand every original symmetric coefficient input before reduction.
include!("main.rs");
#[allow(dead_code)]
mod original {
    include!("../s4_bucket_check_20261213/main.rs");
    pub fn expand(t: i32) -> super::Poly {
        let q = Transform::new(&[0, 1, 2, 3, 4])
            .convert(|[i, j, k]| s4(i as i32, j as i32, k as i32, t));
        let uvw = [
            Poly::from([([1, 0, 0, 0], 1), ([0, 1, 0, 0], 1), ([0, 0, 1, 0], 1)]),
            Poly::from([([1, 1, 0, 0], 1), ([0, 1, 1, 0], 1), ([1, 0, 1, 0], 1)]),
            term([1, 1, 1, 0]),
        ];
        let mut result = Poly::new();
        for (e, c) in q {
            assert_eq!(e[3], 0);
            let mut p = term([0; 4]);
            for i in 0..3 {
                for _ in 0..e[i] {
                    p = product(&p, &uvw[i])
                }
            }
            axpy(&mut result, c, &p)
        }
        result
            .into_iter()
            .map(|([x, y, z, _], v)| ([x, y, z], v as u8))
            .collect()
    }
}
#[test]
fn every_parameter() {
    for t in 0..13 {
        assert_eq!(Cost::default().quartic(t), original::expand(t as i32));
    }
}
