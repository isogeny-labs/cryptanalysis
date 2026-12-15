//! The large-prime graph: union-find, cycle closure, and 2-core peeling.
//!
//! Every harvested row is an **edge** of one multigraph on the large-prime
//! vertices plus a single virtual vertex `ROOT` that stands for "no large
//! prime":
//!
//! * a full relation (no large prime) is a self-loop at `ROOT`;
//! * a one-large-prime row is an edge `ROOT -- Q`;
//! * a two-large-prime row is an edge `Q1 -- Q2`.
//!
//! In that encoding a set of rows whose large primes cancel is exactly a cycle
//! of the multigraph, so union-find decides cycle closure: an edge whose
//! endpoints are already connected closes a cycle and the rows around it
//! combine into a relation in the base columns alone. A spanning forest of
//! `n` vertices in `c` components has `n - c` edges, so the first `n - c` edges
//! build the forest and every later edge closes a cycle; that identity is the
//! one proved in `lean/LpResidual.lean`.
//!
//! Peeling is the other half: a large-prime vertex of degree one can never sit
//! on a cycle, so its incident row is useless and is removed, which may expose
//! another degree-one vertex. What survives is the **2-core**, and its size is
//! the honest measure of how much of the harvest can ever become a relation.

/// Disjoint-set forest with union by size and path halving.
pub struct UnionFind {
    parent: Vec<u32>,
    size: Vec<u32>,
    /// Number of disjoint components.
    pub components: usize,
    /// Edges that joined two different components (forest edges).
    pub tree_edges: u64,
    /// Edges whose endpoints were already connected (cycle-closing edges).
    pub cycle_edges: u64,
}

impl UnionFind {
    /// `n` singleton vertices.
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n as u32).collect(),
            size: vec![1; n],
            components: n,
            tree_edges: 0,
            cycle_edges: 0,
        }
    }

    /// Number of vertices.
    pub fn len(&self) -> usize {
        self.parent.len()
    }

    /// Is the structure empty?
    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }

    /// Representative of `x`, with path halving.
    pub fn find(&mut self, mut x: u32) -> u32 {
        while self.parent[x as usize] != x {
            let gp = self.parent[self.parent[x as usize] as usize];
            self.parent[x as usize] = gp;
            x = gp;
        }
        x
    }

    /// Add the edge `(a, b)`. Returns `true` when it closed a cycle, i.e. when
    /// the two endpoints were already connected.
    pub fn add_edge(&mut self, a: u32, b: u32) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            self.cycle_edges += 1;
            return true;
        }
        let (big, small) = if self.size[ra as usize] >= self.size[rb as usize] {
            (ra, rb)
        } else {
            (rb, ra)
        };
        self.parent[small as usize] = big;
        self.size[big as usize] += self.size[small as usize];
        self.components -= 1;
        self.tree_edges += 1;
        false
    }
}

/// One harvested row's large-prime incidence: the auxiliary columns it touches.
#[derive(Clone, Debug)]
pub struct Incidence {
    /// Auxiliary (large-prime) column indices, 0, 1 or 2 of them.
    pub aux: Vec<u32>,
}

/// What survives recursive degree-one peeling of the large-prime hypergraph.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoreStats {
    /// Rows offered.
    pub rows: usize,
    /// Rows with no large prime: already complete, never peeled.
    pub rows_full: usize,
    /// Distinct large-prime vertices touched.
    pub vertices: usize,
    /// Rows removed by peeling.
    pub peeled_rows: usize,
    /// Vertices removed by peeling.
    pub peeled_vertices: usize,
    /// Rows surviving into the 2-core (large-prime rows only).
    pub core_rows: usize,
    /// Vertices surviving into the 2-core.
    pub core_vertices: usize,
}

impl CoreStats {
    /// Fraction of large-prime rows that survive peeling.
    pub fn survival(&self) -> f64 {
        let lp = self.rows - self.rows_full;
        if lp == 0 {
            0.0
        } else {
            self.core_rows as f64 / lp as f64
        }
    }
}

