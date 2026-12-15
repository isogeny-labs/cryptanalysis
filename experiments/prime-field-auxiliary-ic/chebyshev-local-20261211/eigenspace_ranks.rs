//! Certify rational ranks of complementary operators. Extends spectral_projectors.rs.

use std::collections::BTreeSet;
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];

fn mul(q: usize, x: usize, y: usize) -> usize {
    match q {
        8 => {
            let (mut a, mut b, mut product) = (x, y, 0);
            while b != 0 {
                if b & 1 != 0 {
                    product ^= a;
                }
                b >>= 1;
                a <<= 1;
                if a & 8 != 0 {
                    a ^= 0b1011;
                }
            }
            product
        }
        4 | 9 => {
            let p = if q == 4 { 2 } else { 3 };
            let (a, b, c, d) = (x % p, x / p, y % p, y / p);
            // i² = i + 1 in F4 and i² = -1 in F9.
            let constant = (a * c + (p - 1) * b * d) % p;
            let linear = (a * d + b * c + if p == 2 { b * d } else { 0 }) % p;
            constant + p * linear
        }
        2 | 3 | 5 | 7 | 19 => x * y % q,
        _ => unreachable!(),
    }
}

fn digits<const N: usize>(mut code: usize, q: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let a = code % q;
        code /= q;
        a
    })
}

fn permute(s: [usize; 4]) -> Vector {
    EDGES.map(|(i, j)| {
        let (a, b) = (s[i], s[j]);
        EDGES
            .iter()
            .position(|&e| e == (a.min(b), a.max(b)))
            .unwrap()
    })
}

type Perm = [usize; 4];

type Diag = [usize; 4];
const ID: Perm = [0, 1, 2, 3];
const ONE: Diag = [1; 4];

