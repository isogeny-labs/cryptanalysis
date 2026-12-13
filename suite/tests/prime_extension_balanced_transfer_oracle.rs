//! Implementation-separated exhaustive oracles for two quadratic-field covers.
//!
//! The oracle below does not use the production extension field, balanced
//! divisor arithmetic, reduction, or transfer formulas.  For
//!
//!     C : v^2 = u^6 + b
//!
//! it labels every independently enumerated balanced class by its images on
//! the two elliptic quotients
//!
//!     E1 : y^2 = x^3 + b,       (u,v) |-> (u^2,v),
//!     E2 : Y^2 = X^3 + b^2,     (u,v) |-> (b/u^2,bv/u^3).
//!
//! Both frozen Jacobian orders are odd.  The exhaustive label census is a
//! bijection with `E1(K) x E2(K)`, so coordinatewise elliptic addition gives
//! an independent complete group oracle.  Production objects are constructed
//! only after that census and all frozen counters have been checked.  This is
//! evidence for two small fixtures, not a family theorem or scaling claim.

mod independent {
    use std::collections::{BTreeMap, BTreeSet};

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub(super) struct K {
        pub(super) c0: u8,
        pub(super) c1: u8,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) struct Field {
        pub(super) p: u8,
        pub(super) modulus_low: [u8; 2],
    }

    impl Field {
        fn zero(self) -> K {
            K { c0: 0, c1: 0 }
        }

        fn one(self) -> K {
            K { c0: 1, c1: 0 }
        }

        fn base(self, value: u8) -> K {
            K {
                c0: value % self.p,
                c1: 0,
            }
        }

        pub(super) fn elements(self) -> Vec<K> {
            let mut elements = Vec::with_capacity(usize::from(self.p).pow(2));
            for c1 in 0..self.p {
                for c0 in 0..self.p {
                    elements.push(K { c0, c1 });
                }
            }
            elements
        }

        pub(super) fn add(self, left: K, right: K) -> K {
            K {
                c0: (left.c0 + right.c0) % self.p,
                c1: (left.c1 + right.c1) % self.p,
            }
        }

        pub(super) fn neg(self, value: K) -> K {
            K {
                c0: (self.p - value.c0) % self.p,
                c1: (self.p - value.c1) % self.p,
            }
        }

        pub(super) fn sub(self, left: K, right: K) -> K {
            self.add(left, self.neg(right))
        }

        pub(super) fn mul(self, left: K, right: K) -> K {
            let p = i32::from(self.p);
            let product_t2 = i32::from(left.c1) * i32::from(right.c1);
            let constant = (i32::from(left.c0) * i32::from(right.c0)
                - i32::from(self.modulus_low[0]) * product_t2)
                .rem_euclid(p);
            let linear = (i32::from(left.c0) * i32::from(right.c1)
                + i32::from(left.c1) * i32::from(right.c0)
                - i32::from(self.modulus_low[1]) * product_t2)
                .rem_euclid(p);
            K {
                c0: constant as u8,
                c1: linear as u8,
            }
        }

        pub(super) fn square(self, value: K) -> K {
            self.mul(value, value)
        }

        pub(super) fn pow(self, mut value: K, mut exponent: u32) -> K {
            let mut accumulator = self.one();
            while exponent != 0 {
                if exponent & 1 == 1 {
                    accumulator = self.mul(accumulator, value);
                }
                exponent >>= 1;
                if exponent != 0 {
                    value = self.square(value);
                }
            }
            accumulator
        }

        pub(super) fn inverse(self, value: K) -> Option<K> {
            (value != self.zero())
                .then(|| self.pow(value, u32::from(self.p) * u32::from(self.p) - 2))
        }

        pub(super) fn pack(self, value: K) -> u16 {
            u16::from(value.c0) + u16::from(self.p) * u16::from(value.c1)
        }
    }

    trait Ops<E: Copy + Eq> {
        fn zero(&self) -> E;
        fn one(&self) -> E;
        fn base(&self, value: u8) -> E;
        fn add(&self, left: E, right: E) -> E;
        fn neg(&self, value: E) -> E;
        fn mul(&self, left: E, right: E) -> E;
        fn inverse(&self, value: E) -> Option<E>;

        fn sub(&self, left: E, right: E) -> E {
            self.add(left, self.neg(right))
        }

        fn square(&self, value: E) -> E {
            self.mul(value, value)
        }

        fn divide(&self, numerator: E, denominator: E) -> E {
            self.mul(
                numerator,
                self.inverse(denominator)
                    .expect("independent group division by zero"),
            )
        }
    }

    impl Ops<K> for Field {
        fn zero(&self) -> K {
            (*self).zero()
        }

        fn one(&self) -> K {
            (*self).one()
        }

        fn base(&self, value: u8) -> K {
            (*self).base(value)
        }

        fn add(&self, left: K, right: K) -> K {
            (*self).add(left, right)
        }

        fn neg(&self, value: K) -> K {
            (*self).neg(value)
        }