/// Recursively peel large-prime vertices of degree one and report the 2-core.
///
/// Rows with no large prime are complete relations and are counted but never
/// peeled. Peeling is pure bookkeeping on the incidence structure; it performs
/// no field arithmetic and is charged nothing.
pub fn two_core(rows: &[Incidence], aux_cols: usize) -> CoreStats {
    let mut st = CoreStats {
        rows: rows.len(),
        rows_full: rows.iter().filter(|r| r.aux.is_empty()).count(),
        ..Default::default()
    };
    // Incidence lists.
    let mut deg = vec![0u32; aux_cols];
    let mut incident: Vec<Vec<u32>> = vec![Vec::new(); aux_cols];
    for (i, r) in rows.iter().enumerate() {
        for &c in &r.aux {
            deg[c as usize] += 1;
            incident[c as usize].push(i as u32);
        }
    }
    st.vertices = deg.iter().filter(|&&d| d > 0).count();
    let mut row_alive: Vec<bool> = rows.iter().map(|r| !r.aux.is_empty()).collect();
    let mut queue: Vec<u32> = (0..aux_cols as u32)
        .filter(|&c| deg[c as usize] == 1)
        .collect();
    while let Some(c) = queue.pop() {
        if deg[c as usize] != 1 {
            continue;
        }
        // Its single live incident row.
        let Some(&ri) = incident[c as usize]
            .iter()
            .find(|&&ri| row_alive[ri as usize])
        else {
            deg[c as usize] = 0;
            continue;
        };
        row_alive[ri as usize] = false;
        st.peeled_rows += 1;
        deg[c as usize] = 0;
        st.peeled_vertices += 1;
        for &other in &rows[ri as usize].aux {
            if other != c && deg[other as usize] > 0 {
                deg[other as usize] -= 1;
                if deg[other as usize] == 1 {
                    queue.push(other);
                }
            }
        }
    }
    st.core_rows = row_alive.iter().filter(|&&a| a).count();
    st.core_vertices = deg.iter().filter(|&&d| d > 0).count();
    st
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forest_edge_count_identity_holds() {
        // n vertices, c components => exactly n - c forest edges, every later
        // edge closes a cycle. This is the identity `lean/LpResidual.lean`
        // proves; here it is checked on the executable structure.
        let n = 50usize;
        let mut uf = UnionFind::new(n);
        assert_eq!(uf.len(), n);
        assert!(!uf.is_empty());
        // Build 5 paths of 10 vertices each: 45 tree edges, 5 components.
        for comp in 0..5u32 {
            for k in 0..9u32 {
                let a = comp * 10 + k;
                let b = comp * 10 + k + 1;
                assert!(!uf.add_edge(a, b), "a path edge closed a cycle");
            }
        }
        assert_eq!(uf.components, 5);
        assert_eq!(uf.tree_edges as usize, n - uf.components);
        assert_eq!(uf.cycle_edges, 0);
        // Any further edge inside a component closes a cycle.
        assert!(uf.add_edge(0, 9));
        assert!(uf.add_edge(3, 7));
        assert_eq!(uf.cycle_edges, 2);
        assert_eq!(uf.tree_edges as usize, n - uf.components);
        // Joining two components is a tree edge again.
        assert!(!uf.add_edge(5, 15));
        assert_eq!(uf.components, 4);
        assert_eq!(uf.tree_edges as usize, n - uf.components);
    }

    #[test]
    fn find_is_consistent_under_path_halving() {
        let mut uf = UnionFind::new(16);
        for k in 0..15u32 {
            uf.add_edge(k, k + 1);
        }
        let r = uf.find(0);
        for k in 0..16u32 {
            assert_eq!(uf.find(k), r);
        }
        assert_eq!(uf.components, 1);
    }

    #[test]
    fn peeling_removes_exactly_the_tree_hanging_off_the_core() {
        // Vertices 0,1,2 form a triangle through rows 0,1,2 (the 2-core).
        // Row 3 hangs vertex 3 off vertex 0; row 4 hangs vertex 4 off vertex 3.
        let rows = vec![
            Incidence { aux: vec![0, 1] },
            Incidence { aux: vec![1, 2] },
            Incidence { aux: vec![2, 0] },
            Incidence { aux: vec![0, 3] },
            Incidence { aux: vec![3, 4] },
            Incidence { aux: vec![] },
        ];
        let st = two_core(&rows, 5);
        assert_eq!(st.rows, 6);
        assert_eq!(st.rows_full, 1);
        assert_eq!(st.vertices, 5);
        assert_eq!(st.core_rows, 3, "the triangle must survive");
        assert_eq!(st.core_vertices, 3);
        assert_eq!(st.peeled_rows, 2);
        assert_eq!(st.peeled_vertices, 2);
        assert!((st.survival() - 0.6).abs() < 1e-12);
    }

    #[test]
    fn a_pure_tree_peels_away_completely() {
        let rows = vec![
            Incidence { aux: vec![0, 1] },
            Incidence { aux: vec![1, 2] },
            Incidence { aux: vec![2, 3] },
        ];
        let st = two_core(&rows, 4);
        assert_eq!(st.core_rows, 0);
        assert_eq!(st.core_vertices, 0);
        assert_eq!(st.peeled_rows, 3);
        assert_eq!(st.survival(), 0.0);
    }

    #[test]
    fn single_large_prime_rows_peel_unless_a_prime_repeats() {
        // One-large-prime rows are edges ROOT -- Q with ROOT = column 0.
        // A large prime seen once peels; seen twice it survives.
        let rows = vec![
            Incidence { aux: vec![0, 1] },
            Incidence { aux: vec![0, 1] },
            Incidence { aux: vec![0, 2] },
        ];
        let st = two_core(&rows, 3);
        assert_eq!(st.core_rows, 2, "the repeated prime's two rows survive");
        assert_eq!(st.peeled_rows, 1);
    }
}