fn vertices(d: Diag) -> Perm {
    [1, d[1], d[2], d[3]]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Elem {
    // The stored permutation reads input labels. Projection is its inverse.
    s: Perm,
    d: Diag,
}

// Each basis vector has a single nonzero image entry. Store its index and value.
type Images = [(usize, usize); 6];
fn images(q: usize, x: Elem) -> Images {
    let mut result = [(0, 0); 6];
    let v = vertices(x.d);
    for (out, src) in permute(x.s).into_iter().enumerate() {
        let (i, j) = EDGES[out];
        result[src] = (out, mul(q, x.d[0], mul(q, v[i], v[j])));
    }
    result
}
fn compose(q: usize, a: Images, b: Images) -> Images {
    b.map(|(i, c)| (a[i].0, mul(q, a[i].1, c)))
}

fn permutations(group: usize) -> Vec<Perm> {
    let mut perms = Vec::new();
    for code in 0..256 {
        let s: Perm = digits(code, 4);
        if (0..4).any(|i| s[..i].contains(&s[i])) {
            continue;
        }
        let p = permute(s);
        if group < 2 && ![0, 5].contains(&p[0]) {
            continue;
        }
        if group == 0 && ![1, 4].contains(&p[1]) {
            continue;
        }
        perms.push(s);
    }
    assert_eq!(perms.len(), [4, 8, 24][group]);
    perms
}

fn inverse(q: usize, m: Images) -> Images {
    let mut out = [(0, 0); 6];
    for (i, (j, c)) in m.into_iter().enumerate() {
        out[j] = (i, (1..q).find(|&z| mul(q, z, c) == 1).unwrap());
    }
    out
}

fn div(q: usize, x: usize, y: usize) -> usize {
    (1..q).find(|&z| mul(q, y, z) == x).unwrap()
}

// Close each subgroup under adjoining each remaining permutation.
// Every subgroup has a finite generating list, so this reaches all of them.
fn all_subgroups() -> Vec<Vec<Perm>> {
    let full = permutations(2);
    let mut groups = vec![vec![ID]];
    let mut pos = 0;
    while pos < groups.len() {
        let h = groups[pos].clone();
        pos += 1;
        for &s in &full {
            if h.contains(&s) {
                continue;
            }
            let mut gens = h.clone();
            gens.push(s);
            let mut next = gens.clone();
            let mut index = 0;
            while index < next.len() {
                let x = next[index];
                index += 1;
                for &y in &gens {
                    let z = y.map(|i| x[i]);
                    if !next.contains(&z) {
                        next.push(z);
                    }
                }
            }
            next.sort();
            if !groups.contains(&next) {
                groups.push(next);
            }
        }
    }
    assert_eq!(groups.len(), 30);
    groups
}

fn coordinates(q: usize, s: Perm, d: Diag) -> (usize, Diag) {
    let f = (0..4).find(|&i| s[i] == i).unwrap();
    let v = vertices(d);
    let r = mul(q, d[0], mul(q, v[f], v[f]));
    (r, v.map(|a| div(q, a, v[f])))
}

fn witness(q: usize, s: Perm, b: Diag) -> Images {
    // Solve e[i] / e[s[i]] = b[i] around the moving cycle.
    let mut v = ONE;
    let mut i = (0..4).find(|&i| s[i] != i).unwrap();
    for _ in 0..2 {
        v[s[i]] = div(q, v[i], b[i]);
        i = s[i];
    }
    let mut d = v.map(|a| div(q, a, v[0]));
    d[0] = 1;
    images(q, Elem { s: ID, d })
}

// On the normalized model, weights on edges avoiding the fixed vertex
// are u and the three incident weights are u*a, since a² = 1.
fn signs(q: usize, f: usize, z: Images) -> (usize, usize) {
    let mut weights = [0; 2];
    for (k, (i, j)) in EDGES.into_iter().enumerate() {
        let index = usize::from(i == f || j == f);
        let c = z[k].1;
        assert_eq!(mul(q, c, c), 1);
        assert!(weights[index] == 0 || weights[index] == c);
        weights[index] = c;
    }
    (weights[0], div(q, weights[1], weights[0]))
}

// Check a*x = y*a one basis image at a time.
fn carries(q: usize, a: &Images, x: &Images, y: &Images) -> bool {
    (0..6).all(|j| {
        let (k, c) = x[j];
        let (l, d) = a[j];
        a[k].0 == y[l].0 && mul(q, a[k].1, c) == mul(q, y[l].1, d)
    })
}

// Find the stationary vertex from the edge permutation alone.
// The fixed diagonal is constant on each of the two edge orbits.
fn predicted_center(q: usize, h: &[Perm], set: &[Images; 6], eye: Images) -> BTreeSet<Images> {
    let v = *set
        .iter()
        .find(|&&v| v != eye && compose(q, v, v) == inverse(q, v))
        .unwrap();
    let s = h
        .iter()
        .find(|&&s| {
            let read = permute(s);
            v.iter().enumerate().all(|(i, &(j, _))| read[j] == i)
        })
        .unwrap();
    let f = (0..4).find(|&j| s[j] == j).unwrap();
    let mut predicted = BTreeSet::new();
    for incident in 1..q {
        for opposite in 1..q {
            let diag = std::array::from_fn(|k| {
                let (i, j) = EDGES[k];
                (k, if i == f || j == f { incident } else { opposite })
            });
            assert!(predicted.insert(diag));
        }
    }
    predicted
}

// Close the identity under right multiplication by the generators.
// In a finite group positive powers already contain the inverses.
fn generated(q: usize, eye: Images, seeds: BTreeSet<Images>) -> BTreeSet<Images> {
    let mut group = BTreeSet::from([eye]);
    let mut queue = vec![eye];
    while let Some(a) = queue.pop() {
        for &b in &seeds {
            let c = compose(q, a, b);
            if group.insert(c) {
                queue.push(c);
            }
        }
    }
    group
}

// Enumerate every union of rotation cosets containing the identity coset.
fn interval(
    q: usize,
    eye: Images,
    rot: &BTreeSet<Images>,
    full: &BTreeSet<Images>,
    sets: &BTreeSet<BTreeSet<Images>>,
    joins: &BTreeSet<BTreeSet<Images>>,
    ambient: &[(Images, Images)],
) -> [usize; 13] {
    let mut flags = 0;
    let mut point_pairs = 0;
    let mut line_pairs = 0;
    let mut complements = 0;
    let mut rest = full - rot;
    let mut cosets = Vec::new();
    while let Some(&a) = rest.first() {
        let coset: BTreeSet<_> = rot.iter().map(|&b| compose(q, a, b)).collect();
        for b in &coset {
            assert!(rest.remove(b));
        }
        cosets.push(coset);
    }
    for &a in full {
        assert!(rot.contains(&compose(q, a, a)));
        for &b in full {
            assert!(rot.contains(&compose(q, compose(q, a, b), inverse(q, compose(q, b, a)))));
        }
        assert!(rot
            .iter()
            .all(|&b| rot.contains(&compose(q, compose(q, a, b), inverse(q, a)))));
    }
    let signs: BTreeSet<_> = full
        .iter()
        .copied()
        .filter(|&c| compose(q, c, c) == eye && full.iter().all(|b| carries(q, &c, b, b)))
        .collect();
    let flat = generated(q, eye, rot | &signs);
    let mut points = BTreeSet::new();
    let mut lines = BTreeSet::new();
    let mut subgroups = BTreeSet::new();
    let mut cyclic = 0;
    let mut abelian = 0;
    let mut six = BTreeSet::new();
    let mut twelve = BTreeSet::new();
    let mut count = 0;
    for mask in 0usize..1 << cosets.len() {
        let mut set = rot.clone();
        for (i, c) in cosets.iter().enumerate() {
            if mask >> i & 1 == 1 {
                set.extend(c);
            }
        }
        if !set
            .iter()
            .all(|&a| set.iter().all(|&b| set.contains(&compose(q, a, b))))
        {
            continue;
        }
        count += 1;
        assert_eq!(
            &set.iter()
                .map(|&a| compose(q, a, a))
                .collect::<BTreeSet<_>>(),
            rot
        );
        assert!(subgroups.insert(set.clone()));
        if set.len() == 6 {
            points.insert(set.clone());
        }
        if set.len() == 12 {
            lines.insert(set.clone());
        }
        let comm = set.iter().all(|a| set.iter().all(|b| carries(q, a, b, b)));
        match (set.len(), comm) {
            (3, true) => assert_eq!(&set, rot),
            (6, true) => {
                assert!(set
                    .iter()
                    .any(|&a| generated(q, eye, BTreeSet::from([a])) == set));
                assert!(set.is_subset(&flat));
                cyclic += 1;
            }
            (6, false) => {
                six.insert(set);
            }
            (12, true) => {
                assert_eq!(set, flat);
                abelian += 1;
            }
            (12, false) => {
                assert_eq!(sets.iter().filter(|s| s.is_subset(&set)).count(), 2);
                twelve.insert(set);
            }
            (24, false) => assert_eq!(&set, full),
            _ => panic!("unexpected intermediate subgroup"),
        }
    }
    assert_eq!(&six, sets);
    if q == 2 || q == 4 {
        assert_eq!(points.len(), 1);
        assert!(lines.is_empty());
    } else {
        assert_eq!(points.len(), 7);
        assert_eq!(lines.len(), 7);
        for a in &points {
            let degree = lines.iter().filter(|l| a.is_subset(l)).count();
            assert_eq!(degree, 3);
            flags += degree;
            assert_eq!(a.is_subset(&flat), !six.contains(a));
            for b in &points {
                if a >= b {
                    continue;
                }
                point_pairs += 1;
                let join = generated(q, eye, a | b);
                assert!(lines.contains(&join));
                assert_eq!(
                    lines
                        .iter()
                        .filter(|l| a.is_subset(l) && b.is_subset(l))
                        .count(),
                    1
                );
            }
        }
        for a in &lines {
            assert_eq!(points.iter().filter(|p| p.is_subset(a)).count(), 3);
            for b in &lines {
                if a >= b {
                    continue;
                }
                line_pairs += 1;
                let meet = a & b;
                assert!(points.contains(&meet));
                assert_eq!(
                    points
                        .iter()
                        .filter(|p| p.is_subset(a) && p.is_subset(b))
                        .count(),
                    1
                );
                if joins.contains(a) && joins.contains(b) {
                    let complement = six.iter().all(|p| p.is_subset(a) != p.is_subset(b));
                    assert_eq!(complement, meet.is_subset(&flat));
                    complements += usize::from(complement);
                }
            }
        }
    }
    assert_eq!(&twelve, joins);
    let mut actions = [0; 3];
    let mut stable = 0;
    let mut stats = [0usize; 3];
    // Order the actual points by type. Each line is uniquely identified by its
    // incident points, so its image is forced by a candidate point permutation.
    if !lines.is_empty() {
        let labels: Vec<_> = six.iter().chain(points.difference(&six)).collect();
        let blocks: BTreeSet<_> = lines
            .iter()
            .map(|l| {
                let mut b: Vec<_> = labels
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| p.is_subset(l).then_some(i))
                    .collect();
                b.sort();
                b
            })
            .collect();
        assert_eq!(blocks.len(), 7);
        let mut lifts = BTreeSet::new();
        let mut image = BTreeSet::new();
        let mut kernel = BTreeSet::new();
        for a in permutations(2) {
            for b in permutations(2).into_iter().filter(|s| s[3] == 3) {
                if blocks.iter().all(|l| {
                    let mut line: Vec<_> = l
                        .iter()
                        .map(|&i| if i < 4 { a[i] } else { 4 + b[i - 4] })
                        .collect();
                    line.sort();
                    blocks.contains(&line)
                }) {
                    assert!(lifts.insert(a));
                    image.insert(b);
                    if b == ID {
                        assert_eq!(a.map(|i| a[i]), ID);
                        if a != ID {
                            assert!((0..4).all(|i| a[i] != i));
                        }
                        kernel.insert(a);
                    }
                }
            }
        }
        actions = [lifts.len(), image.len(), kernel.len()];
        assert_eq!(actions, [24, 6, 4]);
        for a in &kernel {
            for b in &kernel {
                assert!(kernel.contains(&a.map(|i| b[i])));
            }
        }
    }
    if !ambient.is_empty() {
        // Test setwise stability of each subgroup, not elementwise fixation.
        for &(a, i) in ambient {
            let fixes = |s: &BTreeSet<Images>| {
                s.iter()
                    .all(|&v| s.contains(&compose(q, compose(q, a, v), i)))
            };
            assert_eq!(fixes(full), fixes(sets.first().unwrap()));
            if fixes(full) {
                stable += 1;
                assert!(fixes(rot));
                assert!(points.iter().all(fixes));
                assert!(lines.iter().all(fixes));
            }
        }
        assert_eq!(stable, 6 * (q - 1).pow(2));
        // Compute the rotation normalizer and its center independently.
        let norm: BTreeSet<_> = ambient
            .iter()
            .filter(|(a, i)| {
                rot.iter()
                    .all(|&v| rot.contains(&compose(q, compose(q, *a, v), *i)))
            })
            .map(|x| x.0)
            .collect();
        let center: BTreeSet<_> = norm
            .iter()
            .copied()
            .filter(|a| norm.iter().all(|v| carries(q, a, v, v)))
            .collect();
        let ab: BTreeSet<_> = center
            .iter()
            .flat_map(|&c| rot.iter().map(move |&v| compose(q, v, c)))
            .collect();
        assert_eq!(norm.len(), stable);
        assert_eq!(center.len(), (q - 1).pow(2));
        assert_eq!(ab.len(), 3 * center.len());
        // One representative interval per field and vertex subgroup.
        // Compare the stabilizers map by map and retain every conjugate.
        let mut union = BTreeSet::new();
        for subgroup in &subgroups {
            let comm = subgroup
                .iter()
                .all(|a| subgroup.iter().all(|b| carries(q, a, b, b)));
            let expect = if comm { &ab } else { &center };
            let mut orbit = BTreeSet::new();
            for &(a, i) in ambient {
                let image: BTreeSet<_> = subgroup
                    .iter()
                    .map(|&v| compose(q, compose(q, a, v), i))
                    .collect();
                assert_eq!(&image == subgroup, norm.contains(&a));
                assert_eq!(
                    subgroup.iter().all(|v| carries(q, &a, v, v)),
                    expect.contains(&a)
                );
                orbit.insert(image);
            }
            assert_eq!(orbit.len() * norm.len(), ambient.len());
            for s in orbit {
                assert!(union.insert(s));
            }
        }
        assert_eq!(union.len() * norm.len(), ambient.len() * count);
        stats = [count, union.len(), count * ambient.len()];
    }
    assert_eq!(
        (cosets.len(), count, cyclic, abelian),
        if q == 2 || q == 4 {
            (1, 2, 0, 0)
        } else {
            (7, 16, 3, 1)
        }
    );
    if !lines.is_empty() {
        assert_eq!(
            [flags, point_pairs, line_pairs, complements],
            [21, 21, 21, 3]
        );
    }
    let [autos, images, kernels] = actions;
    [
        count,
        flags,
        point_pairs,
        line_pairs,
        complements,
        autos,
        images,
        kernels,
        ambient.len(),
        stable,
        stats[0],
        stats[1],
        stats[2],
    ]
}

type Clique = BTreeSet<usize>;

// Bron–Kerbosch uses only the actual adjacency sets.
fn maximal_cliques(
    near: &[Clique],
    current: &mut Clique,
    mut possible: Clique,
    mut excluded: Clique,
    out: &mut BTreeSet<Clique>,
) {
    if possible.is_empty() && excluded.is_empty() {
        assert!(out.insert(current.clone()));
        return;
    }
    while let Some(v) = possible.pop_first() {
        current.insert(v);
        maximal_cliques(
            near,
            current,
            &possible & &near[v],
            &excluded & &near[v],
            out,
        );
        current.remove(&v);
        excluded.insert(v);
    }
}

// Separate connected components before testing disjointness. Only use the
// graph and its enumerated maximal cliques to identify candidate lines.
fn graph_lines(near: &[Clique], observed: &BTreeSet<Clique>) -> Vec<(Clique, BTreeSet<Clique>)> {
    let mut remaining: Clique = (0..near.len()).collect();
    let mut result = Vec::new();
    while let Some(seed) = remaining.pop_first() {
        let mut vertices = Clique::from([seed]);
        let mut todo = vec![seed];
        while let Some(v) = todo.pop() {
            for &w in &near[v] {
                if remaining.remove(&w) {
                    vertices.insert(w);
                    todo.push(w);
                }
            }
        }
        let family: Vec<_> = observed.iter().filter(|c| c.is_subset(&vertices)).collect();
        let max = family.iter().map(|c| c.len()).max().unwrap();
        let largest: Vec<_> = family.into_iter().filter(|c| c.len() == max).collect();
        let candidates = largest
            .iter()
            .copied()
            .filter(|a| largest.iter().any(|b| a.intersection(b).count() == 1))
            .cloned()
            .collect();
        result.push((vertices, candidates));
    }
    result
}