        fn mul(&self, left: K, right: K) -> K {
            (*self).mul(left, right)
        }

        fn inverse(&self, value: K) -> Option<K> {
            (*self).inverse(value)
        }
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    struct L {
        c0: K,
        c1: K,
    }

    #[derive(Clone, Copy, Debug)]
    struct Tower {
        base: Field,
        non_square: K,
    }

    impl Tower {
        fn embed(self, value: K) -> L {
            L {
                c0: value,
                c1: self.base.zero(),
            }
        }

        fn elements(self) -> Vec<L> {
            let elements = self.base.elements();
            let mut extension = Vec::with_capacity(elements.len() * elements.len());
            for c1 in &elements {
                for c0 in &elements {
                    extension.push(L { c0: *c0, c1: *c1 });
                }
            }
            extension
        }

        fn pow(self, mut value: L, mut exponent: u32) -> L {
            let mut accumulator = self.one();
            while exponent != 0 {
                if exponent & 1 == 1 {
                    accumulator = self.mul(accumulator, value);
                }
                exponent >>= 1;
                if exponent != 0 {
                    value = self.square(value);
                }
            }
            accumulator
        }

        fn descend(self, value: L) -> K {
            assert_eq!(value.c1, self.base.zero(), "oracle value did not descend");
            value.c0
        }
    }

    impl Ops<L> for Tower {
        fn zero(&self) -> L {
            self.embed(self.base.zero())
        }

        fn one(&self) -> L {
            self.embed(self.base.one())
        }

        fn base(&self, value: u8) -> L {
            self.embed(self.base.base(value))
        }

        fn add(&self, left: L, right: L) -> L {
            L {
                c0: self.base.add(left.c0, right.c0),
                c1: self.base.add(left.c1, right.c1),
            }
        }

        fn neg(&self, value: L) -> L {
            L {
                c0: self.base.neg(value.c0),
                c1: self.base.neg(value.c1),
            }
        }

        fn mul(&self, left: L, right: L) -> L {
            L {
                c0: self.base.add(
                    self.base.mul(left.c0, right.c0),
                    self.base
                        .mul(self.non_square, self.base.mul(left.c1, right.c1)),
                ),
                c1: self.base.add(
                    self.base.mul(left.c0, right.c1),
                    self.base.mul(left.c1, right.c0),
                ),
            }
        }

        fn inverse(&self, value: L) -> Option<L> {
            (value != self.zero()).then(|| {
                let q = u32::from(self.base.p) * u32::from(self.base.p);
                self.pow(value, q * q - 2)
            })
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) enum Point<E> {
        Infinity,
        Affine { x: E, y: E },
    }

    fn point_neg<E: Copy + Eq, O: Ops<E>>(ops: &O, point: Point<E>) -> Point<E> {
        match point {
            Point::Infinity => Point::Infinity,
            Point::Affine { x, y } => Point::Affine { x, y: ops.neg(y) },
        }
    }

    fn point_add<E: Copy + Eq, O: Ops<E>>(ops: &O, left: Point<E>, right: Point<E>) -> Point<E> {
        let (x1, y1, x2, y2) = match (left, right) {
            (Point::Infinity, _) => return right,
            (_, Point::Infinity) => return left,
            (Point::Affine { x: x1, y: y1 }, Point::Affine { x: x2, y: y2 }) => (x1, y1, x2, y2),
        };
        let lambda = if x1 == x2 {
            if ops.add(y1, y2) == ops.zero() {
                return Point::Infinity;
            }
            ops.divide(
                ops.mul(ops.base(3), ops.square(x1)),
                ops.mul(ops.base(2), y1),
            )
        } else {
            ops.divide(ops.sub(y2, y1), ops.sub(x2, x1))
        };
        let x3 = ops.sub(ops.sub(ops.square(lambda), x1), x2);
        let y3 = ops.sub(ops.mul(lambda, ops.sub(x1, x3)), y1);
        Point::Affine { x: x3, y: y3 }
    }

    pub(super) fn point_scalar_mul(field: Field, point: Point<K>, mut scalar: usize) -> Point<K> {
        let mut accumulator = Point::Infinity;
        let mut addend = point;
        while scalar != 0 {
            if scalar & 1 == 1 {
                accumulator = point_add(&field, accumulator, addend);
            }
            scalar >>= 1;
            if scalar != 0 {
                addend = point_add(&field, addend, addend);
            }
        }
        accumulator
    }

    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct Poly(pub(super) Vec<K>);

    impl Poly {
        fn new(field: Field, mut coefficients: Vec<K>) -> Self {
            while coefficients.last() == Some(&field.zero()) {
                coefficients.pop();
            }
            Self(coefficients)
        }

        fn one(field: Field) -> Self {
            Self(vec![field.one()])
        }

        pub(super) fn degree(&self) -> usize {
            self.0.len() - 1
        }

