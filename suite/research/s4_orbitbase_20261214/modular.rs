#![allow(dead_code)]
include!("algebra.rs");

// Compression by summing all output coefficients of the orbit would
// annihilate this invariant vector. The representative must survive.
fn check_modular(p: usize, h: &[usize], e: E) {
    let f = Field::new(p, h);
    let nodes = vec![0, 1, 2];
    let grid = Tensor::new(&f, &[nodes.clone(), nodes.clone(), nodes]);
    let i = grid.orbits.iter().position(|o| o.contains(&e)).unwrap();
    let orbit = &grid.orbits[i];
    assert_eq!(orbit.len() % p, 0);
    let q = orbit.iter().map(|&m| (m, 1)).collect::<Poly>();
    assert_eq!(q.values().fold(0, |v, &x| f.a(v, x)), 0);
    assert_eq!(grid.row(0, &q), unit(grid.orbits.len(), i));
    assert_eq!(
        grid.row(i, &Poly::from([(ONE, 1)])),
        unit(grid.orbits.len(), i)
    );
}
#[test]
fn orbit_six_in_four() {
    check_modular(2, &[1, 1], [0, 1, 2])
}
#[test]
fn orbit_three_in_nine() {
    check_modular(3, &[1, 0], [0, 0, 1])
}
#[test]
#[should_panic(expected = "reducible modulus")]
fn reject_nonfield() {
    let _ = Field::new(2, &[1, 0]);
}
#[test]
#[should_panic(expected = "expected a symmetric polynomial")]
fn reject_asymmetric() {
    let f = Field::new(3, &[0]);
    let _ = Family::new(&f, Poly::from([(X, 1)]));
}
#[test]
fn all_ranks_two_nodes() {
    // Zero relation leaves four unordered triples, even over F2.
    let f = Field::new(2, &[0]);
    let t = Family::new(&f, Poly::new()).construct(vec![0, 1]);
    assert_eq!((t.k, t.n, t.rhs.len()), (4, 4, 6))
}
