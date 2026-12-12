use super::*;

#[test]
fn rejects_bad_inputs_before_scanning() {
    for p in [0, 2, 3, 9, 1 << 32] {
        assert!(basis(p, 1, 1, 0, &[0]).is_err());
    }
    for (a, b, t) in [(0, 0, 0), (7, 1, 0), (1, 7, 0), (1, 1, 7)] {
        assert!(basis(7, a, b, t, &[0]).is_err());
    }
    for d in [vec![], vec![1, 1], vec![7]] {
        assert!(basis(7, 1, 1, 0, &d).is_err());
    }
    let wide: Vec<_> = (0..=MAX_WIDTH as u64).collect();
    assert!(basis(4099, 1, 1, 0, &wide).is_err());
    assert_eq!(
        basis(101, 1, 1, 0, &(0..101).collect::<Vec<_>>()),
        Err("more than 4096 solutions for fiber interpolation")
    );
}

#[test]
fn repeated_and_empty_orbits_have_the_right_ideals() {
    let origin = basis(5, 1, 1, 0, &[0]).unwrap();
    assert_eq!(origin.points, 1);
    assert_eq!(
        origin.basis,
        vec![
            vec![(vec![0, 0, 1], 1)],
            vec![(vec![0, 1, 0], 1)],
            vec![(vec![1, 0, 0], 1)]
        ]
    );
    // The resultant at (0,0,0,1) over F5 is nonzero.
    let empty = basis(5, 1, 1, 1, &[0]).unwrap();
    assert_eq!(empty.points, 0);
    assert_eq!(empty.basis, vec![vec![(vec![0, 0, 0], 1)]]);
    assert_eq!(empty.interpolation, Operations::default());
}

#[test]
fn grid_charges_are_exact_and_domain_order_does_not_matter() {
    let d = [0, 1, 2, 3, 5];
    for p in [101, 4_294_967_291] {
        let mut reversed = d;
        reversed.reverse();
        let got = basis(p, p - 1, 2, p - 1, &d).unwrap();
        assert_eq!(got, basis(p, p - 1, 2, p - 1, &reversed).unwrap());
        let n = d.len() as u64;
        let lines = n + n * (n + 1) / 2;
        let triples = n * (n + 1) * (n + 2) / 6;
        assert_eq!(
            got.grid,
            Operations {
                additions: 3 * lines,
                subtractions: 3 * (lines + triples),
                multiplications: 8 * (lines + triples),
                inversions: 0
            }
        );
    }
}

#[test]
fn ragged_groups_give_the_reduced_basis() {
    // xyz = 0 on {0,1}^3 has both one- and two-element fibers.
    let field = Field {
        p: 7,
        ops: Cell::default(),
    };
    let points = vec![
        [0, 0, 0],
        [0, 1, 0],
        [1, 0, 0],
        [1, 1, 0],
        [0, 0, 1],
        [0, 1, 1],
        [1, 0, 1],
    ];
    let result = interpolate::reconstruct(&field, &points).unwrap();
    // These four relations leave exactly the seven square-free monomials
    // other than xyz as standard monomials.
    assert_eq!(
        result,
        vec![
            vec![(vec![0, 0, 2], 1), (vec![0, 0, 1], 6)],
            vec![(vec![0, 2, 0], 1), (vec![0, 1, 0], 6)],
            vec![(vec![1, 1, 1], 1)],
            vec![(vec![2, 0, 0], 1), (vec![1, 0, 0], 6)],
        ]
    );
}

#[test]
fn more_than_six_hundred_points_and_nontrivial_tails() {
    let p = 23;
    let d: Vec<_> = (0..p)
        .filter(|&x| (0..p).any(|y| y * y % p == (x * x * x + x + 1) % p))
        .collect();
    let result = basis(p, 1, 1, 0, &d).unwrap();
    assert_eq!((result.points, result.basis.len()), (629, 12));
    assert!(result.interpolation.inversions > 0);
    assert!(result.basis.iter().any(|g| g.len() > 1));
}