        pub(super) fn coefficient(&self, index: usize, field: Field) -> K {
            self.0.get(index).copied().unwrap_or_else(|| field.zero())
        }
    }

    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct ClassKey {
        pub(super) u: Poly,
        pub(super) v: Poly,
        pub(super) n_plus: u8,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct Label {
        pub(super) quotient_one: Point<K>,
        pub(super) quotient_two: Point<K>,
    }

    #[derive(Clone, Copy, Debug)]
    pub(super) struct Fixture {
        pub(super) name: &'static str,
        pub(super) p: u8,
        pub(super) modulus_low: [u8; 2],
        pub(super) b: K,
        pub(super) expected_candidates: usize,
        pub(super) expected_classes: usize,
        pub(super) expected_e1: usize,
        pub(super) expected_e2: usize,
        pub(super) expected_degree_counts: [usize; 5],
        pub(super) expected_shared: usize,
        pub(super) expected_conjugate: usize,
        pub(super) expected_exceptional: [usize; 3],
        pub(super) expected_ramified_u2: usize,
    }

    pub(super) fn fixture_f25() -> Fixture {
        Fixture {
            name: "GF(5^2), t^2+2, b=1+2t",
            p: 5,
            modulus_low: [2, 0],
            b: K { c0: 1, c1: 2 },
            expected_candidates: 391_878,
            expected_classes: 441,
            expected_e1: 21,
            expected_e2: 21,
            expected_degree_counts: [3, 28, 14, 84, 312],
            expected_shared: 3_378,
            expected_conjugate: 3_378,
            expected_exceptional: [20, 18, 372],
            expected_ramified_u2: 2,
        }
    }

    pub(super) fn fixture_f49() -> Fixture {
        Fixture {
            name: "GF(7^2), t^2+t+3, b=t",
            p: 7,
            modulus_low: [3, 1],
            b: K { c0: 0, c1: 1 },
            expected_candidates: 5_769_606,
            expected_classes: 1_443,
            expected_e1: 37,
            expected_e2: 39,
            expected_degree_counts: [3, 48, 24, 264, 1_104],
            expected_shared: 15_840,
            expected_conjugate: 15_840,
            expected_exceptional: [36, 36, 1_320],
            expected_ramified_u2: 0,
        }
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(super) struct Counters {
        pub(super) candidates: usize,
        pub(super) degree_zero: usize,
        pub(super) degree_one: usize,
        pub(super) repeated: usize,
        pub(super) split: usize,
        pub(super) irreducible: usize,
        pub(super) shared_support_pairs: usize,
        pub(super) conjugate_support_pairs: usize,
        pub(super) s_zero_alpha_zero: usize,
        pub(super) s_zero_alpha_nonzero: usize,
        pub(super) s_nonzero: usize,
        pub(super) ramified_u2: usize,
    }

    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Place {
        Linear { x: K, y: K },
        Quadratic { u0: K, u1: K, v0: K, v1: K },
    }

    pub(super) struct Oracle {
        pub(super) fixture: Fixture,
        pub(super) field: Field,
        pub(super) classes: Vec<ClassKey>,
        pub(super) labels: Vec<Label>,
        pub(super) e1_points: Vec<Point<K>>,
        pub(super) e2_points: Vec<Point<K>>,
        pub(super) counters: Counters,
        label_to_index: BTreeMap<Label, usize>,
        class_to_index: BTreeMap<ClassKey, usize>,
    }

    impl Oracle {
        pub(super) fn build(fixture: Fixture) -> Self {
            let field = Field {
                p: fixture.p,
                modulus_low: fixture.modulus_low,
            };
            let elements = field.elements();
            let square_roots = square_roots(&field, &elements);
            assert!(!square_roots.contains_key(&K { c0: 0, c1: 1 }));

            let mut counters = Counters::default();
            let mut classes = Vec::new();
            for n_plus in 0..=2 {
                counters.candidates += 1;
                counters.degree_zero += 1;
                classes.push(ClassKey {
                    u: Poly::one(field),
                    v: Poly::new(field, Vec::new()),
                    n_plus,
                });
            }

            for root in &elements {
                let rhs = field.add(field.pow(*root, 6), fixture.b);
                for y in &elements {
                    for n_plus in 0..=1 {
                        counters.candidates += 1;
                        if field.square(*y) == rhs {
                            counters.degree_one += 1;
                            classes.push(ClassKey {
                                u: Poly::new(field, vec![field.neg(*root), field.one()]),
                                v: Poly::new(field, vec![*y]),
                                n_plus,
                            });
                        }
                    }
                }
            }

            let two = field.base(2);
            let four = field.base(4);
            for u0 in &elements {
                for u1 in &elements {
                    let (f0, f1) = sextic_remainder(field, fixture.b, *u0, *u1);
                    let discriminant = field.sub(field.square(*u1), field.mul(four, *u0));
                    for v0 in &elements {
                        for v1 in &elements {
                            counters.candidates += 1;
                            let v1_squared = field.square(*v1);
                            let remainder0 =
                                field.sub(field.square(*v0), field.mul(v1_squared, *u0));
                            let remainder1 = field.sub(
                                field.mul(two, field.mul(*v0, *v1)),
                                field.mul(v1_squared, *u1),
                            );
                            if remainder0 != f0 || remainder1 != f1 {
                                continue;
                            }
                            if discriminant == field.zero() {
                                counters.repeated += 1;
                            } else if square_roots.contains_key(&discriminant) {
                                counters.split += 1;
                            } else {
                                counters.irreducible += 1;
                            }
                            if *u1 == field.zero() {
                                if *v1 == field.zero() {
                                    counters.s_zero_alpha_zero += 1;
                                } else {
                                    counters.s_zero_alpha_nonzero += 1;
                                }
                            } else {
                                counters.s_nonzero += 1;
                            }
                            if *u0 == field.zero() && *u1 == field.zero() {
                                counters.ramified_u2 += 1;
                            }
                            classes.push(ClassKey {
                                u: Poly::new(field, vec![*u0, *u1, field.one()]),
                                v: Poly::new(field, vec![*v0, *v1]),
                                n_plus: 0,
                            });
                        }
                    }
                }
            }

            let tower = Tower {
                base: field,
                non_square: K { c0: 0, c1: 1 },
            };
            let mut tower_square_roots = BTreeMap::new();
            for value in tower.elements() {
                tower_square_roots
                    .entry(tower.square(value))
                    .or_insert(value);
            }

            let supports = classes
                .iter()
                .map(|class| class_places(field, class, &square_roots))
                .collect::<Vec<_>>();
            for left in &supports {
                let conjugated = left
                    .iter()
                    .map(|place| conjugate_place(field, place))
                    .collect::<BTreeSet<_>>();
                for right in &supports {
                    if left.iter().any(|place| right.contains(place)) {
                        counters.shared_support_pairs += 1;
                    }
                    if conjugated.iter().any(|place| right.contains(place)) {
                        counters.conjugate_support_pairs += 1;
                    }
                }
            }

            let labels = classes
                .iter()
                .map(|class| class_label(field, fixture.b, tower, &tower_square_roots, class))
                .collect::<Vec<_>>();
            let mut label_to_index = BTreeMap::new();
            let mut class_to_index = BTreeMap::new();
            for (index, (class, label)) in classes.iter().zip(&labels).enumerate() {
                assert!(label_to_index.insert(*label, index).is_none());
                assert!(class_to_index.insert(class.clone(), index).is_none());
            }

            let e1_points = elliptic_points(field, fixture.b);
            let e2_points = elliptic_points(field, field.square(fixture.b));
            let e1_set = e1_points.iter().copied().collect::<BTreeSet<_>>();
            let e2_set = e2_points.iter().copied().collect::<BTreeSet<_>>();
            for label in &labels {
                assert!(e1_set.contains(&label.quotient_one));
                assert!(e2_set.contains(&label.quotient_two));
            }
            let oracle = Self {
                fixture,
                field,
                classes,
                labels,
                e1_points,
                e2_points,
                counters,
                label_to_index,
                class_to_index,
            };
            oracle.assert_frozen_counters();
            oracle
        }

        pub(super) fn assert_frozen_counters(&self) {
            let expected = self.fixture;
            assert_eq!(self.counters.candidates, expected.expected_candidates);
            assert_eq!(self.classes.len(), expected.expected_classes);
            assert_eq!(self.labels.len(), expected.expected_classes);
            assert_eq!(self.label_to_index.len(), expected.expected_classes);
            assert_eq!(self.class_to_index.len(), expected.expected_classes);
            assert_eq!(self.e1_points.len(), expected.expected_e1);
            assert_eq!(self.e2_points.len(), expected.expected_e2);
            assert_eq!(
                self.e1_points.len() * self.e2_points.len(),
                self.classes.len()
            );
            assert_eq!(
                [
                    self.counters.degree_zero,
                    self.counters.degree_one,
                    self.counters.repeated,
                    self.counters.split,
                    self.counters.irreducible,
                ],
                expected.expected_degree_counts
            );
            assert_eq!(self.counters.shared_support_pairs, expected.expected_shared);
            assert_eq!(
                self.counters.conjugate_support_pairs,
                expected.expected_conjugate
            );
            assert_eq!(
                [
                    self.counters.s_zero_alpha_zero,
                    self.counters.s_zero_alpha_nonzero,
                    self.counters.s_nonzero,
                ],
                expected.expected_exceptional
            );
            assert_eq!(self.counters.ramified_u2, expected.expected_ramified_u2);
        }

        pub(super) fn index_of_class(&self, class: &ClassKey) -> usize {
            self.class_to_index[class]
        }

        pub(super) fn index_of_label(&self, label: Label) -> usize {
            self.label_to_index[&label]
        }

        pub(super) fn add_labels(&self, left: Label, right: Label) -> Label {
            Label {
                quotient_one: point_add(&self.field, left.quotient_one, right.quotient_one),
                quotient_two: point_add(&self.field, left.quotient_two, right.quotient_two),
            }
        }

        pub(super) fn neg_label(&self, label: Label) -> Label {
            Label {
                quotient_one: point_neg(&self.field, label.quotient_one),
                quotient_two: point_neg(&self.field, label.quotient_two),
            }
        }

        pub(super) fn deck_label(&self, label: Label) -> Label {
            Label {
                quotient_one: label.quotient_one,
                quotient_two: point_neg(&self.field, label.quotient_two),
            }
        }

        pub(super) fn add_points(&self, left: Point<K>, right: Point<K>) -> Point<K> {
            point_add(&self.field, left, right)
        }
    }

    fn square_roots(field: &Field, elements: &[K]) -> BTreeMap<K, K> {
        let mut roots = BTreeMap::new();
        for value in elements {
            roots.entry(field.square(*value)).or_insert(*value);
        }
        roots
    }

    fn sextic_remainder(field: Field, b: K, u0: K, u1: K) -> (K, K) {
        let mut constant = [field.zero(); 7];
        let mut linear = [field.zero(); 7];
        constant[0] = field.one();
        linear[1] = field.one();
        for degree in 2..=6 {
            constant[degree] = field.neg(field.mul(linear[degree - 1], u0));
            linear[degree] = field.sub(constant[degree - 1], field.mul(linear[degree - 1], u1));
        }
        (field.add(constant[6], b), linear[6])
    }

    fn class_places(
        field: Field,
        class: &ClassKey,
        square_roots: &BTreeMap<K, K>,
    ) -> BTreeSet<Place> {
        let mut places = BTreeSet::new();
        match class.u.degree() {
            0 => {}
            1 => {
                places.insert(Place::Linear {
                    x: field.neg(class.u.coefficient(0, field)),
                    y: class.v.coefficient(0, field),
                });
            }
            2 => {
                let u0 = class.u.coefficient(0, field);
                let u1 = class.u.coefficient(1, field);
                let v0 = class.v.coefficient(0, field);
                let v1 = class.v.coefficient(1, field);
                let discriminant = field.sub(field.square(u1), field.mul(field.base(4), u0));
                if let Some(root) = square_roots.get(&discriminant) {
                    let inverse_two = field.inverse(field.base(2)).unwrap();
                    for signed_root in [*root, field.neg(*root)] {
                        let x = field.mul(field.add(field.neg(u1), signed_root), inverse_two);
                        places.insert(Place::Linear {
                            x,
                            y: field.add(v0, field.mul(v1, x)),
                        });
                    }
                } else {
                    places.insert(Place::Quadratic { u0, u1, v0, v1 });
                }
            }
            _ => unreachable!(),
        }
        places
    }

    fn conjugate_place(field: Field, place: &Place) -> Place {
        match *place {
            Place::Linear { x, y } => Place::Linear { x, y: field.neg(y) },
            Place::Quadratic { u0, u1, v0, v1 } => Place::Quadratic {
                u0,
                u1,
                v0: field.neg(v0),
                v1: field.neg(v1),
            },
        }
    }

    fn class_label(
        field: Field,
        b: K,
        tower: Tower,
        tower_square_roots: &BTreeMap<L, L>,
        class: &ClassKey,
    ) -> Label {
        let degree = class.u.degree();
        let mut quotient_one = Point::Infinity;
        let mut quotient_two = Point::Infinity;
        let infinity_plus = Point::Affine {
            x: tower.zero(),
            y: tower.embed(b),
        };
        let infinity_minus = point_neg(&tower, infinity_plus);
        for _ in 0..class.n_plus {
            quotient_two = point_add(&tower, quotient_two, infinity_plus);
        }
        for _ in 0..(2 - degree as u8 - class.n_plus) {
            quotient_two = point_add(&tower, quotient_two, infinity_minus);
        }

        let roots = match degree {
            0 => Vec::new(),
            1 => vec![tower.embed(field.neg(class.u.coefficient(0, field)))],
            2 => {
                let u0 = tower.embed(class.u.coefficient(0, field));
                let u1 = tower.embed(class.u.coefficient(1, field));
                let discriminant = tower.sub(tower.square(u1), tower.mul(tower.base(4), u0));
                let square_root = tower_square_roots[&discriminant];
                let inverse_two = tower.inverse(tower.base(2)).unwrap();
                vec![
                    tower.mul(tower.add(tower.neg(u1), square_root), inverse_two),
                    tower.mul(tower.sub(tower.neg(u1), square_root), inverse_two),
                ]
            }
            _ => unreachable!(),
        };

        for root in roots {
            let mut y = tower.zero();
            for coefficient in class.v.0.iter().rev() {
                y = tower.add(tower.mul(y, root), tower.embed(*coefficient));
            }
            let root_squared = tower.square(root);
            quotient_one = point_add(&tower, quotient_one, Point::Affine { x: root_squared, y });
            if root != tower.zero() {
                let root_cubed = tower.mul(root_squared, root);
                quotient_two = point_add(
                    &tower,
                    quotient_two,
                    Point::Affine {
                        x: tower.divide(tower.embed(b), root_squared),
                        y: tower.divide(tower.mul(tower.embed(b), y), root_cubed),
                    },
                );
            }
        }

        Label {
            quotient_one: descend_point(tower, quotient_one),
            quotient_two: descend_point(tower, quotient_two),
        }
    }

    fn descend_point(tower: Tower, point: Point<L>) -> Point<K> {
        match point {
            Point::Infinity => Point::Infinity,
            Point::Affine { x, y } => Point::Affine {
                x: tower.descend(x),
                y: tower.descend(y),
            },
        }
    }

    fn elliptic_points(field: Field, b: K) -> Vec<Point<K>> {
        let elements = field.elements();
        let mut points = vec![Point::Infinity];
        for x in &elements {
            let rhs = field.add(field.mul(field.square(*x), *x), b);
            for y in &elements {
                if field.square(*y) == rhs {
                    points.push(Point::Affine { x: *x, y: *y });
                }
            }
        }
        let point_set = points.iter().copied().collect::<BTreeSet<_>>();
        assert_eq!(point_set.len(), points.len());
        for left in &points {
            for right in &points {
                assert!(point_set.contains(&point_add(&field, *left, *right)));
            }
        }
        points
    }
}

fn check_production_against_oracle(fixture: independent::Fixture, exhaustive_pairs: bool) {
    // The independent population, support census, quotient labels, and both
    // elliptic groups are complete before any production type is constructed.
    let oracle = independent::Oracle::build(fixture);
    eprintln!(
        "{} independent counters: candidates={}, classes={}, add_pairs={}, shared={}, conjugate={}, repeated={}, split={}, irreducible={}",
        fixture.name,
        oracle.counters.candidates,
        oracle.classes.len(),
        oracle.classes.len() * oracle.classes.len(),
        oracle.counters.shared_support_pairs,
        oracle.counters.conjugate_support_pairs,
        oracle.counters.repeated,
        oracle.counters.split,
        oracle.counters.irreducible,
    );

    use cryptanalysis_suite::prime_hyperelliptic::{
        BalancedDivisorK2, QuadraticCoverK2, QuadraticElement, QuadraticEllipticPointK2,
        QuadraticField, QuadraticPoly,
    };
    use num_bigint::BigUint;
    use num_traits::ToPrimitive;

    fn production_element(value: independent::K) -> QuadraticElement {
        QuadraticElement {
            c0: u64::from(value.c0),
            c1: u64::from(value.c1),
        }
    }

    fn independent_element(value: QuadraticElement) -> independent::K {
        independent::K {
            c0: value.c0 as u8,
            c1: value.c1 as u8,
        }
    }

    fn production_point(point: independent::Point<independent::K>) -> QuadraticEllipticPointK2 {
        match point {
            independent::Point::Infinity => QuadraticEllipticPointK2::Infinity,
            independent::Point::Affine { x, y } => QuadraticEllipticPointK2::Affine {
                x: production_element(x),
                y: production_element(y),
            },
        }
    }

    fn independent_point(point: &QuadraticEllipticPointK2) -> independent::Point<independent::K> {
        match point {
            QuadraticEllipticPointK2::Infinity => independent::Point::Infinity,
            QuadraticEllipticPointK2::Affine { x, y } => independent::Point::Affine {
                x: independent_element(*x),
                y: independent_element(*y),
            },
        }
    }

    fn production_poly(polynomial: &independent::Poly, field: &QuadraticField) -> QuadraticPoly {
        QuadraticPoly::from_coeffs(
            polynomial
                .0
                .iter()
                .copied()
                .map(production_element)
                .collect(),
            field.clone(),
        )
        .unwrap()
    }

    fn independent_poly(polynomial: &QuadraticPoly) -> independent::Poly {
        independent::Poly(
            polynomial
                .coefficients()
                .iter()
                .copied()
                .map(independent_element)
                .collect(),
        )
    }

    fn production_divisor(
        class: &independent::ClassKey,
        cover: &QuadraticCoverK2,
    ) -> BalancedDivisorK2 {
        BalancedDivisorK2::try_from_polynomials(
            cover.source_curve(),
            production_poly(&class.u, cover.field()),
            production_poly(&class.v, cover.field()),
            u32::from(class.n_plus),
        )
        .unwrap()
    }

    fn independent_class(divisor: &BalancedDivisorK2) -> independent::ClassKey {
        independent::ClassKey {
            u: independent_poly(&divisor.u),
            v: independent_poly(&divisor.v),
            n_plus: divisor.n_plus as u8,
        }
    }

    let field = QuadraticField::try_new(
        u64::from(fixture.p),
        [
            u64::from(fixture.modulus_low[0]),
            u64::from(fixture.modulus_low[1]),
        ],
    )
    .unwrap();
    let independent_elements = oracle.field.elements();
    let production_elements = field.enumerate_bounded(49).unwrap();
    assert_eq!(production_elements.len(), independent_elements.len());
    assert_eq!(
        production_elements
            .iter()
            .copied()
            .map(independent_element)
            .collect::<std::collections::BTreeSet<_>>(),
        independent_elements
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
    );
    for left_independent in &independent_elements {
        let left_production = production_element(*left_independent);
        assert_eq!(
            field.pack(left_production).unwrap().to_u16().unwrap(),
            oracle.field.pack(*left_independent)
        );
        assert_eq!(
            field.unpack(&field.pack(left_production).unwrap()).unwrap(),
            left_production
        );
        assert_eq!(
            field
                .inverse(left_production)
                .unwrap()
                .map(independent_element),
            oracle.field.inverse(*left_independent)
        );
        for right_independent in &independent_elements {
            let right_production = production_element(*right_independent);
            assert_eq!(
                independent_element(field.add(left_production, right_production).unwrap()),
                oracle.field.add(*left_independent, *right_independent)
            );
            assert_eq!(
                independent_element(field.mul(left_production, right_production).unwrap()),
                oracle.field.mul(*left_independent, *right_independent)
            );
        }
    }

    let cover = QuadraticCoverK2::try_new(
        field.clone(),
        field.zero(),
        production_element(fixture.b),
        field.zero(),
    )
    .unwrap();
    let production = oracle
        .classes
        .iter()
        .map(|class| production_divisor(class, &cover))
        .collect::<Vec<_>>();
    for (index, divisor) in production.iter().enumerate() {
        divisor.validate(cover.source_curve()).unwrap();
        assert_eq!(independent_class(divisor), oracle.classes[index]);
        assert_eq!(oracle.index_of_class(&oracle.classes[index]), index);
    }

    let production_enumeration = cover.source_curve().enumerate_reduced_divisors().unwrap();
    let production_keys = production_enumeration
        .iter()
        .map(independent_class)
        .collect::<std::collections::BTreeSet<_>>();
    let oracle_keys = oracle
        .classes
        .iter()
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(production_keys, oracle_keys);

    for (index, divisor) in production.iter().enumerate() {
        let label = oracle.labels[index];
        let negative = divisor.checked_neg(cover.source_curve()).unwrap();
        let negative_index = oracle.index_of_class(&independent_class(&negative));
        assert_eq!(oracle.labels[negative_index], oracle.neg_label(label));

        let pushed = cover.pushforward_arbitrary_balanced_class(divisor).unwrap();
        assert_eq!(independent_point(&pushed), label.quotient_one);
        let deck = cover.deck_transform(divisor).unwrap();
        let deck_index = oracle.index_of_class(&independent_class(&deck));
        assert_eq!(oracle.labels[deck_index], oracle.deck_label(label));

        let certificate = cover.push_pull_composition_certificate(divisor).unwrap();
        assert!(certificate.identity_holds);
        let pulled_index = oracle.index_of_class(&independent_class(&certificate.pullback));
        assert_eq!(
            oracle.labels[pulled_index],
            independent::Label {
                quotient_one: oracle.add_points(label.quotient_one, label.quotient_one),
                quotient_two: independent::Point::Infinity,
            }
        );

        for scalar in [
            0usize,
            1,
            2,
            3,
            fixture.expected_e1,
            fixture.expected_e2,
            fixture.expected_e1 * fixture.expected_e2,
        ] {
            let scaled = divisor
                .checked_scalar_mul(&BigUint::from(scalar), cover.source_curve())
                .unwrap();
            let scaled_index = oracle.index_of_class(&independent_class(&scaled));
            assert_eq!(
                oracle.labels[scaled_index],
                independent::Label {
                    quotient_one: independent::point_scalar_mul(
                        oracle.field,
                        label.quotient_one,
                        scalar
                    ),
                    quotient_two: independent::point_scalar_mul(
                        oracle.field,
                        label.quotient_two,
                        scalar
                    ),
                }
            );
        }
    }

    let pair_limit = if exhaustive_pairs {
        production.len()
    } else {
        production.len().min(96)
    };
    for left in 0..production.len() {
        for right in 0..pair_limit {
            let expected_label = oracle.add_labels(oracle.labels[left], oracle.labels[right]);
            let expected_index = oracle.index_of_label(expected_label);
            let actual = production[left]
                .checked_add(&production[right], cover.source_curve())
                .unwrap();
            assert_eq!(
                independent_class(&actual),
                oracle.classes[expected_index],
                "production sum mismatch for ({left},{right})"
            );
        }
    }

    for point in &oracle.e1_points {
        let production_point = production_point(*point);
        cover.validate_target_point(&production_point).unwrap();
        let pulled = cover.pullback_point_class(&production_point).unwrap();
        let pulled_index = oracle.index_of_class(&independent_class(&pulled));
        let twice = oracle.add_points(*point, *point);
        assert_eq!(
            oracle.labels[pulled_index],
            independent::Label {
                quotient_one: twice,
                quotient_two: independent::Point::Infinity,
            }
        );
        let certificate = cover
            .pull_push_composition_certificate(&production_point)
            .unwrap();
        assert!(certificate.identity_holds);
        assert_eq!(independent_point(&certificate.pushforward), twice);
        assert_eq!(independent_point(&certificate.twice_input), twice);

        for scalar in [0usize, 1, 2, 3, fixture.expected_e1] {
            assert_eq!(
                independent_point(
                    &cover
                        .checked_target_scalar_mul(&production_point, &BigUint::from(scalar))
                        .unwrap()
                ),
                independent::point_scalar_mul(oracle.field, *point, scalar)
            );
        }
    }
    for left in &oracle.e1_points {
        for right in &oracle.e1_points {
            let expected = oracle.add_points(*left, *right);
            let actual = cover
                .checked_target_add(&production_point(*left), &production_point(*right))
                .unwrap();
            assert_eq!(independent_point(&actual), expected);
            let pulled = cover.pullback_point_class(&actual).unwrap();
            let pulled_index = oracle.index_of_class(&independent_class(&pulled));
            assert_eq!(
                oracle.labels[pulled_index],
                independent::Label {
                    quotient_one: oracle.add_points(expected, expected),
                    quotient_two: independent::Point::Infinity,
                }
            );
        }
    }

    // Fail-closed constructor and representation controls.
    assert!(QuadraticField::try_new(5, [1, 0]).is_err());
    assert!(QuadraticField::try_new(7, [3, 0]).is_err());
    assert!(QuadraticField::try_new(9, [1, 0]).is_err());
    assert!(field
        .validate_element(QuadraticElement {
            c0: u64::from(fixture.p),
            c1: 0,
        })
        .is_err());
    assert!(field
        .unpack(&BigUint::from(u64::from(fixture.p).pow(2)))
        .is_err());
    assert!(
        QuadraticCoverK2::try_new(field.clone(), field.zero(), field.zero(), field.zero(),)
            .is_err()
    );
    assert!(BalancedDivisorK2::try_from_polynomials(
        cover.source_curve(),
        QuadraticPoly::one(field.clone()),
        QuadraticPoly::zero(field.clone()),
        3,
    )
    .is_err());
    assert!(BalancedDivisorK2::try_from_polynomials(
        cover.source_curve(),
        QuadraticPoly::constant(field.from_base(2), field.clone()).unwrap(),
        QuadraticPoly::zero(field.clone()),
        0,
    )
    .is_err());
    assert!(BalancedDivisorK2::try_from_polynomials(
        cover.source_curve(),
        QuadraticPoly::x(field.clone()),
        QuadraticPoly::x(field.clone()),
        0,
    )
    .is_err());

    // Explicit mutation witnesses ensure the quotient and infinity/deck
    // conventions are exercised rather than merely counted.
    let (finite_label, mutated_q1) = oracle
        .labels
        .iter()
        .zip(&oracle.classes)
        .find_map(|(label, class)| {
            if class.u.degree() != 1 {
                return None;
            }
            let independent::Point::Affine { x, y } = label.quotient_one else {
                return None;
            };
            let mutated_x = oracle.field.add(x, independent::K { c0: 1, c1: 0 });
            let mutated_rhs = oracle.field.add(
                oracle.field.mul(oracle.field.square(mutated_x), mutated_x),
                fixture.b,
            );
            (oracle.field.square(y) != mutated_rhs).then_some((
                label.quotient_one,
                independent::Point::Affine { x: mutated_x, y },
            ))
        })
        .unwrap();
    assert_ne!(mutated_q1, finite_label);
    assert!(cover
        .validate_target_point(&production_point(mutated_q1))
        .is_err());
    let infinity_difference = oracle.index_of_class(&independent::ClassKey {
        u: independent::Poly(vec![independent::K { c0: 1, c1: 0 }]),
        v: independent::Poly(Vec::new()),
        n_plus: 2,
    });
    assert_ne!(
        oracle.deck_label(oracle.labels[infinity_difference]),
        oracle.labels[infinity_difference],
        "a deck implementation that failed to swap infinity branches survived"
    );
}

#[test]
fn gf25_two_quotient_oracle_exhausts_balanced_arithmetic_and_transfer() {
    check_production_against_oracle(independent::fixture_f25(), true);
}

#[test]
fn gf49_independent_population_and_quotient_bijection_have_frozen_counters() {
    // The default suite checks every GF(49) class/map/certificate and a
    // deterministic 96-column slice of the production addition table.  The
    // ignored focused test below expands that slice to all 2,082,249 pairs.
    check_production_against_oracle(independent::fixture_f49(), false);
}

#[test]
#[ignore = "focused exhaustive GF(49) production comparison; run in release mode"]
fn gf49_two_quotient_oracle_exhausts_balanced_arithmetic_and_transfer() {
    check_production_against_oracle(independent::fixture_f49(), true);
}