const AXES: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

struct Net {
    t: usize,
    third: Vec<Vec<usize>>,
    labels: Vec<[usize; 3]>,
    lookup: std::collections::BTreeMap<[usize; 3], usize>,
}

impl Net {
    fn from_classes(vertices: &Clique, classes: &BTreeSet<BTreeSet<Clique>>) -> Self {
        let lines: Vec<_> = classes.iter().flatten().collect();
        let n = lines.len();
        let t = n / 3;
        let mut third = vec![vec![n; n]; n];
        let mut labels = Vec::new();
        let mut lookup = std::collections::BTreeMap::new();
        for &v in vertices {
            let p: [usize; 3] = std::array::from_fn(|i| {
                (i * t..(i + 1) * t)
                    .find(|&l| lines[l].contains(&v))
                    .unwrap()
            });
            for [i, j, k] in AXES {
                assert_eq!(third[p[i]][p[j]], n);
                third[p[i]][p[j]] = p[k];
            }
            assert!(lookup.insert(p, v).is_none());
            labels.push(p);
        }
        Self {
            t,
            third,
            labels,
            lookup,
        }
    }

    // Assigning two lines from different classes forces the third line
    // through their intersection. Propagate until all forced pairs agree.
    fn extend(&self, image: &mut [usize], sigma: [usize; 3], start: (usize, usize)) -> bool {
        let n = image.len();
        let mut todo = vec![start];
        while let Some((i, a)) = todo.pop() {
            if image[i] != n {
                if image[i] != a {
                    return false;
                }
                continue;
            }
            if image.contains(&a) || sigma[i / self.t] != a / self.t {
                return false;
            }
            image[i] = a;
            for (j, &b) in image.iter().enumerate() {
                if b == n || i / self.t == j / self.t {
                    continue;
                }
                let (k, c) = (self.third[i][j], self.third[a][b]);
                if image[k] != c {
                    todo.push((k, c));
                }
            }
        }
        true
    }

    fn enumerate(&self, image: &[usize], sigma: [usize; 3], out: &mut BTreeSet<Vec<usize>>) {
        if let Some(i) = image.iter().position(|&a| a == image.len()) {
            let offset = sigma[i / self.t] * self.t;
            for a in offset..offset + self.t {
                if image.contains(&a) {
                    continue;
                }
                let mut next = image.to_vec();
                if self.extend(&mut next, sigma, (i, a)) {
                    self.enumerate(&next, sigma, out);
                }
            }
        } else {
            let permutation = self
                .labels
                .iter()
                .map(|p| {
                    let mut entries = p.map(|i| image[i]);
                    entries.sort();
                    self.lookup[&entries]
                })
                .collect();
            assert!(out.insert(permutation));
        }
    }
}

// Use the observed graph stabilizer. Every array is indexed by local
// position in ids and stores the original vertex number as its value.
fn check_split(
    q: usize,
    ids: &[usize],
    lookup: &std::collections::BTreeMap<[usize; 3], usize>,
    coordinates: &[(Perm, [usize; 3])],
    observed: &BTreeSet<Vec<usize>>,
    expected_fix: &BTreeSet<Vec<usize>>,
) -> [usize; 3] {
    let origin = lookup[&[1; 3]];
    let mut pos = vec![usize::MAX; coordinates.len()];
    for (i, &v) in ids.iter().enumerate() {
        pos[v] = i;
    }
    let at = |p: &[usize], v: usize| p[pos[v]];
    let product =
        |a: &[usize], b: &[usize]| -> Vec<usize> { b.iter().map(|&v| at(a, v)).collect() };
    let fix: BTreeSet<_> = observed
        .iter()
        .filter(|p| at(p, origin) == origin)
        .cloned()
        .collect();
    assert_eq!(&fix, expected_fix);
    for g in &fix {
        for h in &fix {
            assert!(fix.contains(&product(g, h)));
        }
    }
    // Translation by a has value a at the origin.
    let shift: Vec<Vec<usize>> = ids
        .iter()
        .map(|&a| {
            let u = coordinates[a].1;
            ids.iter()
                .map(|&v| {
                    let w = coordinates[v].1;
                    lookup[&std::array::from_fn(|i| mul(q, u[i], w[i]))]
                })
                .collect()
        })
        .collect();
    for (i, tr) in shift.iter().enumerate() {
        assert_eq!(at(tr, origin), ids[i]);
        assert!(observed.contains(tr));
        for (j, other) in shift.iter().enumerate() {
            assert_eq!(product(tr, other), shift[pos[tr[j]]]);
        }
    }
    for i in 0..ids.len() {
        let targets: Clique = shift.iter().map(|tr| tr[i]).collect();
        assert!(targets.into_iter().eq(ids.iter().copied()));
    }
    let mut split = BTreeSet::new();
    for g in &fix {
        for (i, tr) in shift.iter().enumerate() {
            // g T_a = T_{g(a)} g verifies the full action on translations.
            assert_eq!(product(g, tr), product(&shift[pos[g[i]]], g));
            assert!(split.insert(product(tr, g)));
        }
    }
    assert_eq!(&split, observed);
    [shift.len(), fix.len(), split.len()]
}

// Partitions use local positions and the least representative of each block.
fn merge_blocks(labels: &mut [usize], a: usize, b: usize) {
    let (i, j) = (labels[a], labels[b]);
    if i != j {
        for v in labels {
            if *v == i.max(j) {
                *v = i.min(j);
            }
        }
    }
}

type SignedMatrix = Vec<Vec<i64>>;

fn multiply(a: &SignedMatrix, b: &SignedMatrix) -> SignedMatrix {
    let mut c = vec![vec![0; a.len()]; a.len()];
    for (row, out) in a.iter().zip(&mut c) {
        for (&w, r) in row.iter().zip(b) {
            if w != 0 {
                for (x, y) in out.iter_mut().zip(r) {
                    *x += w * y;
                }
            }
        }
    }
    c
}

