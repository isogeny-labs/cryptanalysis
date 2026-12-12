use std::env;
use std::fs::{self, File};
use std::hint::black_box;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::time::Instant;
use walk_free_algebra::circuit::{dense_product, horner, ProductCircuit};
use walk_free_algebra::coverage::{self, Shell};
use walk_free_algebra::polynomial::{
    check_packed_range, pack_signed, unpack_signed, Crt, HornerPolynomial, MixedRadix, Polynomial,
    TaylorTable, Term,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn list<T: std::str::FromStr>(line: &str) -> Result<Vec<T>>
where
    T::Err: std::error::Error + 'static,
{
    line.split(',').map(|field| Ok(field.parse()?)).collect()
}

fn csv<T: ToString>(values: &[T]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn shell_fields(shell: &Shell) -> [u128; 7] {
    [
        shell.vectors.into(),
        shell.identity.into(),
        shell.orbits as u128,
        shell.energy,
        shell.max_multiplicity.into(),
        shell.new_orbits as u128,
        shell.union_orbits as u128,
    ]
}

fn packing_precision(range: i128) -> Result<u32> {
    let mut product = 30i128;
    let mut power = 1;
    while product < range {
        product = product
            .checked_mul(30)
            .ok_or("packed CRT modulus overflow")?;
        power += 1;
    }
    Ok(power)
}

fn packing_crt(power: u32) -> walk_free_algebra::Result<Crt> {
    Crt::new(&[2i128.pow(power), 3i128.pow(power), 5i128.pow(power)])
}

struct ReplayCase {
    polynomial: Polynomial,
    horner: HornerPolynomial,
    table: TaylorTable,
    radii: Vec<i128>,
    start: Option<Vec<i128>>,
    next: Option<Vec<i128>>,
    step: i128,
    packed_crt: Crt,
    fixed_bounds: Vec<i128>,
    packed_cursor: usize,
}

impl ReplayCase {
    fn new(dimension: usize, radii: Vec<i128>, bases: &[usize], encoded: &str) -> Result<Self> {
        let terms: Vec<Term> = encoded
            .split(';')
            .map(|encoded| {
                let (coefficient, exponents) =
                    encoded.split_once(':').ok_or("missing term separator")?;
                Ok((list(exponents)?, coefficient.parse()?))
            })
            .collect::<Result<_>>()?;
        let polynomial = Polynomial::new(dimension, terms)?;
        let horner = polynomial.compile_horner();
        let table = TaylorTable::new_factored(&polynomial, &radii, bases, 1000, 4096)?;
        assert!(table == TaylorTable::new(&polynomial, &radii, bases, 1000)?);
        let range = (2 * table.bound() + 1)
            .max(2)
            .checked_pow(4)
            .ok_or("packed range overflow")?;
        let packed_crt = packing_crt(packing_precision(range)?)?;
        check_packed_range(&packed_crt, 4, table.bound())?;
        Ok(Self {
            polynomial,
            horner,
            table,
            radii,
            start: None,
            next: None,
            step: 0,
            packed_crt,
            fixed_bounds: Vec::new(),
            packed_cursor: 0,
        })
    }

    fn record_query(&mut self, kind: &str, point: Vec<i128>, expected: i128) -> Result<usize> {
        if kind == "A" {
            let projected = self
                .next
                .as_ref()
                .or(self.start.as_ref())
                .ok_or("missing first query")?;
            assert_eq!(&point, projected, "answer-dependent point");
        } else if self.start.is_none() {
            self.start = Some(point.clone());
        }
        let answer = self.table.evaluate(&point)?;
        assert_eq!(answer, expected);
        assert_eq!(self.polynomial.evaluate(&point)?, expected);
        assert_eq!(self.horner.evaluate(&point)?, expected);
        if kind == "A" {
            self.next = Some(
                point
                    .iter()
                    .zip(&self.radii)
                    .map(|(&x, &radius)| {
                        (x + answer + self.step).rem_euclid(2 * radius + 1) - radius
                    })
                    .collect(),
            );
            self.step += 1;
            Ok(0)
        } else {
            let radii: Vec<_> = point.iter().map(|x| x.abs()).collect();
            self.fixed_bounds.push(self.polynomial.bound(&radii)?);
            let residues = self.table.residues(&point)?;
            for (&residue, &modulus) in residues.iter().zip(self.table.moduli()) {
                assert_eq!(residue, expected.rem_euclid(modulus));
            }
            Ok(residues.len())
        }
    }

    fn record_packed_word(&mut self, values: &[i128], expected: i128) -> Result<[u32; 4]> {
        let bound = self.table.bound();
        assert_eq!(pack_signed(values, bound)?, expected);
        let radix = (2 * bound + 1).max(2);
        let mut residues = Vec::new();
        for &modulus in self.packed_crt.moduli() {
            let residue = values
                .iter()
                .rev()
                .fold(0, |acc, &value| (acc * radix + value + bound) % modulus);
            residues.push(residue);
        }
        let recovered = self.packed_crt.combine(&residues)?;
        assert_eq!(recovered, expected);
        assert_eq!(unpack_signed(recovered, values.len(), bound)?, values);

        let end = self.packed_cursor + values.len();
        let bounds = self
            .fixed_bounds
            .get(self.packed_cursor..end)
            .ok_or("missing lane bounds")?;
        let max_bound = *bounds.iter().max().ok_or("missing packed values")?;
        let widths: Vec<_> = bounds.iter().map(|&b| (-b, b)).collect();
        let mixed = MixedRadix::new(&widths)?;
        let uniform = MixedRadix::new(&vec![(-max_bound, max_bound); values.len()])?;
        let mixed_precision = packing_precision(mixed.range_size())?;
        let uniform_precision = packing_precision(uniform.range_size())?;
        let crt = packing_crt(mixed_precision)?;
        let residues: Vec<_> = crt
            .moduli()
            .iter()
            .map(|modulus| {
                values
                    .iter()
                    .zip(&widths)
                    .rev()
                    .fold(0, |acc, (&value, &(lo, hi))| {
                        (acc * (hi - lo + 1) + (value - lo)) % modulus
                    })
            })
            .collect();
        assert_eq!(crt.combine(&residues)?, mixed.pack(values)?);
        assert_eq!(mixed.recover(&crt, &residues)?, values);
        self.packed_cursor = end;
        Ok([
            uniform.bit_width(),
            mixed.bit_width(),
            uniform_precision,
            mixed_precision,
        ])
    }
}

fn split_rows<T: std::str::FromStr>(encoded: &str) -> Result<Vec<Vec<T>>>
where
    T::Err: std::error::Error + 'static,
{
    encoded.split(';').map(list).collect()
}

fn check_circuit(
    family: &str,
    modulus: u64,
    factors: &[Vec<u64>],
    expected_dense: Option<&[Vec<u64>]>,
    exact: &mut impl Write,
    timing: &mut Option<File>,
) -> Result<()> {
    let dense = factors
        .iter()
        .map(|roots| dense_product(roots, modulus))
        .collect::<walk_free_algebra::Result<Vec<_>>>()?;
    if let Some(expected) = expected_dense {
        assert_eq!(dense, expected);
    }
    let circuit = ProductCircuit::new(factors, modulus)?;
    let schedule = circuit.schedule();
    for x in 0..modulus {
        let reference = dense
            .iter()
            .map(|coefficients| horner(coefficients, x, modulus))
            .collect::<walk_free_algebra::Result<Vec<_>>>()?;
        assert_eq!(circuit.evaluate(x), reference);
        assert_eq!(schedule.evaluate(x), reference);
    }
    let size = circuit.size();
    let degrees: Vec<_> = factors.iter().map(Vec::len).collect();
    let horner_mults: usize = degrees.iter().sum();
    let dense_bytes = 16 + 8 * dense.iter().map(|p| 1 + p.len()).sum::<usize>();
    writeln!(
        exact,
        "circuit\t{family}\t{modulus}\t{}\t{}\t{horner_mults}\t{}\t{}\t{}\t{}\t{dense_bytes}\t{}",
        csv(&degrees),
        modulus as usize * factors.len(),
        size.factor_subtractions,
        size.multiplications,
        size.depth,
        size.retained_values,
        size.model_bytes,
    )?;
    let max_degree = degrees.last().ok_or("missing circuit outputs")?;
    writeln!(
        exact,
        "schedule\t{family}\t{max_degree}\t{}\t{}\t{}\t{}\t{}",
        modulus as usize * factors.len(),
        size.retained_values,
        schedule.value_slots(),
        size.model_bytes,
        schedule.model_bytes()
    )?;
    if let Some(timing) = timing {
        let retained = || {
            (0..modulus)
                .flat_map(|x| circuit.evaluate(black_box(x)))
                .sum::<u64>()
        };
        let reused = || {
            (0..modulus)
                .flat_map(|x| schedule.evaluate(black_box(x)))
                .sum::<u64>()
        };
        let (times_a, times_b) = samples(retained, reused, 6);
        let (aa, control) = samples(retained, retained, 6);
        let compile: Vec<_> = (0..6)
            .map(|_| {
                let start = Instant::now();
                let compiled = black_box(circuit.schedule());
                let elapsed = start.elapsed().as_nanos();
                assert_eq!(compiled.value_slots(), schedule.value_slots());
                elapsed
            })
            .collect();
        writeln!(
            timing,
            "schedule\t{family}\t{max_degree}\t{}\t{}\t{}\t{}\t{}",
            csv(&times_a),
            csv(&times_b),
            csv(&compile),
            csv(&aa),
            csv(&control)
        )?;
    }
    Ok(())
}

fn replay(path: &Path, exact: &mut impl Write, timing: &mut Option<File>) -> Result<()> {
    let mut case = None::<ReplayCase>;
    let (
        mut shells,
        mut polynomials,
        mut fixed,
        mut adaptive,
        mut congruences,
        mut packed,
        mut circuits,
    ) = (0, 0, 0, 0, 0, 0, 0);
    for (line_number, line) in BufReader::new(File::open(path)?).lines().enumerate() {
        let line = line?;
        let fields: Vec<_> = line.split('\t').collect();
        match fields.as_slice() {
            ["S", seed, order, family, weights, metrics] => {
                let expected = split_rows::<u128>(metrics)?;
                let observed = coverage::audit(order.parse()?, &list(weights)?, expected.len())?;
                for (shell, expected) in observed.iter().zip(expected) {
                    assert_eq!(
                        shell_fields(shell),
                        expected.as_slice(),
                        "{seed} {order} {family} arity {}",
                        shell.arity
                    );
                    shells += 1;
                }
            }
            ["P", _seed, dimension, _index, bases, radii, bound, terms] => {
                let new_case =
                    ReplayCase::new(dimension.parse()?, list(radii)?, &list(bases)?, terms)?;
                assert_eq!(new_case.table.bound(), bound.parse::<i128>()?);
                case = Some(new_case);
                polynomials += 1;
            }
            [kind @ ("Q" | "A"), point, value] => {
                let active = case.as_mut().ok_or("missing polynomial")?;
                congruences += active.record_query(kind, list(point)?, value.parse()?)?;
                if *kind == "A" {
                    adaptive += 1;
                } else {
                    fixed += 1;
                }
            }
            ["K", values, word] => {
                let metrics = case
                    .as_mut()
                    .ok_or("missing polynomial")?
                    .record_packed_word(&list(values)?, word.parse()?)?;
                writeln!(exact, "mixed_packed\t{}\t{}", packed + 1, csv(&metrics))?;
                packed += 1;
            }
            ["C", family, modulus, factors, coefficients] => {
                check_circuit(
                    family,
                    modulus.parse()?,
                    &split_rows(factors)?,
                    Some(&split_rows(coefficients)?),
                    exact,
                    timing,
                )?;
                circuits += 1;
            }
            _ => return Err(format!("invalid fixture at line {}", line_number + 1).into()),
        }
    }
    assert_eq!(
        (
            shells,
            polynomials,
            fixed,
            adaptive,
            congruences,
            packed,
            circuits
        ),
        (300, 72, 2304, 1152, 6912, 576, 3)
    );
    writeln!(
        exact,
        "replay\t{shells}\t{polynomials}\t{fixed}\t{adaptive}\t{congruences}\t{packed}\t{circuits}"
    )?;
    Ok(())
}

fn grid<T: Clone>(dimension: usize, choices: &[T]) -> Vec<Vec<T>> {
    let mut points = vec![vec![]];
    for _ in 0..dimension {
        points = points
            .iter()
            .flat_map(|prefix| {
                choices.iter().map(move |choice| {
                    let mut point = prefix.clone();
                    point.push(choice.clone());
                    point
                })
            })
            .collect();
    }
    points
}

fn samples<T: Eq + std::fmt::Debug>(
    mut a: impl FnMut() -> T,
    mut b: impl FnMut() -> T,
    count: usize,
) -> (Vec<u128>, Vec<u128>) {
    fn measure<T>(operation: &mut impl FnMut() -> T) -> (u128, T) {
        let start = Instant::now();
        let result = black_box(operation());
        (start.elapsed().as_nanos(), result)
    }
    let mut times_a = Vec::with_capacity(count);
    let mut times_b = Vec::with_capacity(count);
    for i in 0..count {
        let ((time_a, result_a), (time_b, result_b)) = if i % 2 == 0 {
            (measure(&mut a), measure(&mut b))
        } else {
            let b = measure(&mut b);
            (measure(&mut a), b)
        };
        assert_eq!(result_a, result_b);
        times_a.push(time_a);
        times_b.push(time_b);
    }
    (times_a, times_b)
}

fn compare_integer_evaluators(
    label: &str,
    polynomial: &Polynomial,
    table: &TaylorTable,
    points: &[Vec<i128>],
    timing: &mut Option<File>,
) -> Result<i128> {
    let compiled = polynomial.compile_horner();
    let mut checksum = 0;
    for point in points {
        let expected = polynomial.evaluate(point)?;
        assert_eq!(compiled.evaluate(point)?, expected);
        assert_eq!(table.evaluate(point)?, expected);
        checksum += expected;
    }
    if let Some(timing) = timing {
        let direct = || {
            points
                .iter()
                .map(|p| polynomial.evaluate(black_box(p)).unwrap())
                .sum::<i128>()
        };
        let horner = || {
            points
                .iter()
                .map(|p| compiled.evaluate(black_box(p)).unwrap())
                .sum::<i128>()
        };
        let taylor = || {
            points
                .iter()
                .map(|p| table.evaluate(black_box(p)).unwrap())
                .sum::<i128>()
        };
        let (monomials, horner_a) = samples(direct, horner, 6);
        let (horner_b, table) = samples(horner, taylor, 6);
        let (aa, control) = samples(direct, direct, 6);
        let compile: Vec<_> = (0..6)
            .map(|_| {
                let start = Instant::now();
                let plan = black_box(polynomial.compile_horner());
                let elapsed = start.elapsed().as_nanos();
                assert_eq!(plan.evaluate(&points[0]), polynomial.evaluate(&points[0]));
                elapsed
            })
            .collect();
        writeln!(
            timing,
            "horner\t{label}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            points.len(),
            csv(&monomials),
            csv(&horner_a),
            csv(&horner_b),
            csv(&table),
            csv(&compile),
            csv(&aa),
            csv(&control)
        )?;
    }
    Ok(checksum)
}

fn extended_polynomials(exact: &mut impl Write, timing: &mut Option<File>) -> Result<()> {
    for dimension in 1..=3 {
        let points = grid(dimension, &[-3i128, -2, -1, 0, 1, 2, 3]);
        let radii = vec![3; dimension];
        for degree in [2, 4, 6] {
            let exponents = grid(dimension, &(0..=degree).collect::<Vec<u32>>());
            let coefficients = exponents
                .iter()
                .map(|alpha| {
                    let sum: i128 = alpha
                        .iter()
                        .enumerate()
                        .map(|(i, &a)| {
                            let value = i128::from(a);
                            (i as i128 + 1) * value + value * value
                        })
                        .sum();
                    (alpha.clone(), sum % 19 - 9)
                })
                .collect();
            let polynomial = Polynomial::new(dimension, coefficients)?;
            let build = || TaylorTable::new(&polynomial, &radii, &[2, 3, 5], 1000).unwrap();
            let build_factored =
                || TaylorTable::new_factored(&polynomial, &radii, &[2, 3, 5], 1000, 4096).unwrap();
            let table = build_factored();
            assert!(table == build());
            let checksum = compare_integer_evaluators(
                &format!("dense-{dimension}-{degree}"),
                &polynomial,
                &table,
                &points,
                timing,
            )?;
            let size = table.size();
            writeln!(
                exact,
                "polynomial\t{dimension}\t{degree}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{checksum}",
                points.len(),
                table.bound(),
                size.precision,
                size.centers,
                size.orders,
                size.coefficient_slots,
                size.model_bytes
            )?;
            if let Some(timing) = timing {
                let scalar = || black_box(build()).size();
                let factored = || black_box(build_factored()).size();
                let (plain_setup, factored_setup) = samples(scalar, factored, 6);
                let (setup_aa, setup_control) = samples(scalar, scalar, 6);
                writeln!(
                    timing,
                    "construction\t{dimension}\t{degree}\t{}\t{}\t{}\t{}",
                    csv(&plain_setup),
                    csv(&factored_setup),
                    csv(&setup_aa),
                    csv(&setup_control)
                )?;
                let direct = || {
                    points
                        .iter()
                        .map(|point| polynomial.evaluate(black_box(point)).unwrap())
                        .sum::<i128>()
                };
                let warm = || {
                    points
                        .iter()
                        .map(|point| table.evaluate(black_box(point)).unwrap())
                        .sum::<i128>()
                };
                let (baseline, candidate) = samples(direct, warm, 6);
                let (aa, control) = samples(direct, direct, 6);
                let mut preprocessing = Vec::with_capacity(6);
                for _ in 0..6 {
                    let start = Instant::now();
                    let table = black_box(build());
                    preprocessing.push(start.elapsed().as_nanos());
                    assert_eq!(table.size(), size);
                }
                writeln!(
                    timing,
                    "polynomial\t{dimension}\t{degree}\t{}\t{}\t{}\t{}\t{}",
                    csv(&baseline),
                    csv(&candidate),
                    csv(&preprocessing),
                    csv(&aa),
                    csv(&control)
                )?;
            }
        }
    }
    Ok(())
}

fn sparse_polynomials(exact: &mut impl Write, timing: &mut Option<File>) -> Result<()> {
    let cases = [
        vec![
            (vec![0, 0], -3),
            (vec![1, 11], 7),
            (vec![19, 0], -2),
            (vec![17, 15], 5),
        ],
        vec![
            (vec![0, 0, 0], 11),
            (vec![25, 0, 5], -3),
            (vec![4, 21, 0], 7),
            (vec![0, 3, 18], -6),
            (vec![1, 1, 0], 2),
        ],
    ];
    for terms in cases {
        let dimension = terms[0].0.len();
        let count = terms.len();
        let points = grid(dimension, &[-2i128, -1, 0, 1, 2]);
        let polynomial = Polynomial::new(dimension, terms)?;
        let table = TaylorTable::new(&polynomial, &vec![2; dimension], &[2, 3, 5], 1000)?;
        let checksum = compare_integer_evaluators(
            &format!("sparse-{dimension}"),
            &polynomial,
            &table,
            &points,
            timing,
        )?;
        writeln!(
            exact,
            "horner_sparse\t{dimension}\t{count}\t{}\t{checksum}",
            points.len()
        )?;
    }
    Ok(())
}

fn extended_batches(exact: &mut impl Write, timing: &mut Option<File>) -> Result<()> {
    let polynomial = Polynomial::new(
        1,
        vec![(vec![0], -7), (vec![1], 2), (vec![2], 5), (vec![4], -1)],
    )?;
    for count in [512, 2048, 8192, 32768] {
        let evaluations = || {
            (0..count).map(|i| {
                polynomial
                    .evaluate(&[black_box((73 * i) % 503 - 251)])
                    .unwrap()
            })
        };
        let materialized = || evaluations().collect::<Vec<_>>();
        let values = materialized();
        let bytes = values.capacity() * std::mem::size_of::<i128>();
        let checksum: i128 = values.iter().sum();
        assert_eq!(evaluations().sum::<i128>(), checksum);
        drop(values);
        writeln!(exact, "batch\t{count}\t{checksum}\t{bytes}\t0")?;
        if let Some(timing) = timing {
            let (retained, streamed) = samples(
                || black_box(materialized()).iter().sum::<i128>(),
                || evaluations().sum::<i128>(),
                6,
            );
            let (aa, control) = samples(
                || evaluations().sum::<i128>(),
                || evaluations().sum::<i128>(),
                6,
            );
            writeln!(
                timing,
                "batch\t{count}\t{}\t{}\t{}\t{}",
                csv(&retained),
                csv(&streamed),
                csv(&aa),
                csv(&control)
            )?;
        }
    }
    Ok(())
}

fn extended(exact: &mut impl Write, timing: &mut Option<File>) -> Result<()> {
    for order in [101, 1009, 8191] {
        for (label, weights) in [
            ("consecutive", (1..=10).collect::<Vec<i64>>()),
            ("ternary", (0..10).map(|i| 3i64.pow(i)).collect()),
        ] {
            let shells = coverage::audit(order, &weights, 10)?;
            assert_eq!(
                shells.iter().map(|shell| shell.vectors).sum::<u64>(),
                3u64.pow(10) - 1
            );
            for shell in &shells {
                assert_eq!(
                    shell.vectors,
                    [20, 180, 960, 3360, 8064, 13440, 15360, 11520, 5120, 1024][shell.arity - 1]
                );
                assert!(
                    u128::from(shell.vectors - shell.identity).pow(2)
                        <= shell.orbits as u128 * shell.energy
                );
                writeln!(
                    exact,
                    "shell\t{order}\t{label}\t{}\t{}",
                    shell.arity,
                    csv(&shell_fields(shell))
                )?;
            }
        }
    }

    let degrees = [4u64, 8, 16, 32, 64, 128];
    let nested = degrees
        .iter()
        .map(|&degree| (0..degree).collect())
        .collect::<Vec<_>>();
    let mut start = 0;
    let disjoint = degrees
        .iter()
        .map(|&degree| {
            let roots = (start..start + degree).collect();
            start += degree;
            roots
        })
        .collect::<Vec<_>>();
    let repeated = degrees
        .iter()
        .map(|&degree| (0..degree).map(|i| i % 4).collect())
        .collect::<Vec<_>>();
    for (family, factors) in [
        ("nested", nested),
        ("disjoint", disjoint),
        ("repeated_block", repeated),
    ] {
        check_circuit(family, 257, &factors, None, exact, timing)?;
    }

    extended_polynomials(exact, timing)?;
    sparse_polynomials(exact, timing)?;
    extended_batches(exact, timing)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if !(2..=3).contains(&args.len()) {
        return Err("usage: replay FIXTURES.tsv EXACT.tsv [TIMINGS.tsv]".into());
    }
    let mut exact = Vec::new();
    let mut timings = args.get(2).map(File::create).transpose()?;
    replay(Path::new(&args[0]), &mut exact, &mut timings)?;
    extended(&mut exact, &mut timings)?;
    fs::write(&args[1], exact)?;
    println!("Verified Python replay and all extended Rust controls.");
    Ok(())
}