// Each modular pivot certifies a lower bound over the rationals.
// No predicted dimension enters elimination.
fn rank_lower_bound(a: &SignedMatrix) -> usize {
    const P: i64 = 101;
    let mut rows: SignedMatrix = a
        .iter()
        .map(|row| row.iter().map(|x| x.rem_euclid(P)).collect())
        .collect();
    let mut rank = 0;
    for col in 0..a.len() {
        let Some(pivot) = (rank..rows.len()).find(|&i| rows[i][col] != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let (top, bottom) = rows.split_at_mut(rank + 1);
        let lead = &mut top[rank][col..];
        let inv = (1..P).find(|&v| v * lead[0] % P == 1).unwrap();
        for x in lead.iter_mut() {
            *x = *x * inv % P;
        }
        for row in bottom {
            let factor = row[col];
            if factor == 0 {
                continue;
            }
            for (x, &u) in row[col..].iter_mut().zip(lead.iter()) {
                *x = (*x - factor * u).rem_euclid(P);
            }
        }
        rank += 1;
    }
    rank
}

// AB=0 forces rank(A)+rank(B) <= size over Q. If the two modular
// lower bounds already add up to size, both are exact.
fn complementary_ranks(w: &SignedMatrix, lambda: i64, p: &SignedMatrix) -> (usize, usize) {
    let mut shift = w.clone();
    for (i, row) in shift.iter_mut().enumerate() {
        row[i] -= lambda;
    }
    let product = multiply(&shift, p);
    assert!(product.iter().flatten().all(|&v| v == 0));
    let shift_rank = rank_lower_bound(&shift);
    let projector_rank = rank_lower_bound(p);
    assert_eq!(shift_rank + projector_rank, w.len());
    (shift_rank, projector_rank)
}

fn check_projectors(
    q: usize,
    d: usize,
    g: usize,
    matrix: &std::collections::BTreeMap<usize, Vec<usize>>,
) {
    let n = (q - 1) as i64;
    let scale = n * n;
    let size = matrix.len();
    let m = (g * d * d) as i64;
    let r = 3 * (n / ((g * d) as i64) - 1);
    let traces = [1, r, size as i64 - 1 - r];
    let lambda = [3 * (n - 1), n - 3, -3];
    let w: SignedMatrix = matrix
        .values()
        .map(|row| matrix.keys().map(|&j| row[j] as i64).collect())
        .collect();
    assert_eq!(m * size as i64, scale);
    // Store n^2 times each projector. All products are integer products.
    let mut p: [SignedMatrix; 3] = std::array::from_fn(|_| vec![vec![0; size]; size]);
    for (i, row) in w.iter().enumerate() {
        for (j, &weight) in row.iter().enumerate() {
            let delta = i64::from(i == j);
            let h = n * (weight + 3 * delta);
            p[0][i][j] = m;
            p[1][i][j] = h - 3 * m;
            p[2][i][j] = scale * delta - h + 2 * m;
            assert_eq!(p.iter().map(|a| a[i][j]).sum::<i64>(), scale * delta);
            assert_eq!(
                p.iter().zip(lambda).map(|(a, l)| a[i][j] * l).sum::<i64>(),
                scale * weight
            );
        }
    }
    let ranks: [(usize, usize); 3] =
        std::array::from_fn(|i| complementary_ranks(&w, lambda[i], &p[i]));
    for (i, a) in p.iter().enumerate() {
        assert_eq!(ranks[i].1 as i64, traces[i]);
        assert_eq!((size - ranks[i].0) as i64, traces[i]);
        assert!(traces[i] >= 0);
        assert_eq!(
            a.iter().enumerate().map(|(j, row)| row[j]).sum::<i64>(),
            scale * traces[i]
        );
        let left = multiply(&w, a);
        assert_eq!(left, multiply(a, &w));
        for (j, row) in a.iter().enumerate() {
            for (k, &v) in row.iter().enumerate() {
                assert_eq!(v, a[k][j]);
                assert_eq!(left[j][k], lambda[i] * v);
            }
        }
        for (j, b) in p.iter().enumerate() {
            let product = multiply(a, b);
            let factor = if i == j { scale } else { 0 };
            for (row, expected) in product.iter().zip(a) {
                for (&v, &u) in row.iter().zip(expected) {
                    assert_eq!(v, factor * u);
                }
            }
        }
    }
    println!("rank_q={q} d={d} g={g} size={size} pairs={ranks:?}");
    println!(
        "spectral_q={q} d={d} g={g} size={size} traces={traces:?} products={} zero_spaces={}",
        15 * size * size,
        traces.iter().filter(|&&t| t == 0).count()
    );
}

fn check_rows(
    q: usize,
    ids: &[usize],
    near: &[Clique],
    p: &[usize],
    d: usize,
    cube: bool,
    weights: &[[usize; 3]],
) {
    let l = (q - 1) / d;
    let g = if cube && l.checked_rem(3) == Some(0) {
        3
    } else {
        1
    };
    let blocks: Clique = p.iter().copied().collect();
    assert_eq!(blocks.len(), l * l / g);
    let mut local = vec![usize::MAX; near.len()];
    for (i, &v) in ids.iter().enumerate() {
        local[v] = i;
    }
    // Cosets in the smaller group are named by their least field element.
    let subgroup: Clique = (1..q)
        .filter(|&u| {
            let t = if cube { mul(q, u, mul(q, u, u)) } else { u };
            (0..d).fold(1, |a, _| mul(q, a, t)) == 1
        })
        .collect();
    assert_eq!(subgroup.len(), g * d);
    let residue = |u| subgroup.iter().map(|&a| mul(q, a, u)).min().unwrap();
    let units: Clique = (1..q).map(residue).collect();
    assert_eq!(units.len(), l / g);
    let mut triples = BTreeSet::new();
    for &u in &units {
        for &v in &units {
            triples.insert([u, v, residue(div(q, 1, mul(q, u, v)))]);
        }
    }
    let chart: Vec<_> = weights.iter().map(|w| w.map(residue)).collect();
    let mut fibers = std::collections::BTreeMap::<_, Clique>::new();
    for (i, &b) in p.iter().enumerate() {
        assert_eq!(chart[i], chart[b]);
        fibers.entry(chart[b]).or_default().insert(b);
    }
    assert_eq!(fibers.keys().copied().collect::<BTreeSet<_>>(), triples);
    assert!(fibers.values().all(|f| f.len() == g));
    let mut matrix = std::collections::BTreeMap::new();
    let mut clusters = BTreeSet::new();
    for (i, &v) in ids.iter().enumerate() {
        let mut counts = vec![0; p.len()];
        for &w in &near[v] {
            counts[p[local[w]]] += 1;
        }
        assert_eq!(
            matrix.entry(p[i]).or_insert_with(|| counts.clone()),
            &counts
        );
        assert_eq!(counts[p[i]], 3 * (d - 1));
        let mut hist = [0; 3];
        let mut group = Clique::from([p[i]]);
        for &b in &blocks {
            if b == p[i] {
                continue;
            }
            match counts[b] {
                0 => hist[0] += 1,
                n if n == d => hist[1] += 1,
                n if n == 3 * d => {
                    hist[2] += 1;
                    group.insert(b);
                }
                n => panic!("unexpected external degree {n}"),
            }
        }
        assert_eq!(hist, [l * l / g - g - 3 * (l - g), 3 * (l - g), g - 1]);
        assert_eq!(group.len(), g);
        clusters.insert(group);
    }
    assert_eq!(clusters, fibers.into_values().collect::<BTreeSet<_>>());
    let mut edges = 0;
    for &a in &blocks {
        for &b in &blocks {
            let same = chart[a] == chart[b];
            let latin = !same && (0..3).any(|j| chart[a][j] == chart[b][j]);
            let expected = if a == b {
                3 * (d - 1)
            } else if same {
                3 * d
            } else if latin {
                d
            } else {
                0
            };
            assert_eq!(matrix[&a][b], expected);
            assert_eq!(matrix[&a][b], matrix[&b][a]);
            let edge = a != b && matrix[&a][b] > 0;
            assert_eq!(edge, (a != b && same) || latin);
            edges += usize::from(edge && a < b);
        }
    }
    println!(
        "matrix_q={q} d={d} cube={cube} entries={} fibers={} edges={edges}",
        blocks.len() * blocks.len(),
        triples.len()
    );
    check_projectors(q, d, g, &matrix);
    assert_eq!(clusters.len() * g, blocks.len());
    assert_eq!(clusters.into_iter().flatten().collect::<Clique>(), blocks);
    println!(
        "hist_q={q} d={d} cube={cube} rows={} blocks={} zero={} single={} triple={}",
        ids.len(),
        blocks.len(),
        l * l / g - g - 3 * (l - g),
        3 * (l - g),
        g - 1
    );
}

// Direct weight graph. The d-th power records cosets of the subgroup
// of order d. Normalize by the first entry for the common-residue case.
fn order_nineteen() {
    let q = 19;
    let mut weights = Vec::new();
    for x in 1..q {
        for y in 1..q {
            weights.push([x, y, div(q, 1, mul(q, x, y))]);
        }
    }
    let ids: Vec<_> = (0..weights.len()).collect();
    let near: Vec<Clique> = ids
        .iter()
        .map(|&v| {
            ids.iter()
                .copied()
                .filter(|&w| v != w && (0..3).any(|k| weights[v][k] == weights[w][k]))
                .collect()
        })
        .collect();
    assert!(near.iter().all(|row| row.len() == 51));
    for d in [1, 2, 3, 6, 9, 18] {
        for cube in [false, true] {
            if cube && ((q - 1) / d).checked_rem(3) != Some(0) {
                continue;
            }
            let mut names = std::collections::BTreeMap::new();
            let mut labels = Vec::new();
            for (v, a) in weights.iter().enumerate() {
                let key = a.map(|u| {
                    let t = if cube { div(q, u, a[0]) } else { u };
                    (0..d).fold(1, |acc, _| mul(q, acc, t))
                });
                labels.push(*names.entry(key).or_insert(v));
            }
            check_rows(q, &ids, &near, &labels, d, cube, &weights);
        }
    }
}

fn check_partitions(
    q: usize,
    ids: &[usize],
    coordinates: &[(Perm, [usize; 3])],
    observed: &BTreeSet<Vec<usize>>,
    near: &[Clique],
) -> [usize; 2] {
    let mut pos = vec![usize::MAX; coordinates.len()];
    for (i, &v) in ids.iter().enumerate() {
        pos[v] = i;
    }
    let n = ids.len();
    let identity: Vec<_> = (0..n).collect();
    // By transitivity each pair orbit has a representative (0,b).
    assert_eq!(observed.iter().map(|p| p[0]).collect::<Clique>().len(), n);
    let mut found = BTreeSet::from([identity.clone()]);
    for b in 1..n {
        let mut principal = identity.clone();
        for p in observed {
            merge_blocks(&mut principal, pos[p[0]], pos[p[b]]);
        }
        if found.contains(&principal) {
            continue;
        }
        let mut joins = Vec::new();
        for labels in &found {
            let mut next = labels.clone();
            for (i, &v) in principal.iter().enumerate() {
                merge_blocks(&mut next, i, v);
            }
            joins.push(next);
        }
        found.extend(joins);
    }
    // A permutation preserves a partition iff it permutes its blocks.
    for labels in &found {
        for p in observed {
            let mut image = identity.clone();
            for (i, &v) in p.iter().enumerate() {
                image[labels[i]] = labels[pos[v]];
            }
            for (i, &v) in p.iter().enumerate() {
                assert_eq!(image[labels[i]], labels[pos[v]]);
            }
        }
    }

    let mut predicted = BTreeSet::new();
    let mut extra = 0;
    let mut checks = 0;
    let mut exceptional = 0;
    for d in 1..q {
        if (q - 1).checked_rem(d) != Some(0) {
            continue;
        }
        let inside = |u: usize| (0..d).fold(1, |a, _| mul(q, a, u)) == 1;
        assert_eq!((1..q).filter(|&u| inside(u)).count(), d);
        let mut small = identity.clone();
        let mut large = identity.clone();
        for (i, &v) in ids.iter().enumerate() {
            for (j, &w) in ids.iter().enumerate() {
                let r: [usize; 3] =
                    std::array::from_fn(|k| div(q, coordinates[v].1[k], coordinates[w].1[k]));
                if r.into_iter().all(inside) {
                    small[i] = small[i].min(j);
                }
                if r.into_iter().all(|u| inside(div(q, u, r[0]))) {
                    large[i] = large[i].min(j);
                }
            }
        }
        assert_eq!(small.iter().filter(|&&v| v == 0).count(), d * d);
        // Test the actual partition recovered by permutation orbits.
        // A single pass over the graph computes all counts for a source.
        for (cube, labels) in [(false, &small), (true, &large)] {
            if cube && small == large {
                continue;
            }
            let p = found.get(labels).unwrap();
            let weights: Vec<_> = ids.iter().map(|&v| coordinates[v].1).collect();
            check_rows(q, ids, near, p, d, cube, &weights);
            let blocks: Clique = p.iter().copied().collect();
            let mut by_source = std::collections::BTreeMap::new();
            for (i, &v) in ids.iter().enumerate() {
                let mut totals = vec![0; n];
                for (j, &w) in ids.iter().enumerate() {
                    if near[v].contains(&w) {
                        totals[p[j]] += 1;
                    }
                }
                assert_eq!(
                    by_source.entry(p[i]).or_insert_with(|| totals.clone()),
                    &totals
                );
                for &target in &blocks {
                    checks += 1;
                    if p[i] == target {
                        assert_eq!(totals[target], 3 * (d - 1));
                        continue;
                    }
                    let hits = (0..3)
                        .filter(|&k| {
                            let u = div(q, coordinates[v].1[k], coordinates[ids[target]].1[k]);
                            inside(if cube { mul(q, u, mul(q, u, u)) } else { u })
                        })
                        .count();
                    assert!(hits <= 1 || (cube && hits == 3));
                    assert_eq!(totals[target], d * hits);
                    exceptional += usize::from(totals[target] == 3 * d);
                }
            }
        }
        assert!(predicted.insert(small.clone()));
        if ((q - 1) / d).checked_rem(3) == Some(0) {
            assert_eq!(large.iter().filter(|&&v| v == 0).count(), 3 * d * d);
            assert!(predicted.insert(large));
            extra += 1;
        } else {
            assert_eq!(small, large);
        }
    }
    assert_eq!(found, predicted);
    assert_eq!(exceptional > 0, q == 7);
    println!(
        "equitable_q={q} partitions={} vertex_block_checks={checks} exceptional={exceptional}",
        found.len()
    );
    [found.len(), extra]
}

fn check_automorphisms(
    q: usize,
    vertices: &Clique,
    classes: &BTreeSet<BTreeSet<Clique>>,
    coordinates: &[(Perm, [usize; 3])],
    near: &[Clique],
) -> [usize; 6] {
    let net = Net::from_classes(vertices, classes);
    let n = 3 * net.t;
    let mut observed = BTreeSet::new();
    for sigma in AXES {
        net.enumerate(&vec![n; n], sigma, &mut observed);
    }
    let ids: Vec<_> = vertices.iter().copied().collect();
    for perm in &observed {
        assert_eq!(perm.iter().copied().collect::<Clique>(), *vertices);
        for (i, &u) in ids.iter().enumerate() {
            for (j, &v) in ids[..i].iter().enumerate() {
                assert_eq!(near[u].contains(&v), near[perm[i]].contains(&perm[j]));
            }
        }
    }
    let lookup: std::collections::BTreeMap<_, _> =
        vertices.iter().map(|&v| (coordinates[v].1, v)).collect();
    let mut predicted = BTreeSet::new();
    let mut expected_fix = BTreeSet::new();
    let mut phi = 0;
    for power in 1..=net.t {
        let power_map: Vec<_> = (0..q)
            .map(|x| (0..power).fold(1, |a, _| mul(q, a, x)))
            .collect();
        if power_map.iter().copied().collect::<BTreeSet<_>>().len() != q {
            continue;
        }
        phi += 1;
        for [i, j, k] in AXES {
            for a in lookup.keys() {
                let permutation: Vec<usize> = ids
                    .iter()
                    .map(|&v| {
                        let [x, y, z] = coordinates[v].1.map(|u| power_map[u]);
                        let mut target = [0; 3];
                        target[i] = mul(q, a[0], x);
                        target[j] = mul(q, a[1], y);
                        target[k] = mul(q, a[2], z);
                        lookup[&target]
                    })
                    .collect();
                if *a == [1; 3] {
                    assert!(expected_fix.insert(permutation.clone()));
                }
                assert!(predicted.insert(permutation));
            }
        }
    }
    assert_eq!(observed.len(), 6 * net.t * net.t * phi);
    assert_eq!(observed, predicted);
    assert_eq!(expected_fix.len(), 6 * phi);
    let [translations, stabilizer, conjugations] =
        check_split(q, &ids, &lookup, coordinates, &observed, &expected_fix);
    let [parts, extra] = check_partitions(q, &ids, coordinates, &observed, near);
    [
        observed.len(),
        translations,
        stabilizer,
        conjugations,
        parts,
        extra,
    ]
}

fn check_cliques(
    q: usize,
    near: &[Clique],
    coordinates: &[(Perm, [usize; 3])],
    roots: &[usize],
) -> [usize; 16] {
    let mut observed = BTreeSet::new();
    maximal_cliques(
        near,
        &mut Clique::new(),
        (0..near.len()).collect(),
        Clique::new(),
        &mut observed,
    );
    let recovered = graph_lines(near, &observed);
    let mut lines = BTreeSet::new();
    let mut signs = BTreeSet::new();
    let mut triangles = BTreeSet::new();
    let mut singleton = BTreeSet::new();
    let mut charts = std::collections::BTreeMap::<Perm, Vec<usize>>::new();
    for (v, (s, _)) in coordinates.iter().enumerate() {
        charts.entry(*s).or_default().push(v);
    }
    for vertices in charts.values() {
        let at = |v: usize| coordinates[v].1;
        assert_eq!(vertices.len(), (q - 1).pow(2));
        if q == 2 {
            singleton.insert(Clique::from([vertices[0]]));
            continue;
        }
        if q >= 4 {
            for pos in 0..3 {
                for r in 1..q {
                    let line: Clique = vertices
                        .iter()
                        .copied()
                        .filter(|&v| at(v)[pos] == r)
                        .collect();
                    assert_eq!(line.len(), q - 1);
                    assert!(lines.insert(line));
                }
            }
        }
        if roots.len() == 2 {
            for &u in vertices {
                let s: Clique = vertices
                    .iter()
                    .copied()
                    .filter(|&v| (0..3).all(|i| roots.contains(&div(q, at(u)[i], at(v)[i]))))
                    .collect();
                assert_eq!(s.len(), 4);
                signs.insert(s);
            }
        }
        let matches = |a: usize, b: usize| (0..3).find(|&i| at(a)[i] == at(b)[i]);
        for (n, &u) in vertices.iter().enumerate() {
            for (m, &v) in vertices[..n].iter().enumerate() {
                let Some(pos) = matches(u, v) else { continue };
                if (0..3).all(|i| roots.contains(&div(q, at(u)[i], at(v)[i]))) {
                    continue;
                }
                for &w in &vertices[..m] {
                    if at(w)[pos] != at(u)[pos]
                        && matches(w, u).is_some()
                        && matches(w, v).is_some()
                    {
                        assert!(triangles.insert(Clique::from([u, v, w])));
                    }
                }
            }
        }
    }
    assert_eq!(recovered.len(), charts.len());
    let mut candidates = 0;
    let mut extra_candidates = 0;
    let mut directions = 0;
    let mut incidence = 0;
    let mut block_line = 0;
    let (mut partitions, mut exceptional_parts) = (0, 0);
    let (mut graph_autos, mut translations, mut stabilizers, mut conjugations) = (0, 0, 0, 0);
    for (component, detected) in recovered {
        let s = coordinates[*component.first().unwrap()].0;
        assert_eq!(component, charts[&s].iter().copied().collect());
        if q < 4 {
            continue;
        }
        let true_lines: BTreeSet<_> = lines
            .iter()
            .filter(|l| l.is_subset(&component))
            .cloned()
            .collect();
        candidates += detected.len();
        extra_candidates += detected.difference(&true_lines).count();
        if q == 4 {
            assert!(true_lines.is_subset(&detected));
            assert_eq!(detected.len(), 27);
            assert_eq!(detected.len() - true_lines.len(), 18);
            continue;
        }
        assert_eq!(detected, true_lines);
        let t = q - 1;
        let mut classes = BTreeSet::new();
        for l in &detected {
            let class: BTreeSet<_> = detected
                .iter()
                .filter(|m| *m == l || l.is_disjoint(m))
                .cloned()
                .collect();
            assert_eq!(class.len(), t);
            for &v in &component {
                assert_eq!(class.iter().filter(|m| m.contains(&v)).count(), 1);
            }
            assert!(detected
                .iter()
                .all(|m| class.contains(m) || l.intersection(m).count() == 1));
            classes.insert(class);
        }
        assert_eq!(classes.len(), 3);
        directions += classes.len();
        let [na, nt, ns, nc, np, ne] =
            check_automorphisms(q, &component, &classes, coordinates, near);
        graph_autos += na;
        translations += nt;
        stabilizers += ns;
        conjugations += nc;
        partitions += np;
        exceptional_parts += ne;
        for pos in [0, 1, 2] {
            let predicted: BTreeSet<Clique> = (1..q)
                .map(|a| {
                    component
                        .iter()
                        .copied()
                        .filter(|&v| coordinates[v].1[pos] == a)
                        .collect()
                })
                .collect();
            assert!(classes.contains(&predicted));
            for l in &predicted {
                for m in &detected {
                    incidence += 1;
                    let size = if l == m {
                        t
                    } else if predicted.contains(m) {
                        0
                    } else {
                        1
                    };
                    assert_eq!(l.intersection(m).count(), size);
                }
            }
        }
        let blocks: Vec<_> = signs.iter().filter(|b| b.is_subset(&component)).collect();
        for &b in &blocks {
            assert!(blocks.iter().all(|d| *d == b || b.is_disjoint(d)));
            for l in &detected {
                block_line += 1;
                let a = coordinates[*b.first().unwrap()].1;
                let d = coordinates[*l.first().unwrap()].1;
                let pos = (0..3)
                    .find(|&i| l.iter().all(|&v| coordinates[v].1[i] == d[i]))
                    .unwrap();
                let expected = if roots.contains(&div(q, d[pos], a[pos])) {
                    2
                } else {
                    0
                };
                assert_eq!(b.intersection(l).count(), expected);
            }
        }
    }
    for (s, vertices) in &charts {
        let mut counts = [0usize; 4];
        let mut parameters = BTreeSet::new();
        let mut sign_vertices = BTreeSet::new();
        let mut biggest = 0;
        let mut maxima = 0;
        for c in &observed {
            let &first = c.first().unwrap();
            if coordinates[first].0 != *s {
                continue;
            }
            assert!(c.iter().all(|&v| coordinates[v].0 == *s));
            if c.len() > biggest {
                biggest = c.len();
                maxima = 0;
            }
            if c.len() == biggest {
                maxima += 1;
            }
            let at = |v: usize| coordinates[v].1;
            if c.len() == 1 {
                counts[0] += 1;
            } else if (0..3).any(|i| c.iter().all(|&v| at(v)[i] == at(first)[i])) {
                counts[1] += 1;
            } else if c.len() == 4 {
                counts[2] += 1;
                for &x in c {
                    assert!(sign_vertices.insert(x));
                    let block: Clique = vertices
                        .iter()
                        .copied()
                        .filter(|&y| (0..3).all(|i| roots.contains(&div(q, at(x)[i], at(y)[i]))))
                        .collect();
                    assert_eq!(c, &block);
                }
            } else {
                assert_eq!(c.len(), 3);
                counts[3] += 1;
                // Recover the unique ordered triangle from the three edge positions.
                let mut labels = 0;
                for &x in c {
                    for &y in c {
                        if x == y || at(x)[0] != at(y)[0] {
                            continue;
                        }
                        let z = *c.iter().find(|&&v| v != x && v != y).unwrap();
                        if at(x)[1] == at(z)[1] && at(y)[2] == at(z)[2] {
                            let r = div(q, at(y)[1], at(x)[1]);
                            assert_ne!(mul(q, r, r), 1);
                            assert_eq!(r, div(q, at(z)[0], at(x)[0]));
                            assert!(parameters.insert((x, r)));
                            labels += 1;
                        }
                    }
                }
                assert_eq!(labels, 1);
            }
        }
        let t = q - 1;
        let g = roots.len();
        let expected = [
            usize::from(q == 2),
            if q >= 4 { 3 * t } else { 0 },
            if g == 2 { t * t / 4 } else { 0 },
            t * t * (t - g),
        ];
        assert_eq!(counts, expected);
        assert_eq!(sign_vertices.len(), if g == 2 { vertices.len() } else { 0 });
        assert_eq!(biggest, if q == 3 { 4 } else { t });
        assert_eq!(
            maxima,
            match q {
                2 | 3 => 1,
                4 => 27,
                5 => 16,
                _ => 3 * t,
            }
        );
        for &x in vertices {
            for r in 1..q {
                assert_eq!(parameters.contains(&(x, r)), mul(q, r, r) != 1);
            }
        }
    }
    let mut expected = BTreeSet::new();
    for group in [&singleton, &lines, &signs, &triangles] {
        for c in group {
            assert!(expected.insert(c.clone()));
        }
    }
    assert_eq!(observed, expected);
    let max = observed.iter().map(Clique::len).max().unwrap();
    assert_eq!(max, if q == 3 { 4 } else { q - 1 });
    let largest = observed.iter().filter(|c| c.len() == max).count();
    if q > 5 {
        assert_eq!(largest, lines.len());
    }
    if q == 5 {
        assert_eq!(largest, lines.len() + signs.len());
    }
    [
        singleton.len(),
        lines.len(),
        signs.len(),
        triangles.len(),
        largest,
        candidates,
        extra_candidates,
        directions,
        incidence,
        block_line,
        graph_autos,
        translations,
        stabilizers,
        conjugations,
        partitions,
        exceptional_parts,
    ]
}

fn primitive_control() {
    let q = 8;
    let mut coordinates = Vec::new();
    for x in 1..q {
        assert_eq!(mul(q, x, div(q, 1, x)), 1);
        for y in 1..q {
            coordinates.push(([0, 1, 2, 3], [x, y, div(q, 1, mul(q, x, y))]));
        }
    }
    let n = coordinates.len();
    let near: Vec<Clique> = (0..n)
        .map(|v| {
            (0..n)
                .filter(|&w| v != w && (0..3).any(|i| coordinates[v].1[i] == coordinates[w].1[i]))
                .collect()
        })
        .collect();
    let mut cliques = BTreeSet::new();
    maximal_cliques(
        &near,
        &mut Clique::new(),
        (0..n).collect(),
        Clique::new(),
        &mut cliques,
    );
    let components = graph_lines(&near, &cliques);
    assert_eq!(components.len(), 1);
    let (vertices, lines) = &components[0];
    let classes: BTreeSet<BTreeSet<Clique>> = lines
        .iter()
        .map(|l| {
            lines
                .iter()
                .filter(|m| *m == l || l.is_disjoint(m))
                .cloned()
                .collect()
        })
        .collect();
    assert_eq!(classes.len(), 3);
    assert!(classes.iter().all(|c| c.len() == 7));
    let [autos, _, _, _, parts, _] =
        check_automorphisms(q, vertices, &classes, &coordinates, &near);
    assert_eq!((n, autos, parts), (49, 1764, 2));
    println!("weight_control Q={q} vertices={n} graph_autos={autos} partitions={parts}");
}

fn main() {
    order_nineteen();
    primitive_control();
    let groups = all_subgroups();
    for q in [2usize, 3, 4, 5, 7, 9] {
        let t = q - 1;
        let eye = images(q, Elem { s: ID, d: ONE });
        let roots: Vec<_> = (1..q).filter(|&r| mul(q, r, r) == 1).collect();
        let mut totals = [0usize; 6];
        let mut distinct = 0;
        let mut orbits = 0;
        let mut central = 0;
        let mut products = 0;
        let mut pairs = 0;
        let mut twists = 0;
        let mut geometry = [0; 13];
        let mut triple_checks = 0usize;
        let mut joint = 0usize;
        let mut pairwise_only = 0usize;
        let mut line_extensions = 0usize;
        let mut exceptional = 0usize;
        let mut clique_stats = [0usize; 16];
        let mut meets = [0usize; 4];
        let mut normalizers = 0;
        let mut commutators = 0;
        for h in &groups {
            let mut maps = Vec::new();
            let mut lifts = Vec::new();
            for &s in h {
                for code in 0..t.pow(4) {
                    let d = digits(code, t).map(|v| v + 1);
                    let x = images(q, Elem { s, d });
                    let i = inverse(q, x);
                    assert_eq!(compose(q, x, i), eye);
                    maps.push((x, i));
                    if s != ID && compose(q, x, x) == i {
                        let (r, b) = coordinates(q, s, d);
                        lifts.push((x, i, s, r, b));
                    }
                }
            }
            totals[0] += maps.len();
            totals[1] += lifts.len();
            let mut family = BTreeSet::new();
            let mut triples = std::collections::BTreeMap::new();
            let mut by_position = std::collections::BTreeMap::new();
            let mut degree = std::collections::BTreeMap::new();
            let mut inverters_by_lift = std::collections::BTreeMap::new();
            let mut lifts_in_family = BTreeSet::new();
            let mut projections = BTreeSet::new();
            for (x, y, s, r, b) in lifts {
                // An index-two extension of <x> must normalize it. In the
                // noncommutative case, any outside member exchanges x and y=x⁻¹.
                // Check its square and test closure directly.
                let mut normalizer = Vec::new();
                let mut groups = BTreeSet::new();
                let mut outside = BTreeSet::new();
                for (a, i) in &maps {
                    if carries(q, a, &x, &x) {
                        normalizer.push((a, i));
                        continue;
                    }
                    if !carries(q, a, &x, &y) {
                        continue;
                    }
                    normalizer.push((a, i));
                    if ![eye, x, y].contains(&compose(q, *a, *a)) {
                        continue;
                    }
                    let mut set = [eye, x, y, *a, compose(q, *a, x), compose(q, *a, y)];
                    set.sort();
                    assert!(set.windows(2).all(|p| p[0] != p[1]));
                    for &u in &set {
                        assert!(set.contains(&inverse(q, u)));
                        for &v in &set {
                            assert!(set.contains(&compose(q, u, v)));
                        }
                        if ![eye, x, y].contains(&u) {
                            assert_eq!(compose(q, u, u), eye);
                            assert_ne!(compose(q, u, x), compose(q, x, u));
                            assert!(carries(q, &u, &x, &y));
                        }
                    }
                    groups.insert(set);
                    assert!(outside.insert(*a));
                }
                let rev = h.iter().any(|w| (0..4).all(|j| w[s[j]] == s[s[w[j]]]));
                if !rev {
                    totals[2] += 1;
                }
                if !rev || r != 1 {
                    assert!(groups.is_empty());
                    continue;
                }
                totals[3] += 1;
                assert!(lifts_in_family.insert(x));
                projections.insert(s);
                totals[4] += outside.len();
                assert!(inverters_by_lift.insert(x, outside.clone()).is_none());
                totals[5] += groups.len();
                assert_eq!(groups.len(), roots.len().pow(2));
                assert_eq!(outside.len(), 3 * groups.len());
                let f = (0..4).find(|&j| s[j] == j).unwrap();
                let triple: Vec<_> = (0..4).filter(|&i| i != f).map(|i| b[i]).collect();
                assert_eq!(triple.len(), 3);
                assert_eq!(triple.iter().fold(1, |a, &b| mul(q, a, b)), 1);
                assert!(triples.insert(x, (s, triple)).is_none());
                assert!(by_position.insert(x, [0usize; 3]).is_none());
                assert!(degree.insert(x, [0usize; 2]).is_none());
                let e = witness(q, s, b);
                let ei = inverse(q, e);
                let mut labels = BTreeSet::new();
                for set in groups {
                    family.insert(set);
                    let mut values = BTreeSet::new();
                    for &u in &set {
                        if ![eye, x, y].contains(&u) {
                            assert!(outside.remove(&u));
                            values.insert(signs(q, f, compose(q, compose(q, ei, u), e)));
                        }
                    }
                    assert_eq!(values.len(), 1);
                    assert!(labels.insert(*values.first().unwrap()));
                    // Only a conjugator permuting the two order-three elements can
                    // take this set to another six-element subgroup through x.
                    for &(a, i) in &normalizer {
                        let mut image = set.map(|v| compose(q, compose(q, *a, v), *i));
                        image.sort();
                        assert_eq!(image, set);
                    }
                }
                assert!(outside.is_empty());
            }
            // Count distinct sets after combining both order-three generators.
            if family.is_empty() {
                assert!(lifts_in_family.is_empty());
                continue;
            }
            let &x = lifts_in_family.first().unwrap();
            let &s = projections.first().unwrap();
            let vertices: BTreeSet<_> = h
                .iter()
                .map(|w| {
                    let mut v = ID;
                    for j in 0..4 {
                        v[w[j]] = w[s[j]];
                    }
                    v
                })
                .collect();
            assert_eq!(vertices, projections);
            let a = vertices.len();
            let element_class: BTreeSet<_> = maps
                .iter()
                .map(|&(b, i)| compose(q, compose(q, b, x), i))
                .collect();
            assert_eq!(element_class, lifts_in_family);
            assert_eq!(element_class.len(), a * t * t);
            assert_eq!(family.len() * 2, roots.len().pow(2) * a * t * t);
            for set in &family {
                assert_eq!(set.iter().filter(|v| element_class.contains(*v)).count(), 2);
            }
            distinct += family.len();
            let mut n = 0;
            let mut fibers = std::collections::BTreeMap::new();
            let mut rotations = BTreeSet::new();
            while let Some(&set) = family.first() {
                let mut orbit = BTreeSet::new();
                let mut reps = Vec::new();
                let mut normal = 0;
                let mut nset = BTreeSet::new();
                for &(a, i) in &maps {
                    let mut image = set.map(|v| compose(q, compose(q, a, v), i));
                    image.sort();
                    normal += usize::from(image == set);
                    if image == set {
                        nset.insert(a);
                    }
                    if orbit.insert(image) {
                        reps.push((a, i));
                    }
                }
                assert_eq!(normal, 6 * t * t);
                let cset: BTreeSet<_> = nset
                    .iter()
                    .copied()
                    .filter(|a| set.iter().all(|b| carries(q, a, b, b)))
                    .collect();
                assert_eq!(cset.len(), t * t);
                let center: BTreeSet<_> = nset
                    .iter()
                    .copied()
                    .filter(|a| nset.iter().all(|b| carries(q, a, b, b)))
                    .collect();
                assert_eq!(center, cset);
                assert_eq!(cset, predicted_center(q, h, &set, eye));
                central += cset.len();
                let mut prod = BTreeSet::new();
                for &c in &cset {
                    for s in set {
                        assert!(prod.insert(compose(q, s, c)));
                    }
                }
                assert_eq!(prod, nset);
                products += prod.len();
                let rot = set.into_iter().find(|v| element_class.contains(v)).unwrap();
                let ri = inverse(q, rot);
                let rn: BTreeSet<_> = maps
                    .iter()
                    .filter(|(g, _)| carries(q, g, &rot, &rot) || carries(q, g, &rot, &ri))
                    .map(|p| p.0)
                    .collect();
                assert_eq!(rn, nset);
                // Check the set of individual commutators, before taking its closure.
                let mut derived = BTreeSet::new();
                for &b in &nset {
                    for &c in &nset {
                        let d = compose(q, compose(q, b, c), inverse(q, compose(q, c, b)));
                        derived.insert(d);
                        commutators += 1;
                    }
                }
                assert_eq!(derived, BTreeSet::from([eye, rot, ri]));
                for &(g, i) in &maps {
                    assert_eq!(
                        nset.contains(&g),
                        nset.iter()
                            .all(|&b| nset.contains(&compose(q, compose(q, g, b), i)))
                    );
                }
                // Transport the whole normalizer to each conjugate subgroup.
                // Record class indices so a repeated class in a fiber fails.
                for (g, i) in reps {
                    let conj = |&b: &Images| compose(q, compose(q, g, b), i);
                    let key = nset.iter().map(conj).collect::<BTreeSet<_>>();
                    let rkey = derived.iter().map(conj).collect::<BTreeSet<_>>();
                    rotations.insert(rkey.clone());
                    let entry = fibers
                        .entry(key)
                        .or_insert_with(|| (rkey.clone(), BTreeSet::new(), BTreeSet::new()));
                    assert_eq!(entry.0, rkey);
                    assert!(entry.1.insert(n));
                    assert!(entry
                        .2
                        .insert(set.iter().map(conj).collect::<BTreeSet<_>>()));
                }
                assert_eq!(orbit.len() * 2, a * t * t);
                assert_eq!(orbit.len() * normal, maps.len());
                assert_eq!(orbit.iter().filter(|set| set.contains(&x)).count(), 1);
                if h.len() == 24 {
                    assert_eq!(a, 8);
                }
                for s in orbit {
                    assert!(family.remove(&s));
                }
                n += 1;
            }
            assert_eq!(n, roots.len().pow(2));
            assert_eq!(rotations.len(), fibers.len());
            assert_eq!(2 * fibers.len(), a * t * t);
            let mut all_joins = Vec::new();
            for (idx, (normal, (rot, classes, sets))) in fibers.iter().enumerate() {
                assert_eq!(classes.len(), n);
                let z2: BTreeSet<_> = normal
                    .iter()
                    .copied()
                    .filter(|c| {
                        compose(q, *c, *c) == eye && normal.iter().all(|v| carries(q, c, v, v))
                    })
                    .collect();
                assert_eq!(z2.len(), roots.len().pow(2));
                let full = generated(q, eye, sets.iter().flatten().copied().collect());
                let projected = rot.iter().map(|v| v.map(|p| p.0)).collect::<BTreeSet<_>>();
                let diagonal = full
                    .iter()
                    .filter(|v| v.iter().enumerate().all(|(i, p)| p.0 == i))
                    .copied()
                    .collect::<BTreeSet<_>>();
                assert_eq!(diagonal, z2);
                all_joins.push((rot, projected, diagonal, full.clone()));
                assert_eq!(full.len(), if q == 2 || q == 4 { 6 } else { 24 });
                // Use every possible starting subgroup and both generators
                // of the rotation group, with each of the three reflections.
                for base in sets {
                    for &x in rot {
                        if x == eye {
                            continue;
                        }
                        for &z in base.difference(rot) {
                            let mut twisted = BTreeSet::new();
                            for &c in &z2 {
                                let t = generated(q, eye, BTreeSet::from([x, compose(q, z, c)]));
                                assert!(twisted.insert(t));
                                twists += 1;
                            }
                            assert_eq!(&twisted, sets);
                        }
                    }
                    let mut predicted = BTreeSet::new();
                    for &b in base {
                        for &c in &z2 {
                            assert!(predicted.insert(compose(q, b, c)));
                        }
                    }
                    assert_eq!(predicted, full);
                }
                let mut joins = BTreeSet::new();
                for a in sets {
                    for b in sets {
                        if a >= b {
                            continue;
                        }
                        assert_eq!(&(a & b), rot);
                        let join = generated(q, eye, a | b);
                        assert_eq!(join.len(), 12);
                        let signs = &join & &z2;
                        assert_eq!(signs.len(), 2);
                        let mut product = BTreeSet::new();
                        for &s in a {
                            for &c in &signs {
                                assert!(product.insert(compose(q, s, c)));
                            }
                        }
                        assert_eq!(join, product);
                        assert!(joins.insert(join));
                        pairs += 1;
                    }
                }
                for (sum, number) in geometry.iter_mut().zip(interval(
                    q,
                    eye,
                    rot,
                    &full,
                    sets,
                    &joins,
                    if idx == 0 { &maps } else { &[] },
                )) {
                    *sum += number;
                }
            }
            let mut near = vec![BTreeSet::new(); all_joins.len()];
            for (i, (r, proj, d, j)) in all_joins.iter().enumerate() {
                for (idx, (s, proj2, e, l)) in all_joins[..i].iter().enumerate() {
                    assert_eq!(r.intersection(s).count(), 1);
                    let same = proj == proj2;
                    let meet = j & l;
                    let diag = d & e;
                    let signs = roots.len();
                    assert_eq!(diag.len(), if same { signs * signs } else { signs });
                    assert!(meet.iter().all(|&m| compose(q, m, m) == eye));
                    let extra = &meet - &diag;
                    let first = r.iter().find(|&&x| x != eye).unwrap();
                    let second = s.iter().find(|&&x| x != eye).unwrap();
                    assert_eq!(
                        extra,
                        &inverters_by_lift[first] & &inverters_by_lift[second]
                    );
                    if same {
                        assert_eq!(d, e);
                        if !extra.is_empty() {
                            near[i].insert(idx);
                            near[idx].insert(i);
                        }
                        for x in r.iter().filter(|&&x| x != eye) {
                            let (h, a) = &triples[x];
                            let y = s
                                .iter()
                                .find(|&&y| y != eye && triples[&y].0 == *h)
                                .unwrap();
                            let b = &triples[y].1;
                            let equal = a.iter().zip(b).filter(|(u, v)| u == v).count();
                            assert_eq!(equal, usize::from(!extra.is_empty()));
                            for w in [x, y] {
                                degree.get_mut(w).unwrap()[equal] += 1;
                                if let Some(i) = a.iter().zip(b).position(|(u, v)| u == v) {
                                    by_position.get_mut(w).unwrap()[i] += 1;
                                }
                            }
                        }
                    } else {
                        let scalar = roots
                            .iter()
                            .map(|&c| std::array::from_fn(|k| (k, c)))
                            .collect::<BTreeSet<Images>>();
                        assert_eq!(diag, scalar);
                    }
                    for &b in &extra {
                        assert!(b.iter().enumerate().any(|(k, p)| p.0 != k));
                        for t in [r, s] {
                            for x in t.iter() {
                                assert!(carries(q, &b, x, &inverse(q, *x)));
                            }
                        }
                        let coset = diag
                            .iter()
                            .map(|&c| compose(q, b, c))
                            .collect::<BTreeSet<_>>();
                        assert_eq!(coset, extra);
                    }
                    assert_eq!(
                        meet.len(),
                        diag.len() * (1 + usize::from(!extra.is_empty()))
                    );
                    meets[2 * usize::from(!same) + usize::from(!extra.is_empty())] += 1;
                }
            }
            for (i, (r, proj, d, j)) in all_joins.iter().enumerate() {
                let x = r.iter().find(|&&x| x != eye).unwrap();
                let (h, a) = &triples[x];
                let orient = |s: &BTreeSet<Images>| {
                    *s.iter()
                        .find(|&&y| y != eye && triples[&y].0 == *h)
                        .unwrap()
                };
                for (m, (s, p, _, l)) in all_joins[..i].iter().enumerate() {
                    if p != proj {
                        continue;
                    }
                    let b = &triples[&orient(s)].1;
                    let adjacent = near[i].contains(&m);
                    let common = &near[i] & &near[m];
                    assert_eq!(common.len(), if adjacent { t } else { 6 });
                    let extra = &(j & l) - d;
                    let mut together = 0;
                    for (k, (u, f, _, v)) in all_joins.iter().enumerate() {
                        if f != proj || k == m || k == i {
                            continue;
                        }
                        let c = &triples[&orient(u)].1;
                        let aligned = (0..3).any(|pos| a[pos] == b[pos] && b[pos] == c[pos]);
                        let actual = extra.intersection(v).count();
                        assert_eq!(actual, if aligned { d.len() } else { 0 });
                        if aligned {
                            assert!(common.contains(&k));
                            together += 1;
                        }
                        if k < m {
                            triple_checks += 1;
                            assert_eq!(
                                j.intersection(l).filter(|e| v.contains(*e)).count(),
                                d.len() + actual
                            );
                            if aligned {
                                joint += 1;
                                let pos = (0..3)
                                    .find(|&pos| a[pos] == b[pos] && b[pos] == c[pos])
                                    .unwrap();
                                let extensions = &common & &near[k];
                                assert_eq!(extensions.len(), t - 3);
                                for &n in &extensions {
                                    let d = &triples[&orient(all_joins[n].0)].1;
                                    assert_eq!(d[pos], a[pos]);
                                }
                                line_extensions += extensions.len();
                            } else if adjacent && common.contains(&k) {
                                pairwise_only += 1;
                                let extensions = &common & &near[k];
                                for (u, v) in [(a, b), (b, c), (c, a)] {
                                    let ratios: Vec<_> = u
                                        .iter()
                                        .zip(v)
                                        .filter(|(x, y)| x != y)
                                        .map(|(&x, &y)| div(q, x, y))
                                        .collect();
                                    assert_eq!(ratios.len(), 2);
                                    let same = ratios[0] == ratios[1];
                                    assert_eq!(
                                        same,
                                        ratios[0] != 1 && mul(q, ratios[0], ratios[0]) == 1
                                    );
                                    assert_eq!(extensions.len(), usize::from(same));
                                }
                                for &n in &extensions {
                                    exceptional += 1;
                                    assert_eq!(roots.len(), 2);
                                    let d = &triples[&orient(all_joins[n].0)].1;
                                    let actual: BTreeSet<_> =
                                        [a, b, c, d].into_iter().cloned().collect();
                                    let mut predicted = BTreeSet::new();
                                    for &s in &roots {
                                        for &r in &roots {
                                            predicted.insert(vec![
                                                mul(q, a[0], s),
                                                mul(q, a[1], r),
                                                mul(q, a[2], mul(q, s, r)),
                                            ]);
                                        }
                                    }
                                    assert_eq!(actual, predicted);
                                }
                            }
                        }
                    }
                    assert_eq!(together, if adjacent { t - 2 } else { 0 });
                    if adjacent {
                        assert_eq!(common.len() - together, 2);
                    }
                }
            }
            let coordinates: Vec<(Perm, [usize; 3])> = all_joins
                .iter()
                .map(|(rot, _, _, _)| {
                    let (s, b) = rot
                        .iter()
                        .filter(|&&x| x != eye)
                        .map(|x| &triples[x])
                        .min_by_key(|(s, _)| *s)
                        .unwrap();
                    (*s, [b[0], b[1], b[2]])
                })
                .collect();
            for (total, count) in
                clique_stats
                    .iter_mut()
                    .zip(check_cliques(q, &near, &coordinates, &roots))
            {
                *total += count;
            }
            let mut charts = BTreeSet::new();
            for (s, v) in triples.values() {
                assert!(charts.insert((*s, v[0], v[1])));
            }
            for (x, [no, yes]) in degree {
                assert_eq!(by_position[&x], [t - 1; 3]);
                assert_eq!(yes, 3 * (t - 1));
                assert_eq!(no, (t - 1) * t.saturating_sub(2));
                assert_eq!(
                    triples
                        .values()
                        .filter(|(h, _)| *h == triples[&x].0)
                        .count(),
                    t * t
                );
            }
            normalizers += fibers.len();
            orbits += n;
        }
        let [maps, lifts, separate, eligible, inverters, incidences] = totals;
        assert!(separate > 0 && eligible > 0);
        assert_eq!(2 * distinct, incidences);
        let [intermediate, flags, point_pairs, line_pairs, complements, autos, images, kernels, ambient, stable, classes, conjugates, checks] =
            geometry;
        assert_eq!(intermediate, conjugates);
        let [same_only, same_extra, different_only, different_extra] = meets;
        let [singletons, lines, sign_cliques, max_triangles, largest, candidates, extra_candidates, directions, incidence, block_line, graph_autos, translations, stabilizers, conjugations, partitions, exceptional_parts] =
            clique_stats;
        println!("Q={q} distinct={distinct} orbits={orbits} maps={maps} lifts={lifts} separate={separate} eligible={eligible} inverters={inverters} incidences={incidences} central={central} products={products} normalizers={normalizers} commutators={commutators} twists={twists} pairs={pairs} intermediate={intermediate} flags={flags} point_pairs={point_pairs} line_pairs={line_pairs} complements={complements} autos={autos} images={images} kernels={kernels} ambient={ambient} stable={stable} classes={classes} conjugates={conjugates} checks={checks} same_only={same_only} same_extra={same_extra} different_only={different_only} different_extra={different_extra} triple_checks={triple_checks} joint={joint} pairwise_only={pairwise_only} line_extensions={line_extensions} exceptional={exceptional} projections={} singletons={singletons} lines={lines} sign_cliques={sign_cliques} max_triangles={max_triangles} largest={largest} candidates={candidates} false_hits={extra_candidates} directions={directions} line_tests={incidence} block_line={block_line} graph_autos={graph_autos} translations={translations} stabilizers={stabilizers} conjugations={conjugations} partitions={partitions} exceptional_parts={exceptional_parts}",normalizers/(t*t));
    }
}
