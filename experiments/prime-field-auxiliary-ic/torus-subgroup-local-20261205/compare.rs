use prime_field_auxiliary_ic::{Backend, Curve, FactorBase, MultiSignedRelation, Point};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
    time::Instant,
};

const QUERY_COUNT: usize = 2048;

struct SplitMix64(u64);

impl SplitMix64 {
    fn below(&mut self, modulus: usize) -> usize {
        let modulus = modulus as u64;
        let threshold = modulus.wrapping_neg() % modulus;
        loop {
            self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            let value = z ^ (z >> 31);
            if value >= threshold {
                return (value % modulus) as usize;
            }
        }
    }
}

struct Seeds {
    p: u64,
    depth: u8,
    replicate: usize,
    targets: u64,
    random_base: u64,
    torus_subset: u64,
    velu_subset: u64,
}

fn load_seeds(path: &Path) -> Vec<Seeds> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .skip(1)
        .map(|row| {
            let fields: Vec<_> = row.split(',').collect();
            assert_eq!(fields.len(), 7);
            let seed = |i: usize| u64::from_str_radix(fields[i], 16).unwrap();
            Seeds {
                p: fields[0].parse().unwrap(),
                depth: fields[1].parse().unwrap(),
                replicate: fields[2].parse().unwrap(),
                targets: seed(3),
                random_base: seed(4),
                torus_subset: seed(5),
                velu_subset: seed(6),
            }
        })
        .collect()
}

fn affine_points<const B: u32>(curve: Curve<B>) -> Vec<Point> {
    let mut points = Vec::new();
    for x in 0..curve.modulus() {
        if let Some(point) = curve.lift_x(x).unwrap() {
            points.push(point);
            if point.y() != 0 {
                points.push(curve.negate(point).unwrap());
            }
        }
    }
    points
}

fn prime(n: u64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn fixture<const B: u32>() -> (Curve<B>, Vec<Point>) {
    let range = if B == 7 { 51..=51 } else { 1..=128 };
    range
        .filter_map(|b| Curve::new(2, b).ok())
        .find_map(|curve| {
            let points = affine_points(curve);
            prime(points.len() as u64 + 1).then_some((curve, points))
        })
        .expect("bounded prime-order toy fixture")
}

fn velu_base<const B: u32>(curve: Curve<B>, depth: u8) -> FactorBase<B> {
    let source = Curve::<B>::new(1, 0).unwrap();
    let representative = (0..source.modulus())
        .filter_map(|x| source.lift_x(x).unwrap())
        .find(|&p| {
            source.mul(Some(p), 1 << (B - 1)).unwrap().is_some()
                && source.mul(Some(p), 1 << B).unwrap().is_none()
        })
        .unwrap();
    let kernel = source
        .mul(Some(representative), 1 << (B - u32::from(depth)))
        .unwrap()
        .unwrap();
    FactorBase::from_auxiliary_curve(curve, source, depth, kernel, representative, Backend::Auto)
        .unwrap()
}

fn subset<const B: u32>(base: &FactorBase<B>, k: usize, seed: u64) -> FactorBase<B> {
    let mut xs: Vec<u64> = base.representatives().iter().map(|p| p.x()).collect();
    if xs.len() > k {
        let mut rng = SplitMix64(seed);
        for i in 0..k {
            let j = i + rng.below(xs.len() - i);
            xs.swap(i, j);
        }
    }
    FactorBase::without_maps(base.curve(), &xs[..k]).unwrap()
}

struct Metrics {
    csv: BufWriter<File>,
    witnesses: BufWriter<File>,
    fixtures: BufWriter<File>,
}

struct Arm<'a, const B: u32> {
    name: &'static str,
    base: &'a FactorBase<B>,
    prep_ns: u128,
    conversion_ns: u128,
}

fn time_queries<const B: u32>(
    arm: &Arm<'_, B>,
    m: u8,
    targets: &[Point],
) -> (u128, u128, Vec<Option<MultiSignedRelation>>) {
    let start = Instant::now();
    let mut workspace = arm.base.workspace();
    let prime = arm
        .base
        .decompose_multi(m, targets[0], &mut workspace)
        .unwrap();
    let setup = start.elapsed().as_nanos();
    std::hint::black_box(prime);
    let mut answers = Vec::with_capacity(targets.len());
    let start = Instant::now();
    for &point in targets {
        answers.push(arm.base.decompose_multi(m, point, &mut workspace).unwrap());
    }
    (setup, start.elapsed().as_nanos(), answers)
}

fn record<const B: u32>(
    files: &mut Metrics,
    seeds: &Seeds,
    mode: &str,
    arm: &Arm<'_, B>,
    m: u8,
    slot: usize,
    targets: &[Point],
) -> Vec<bool> {
    let (setup, elapsed, answers) = time_queries(arm, m, targets);
    let key = format!(
        "{},{},{},{},{},{},{}",
        mode, seeds.p, seeds.depth, seeds.replicate, m, arm.name, slot
    );
    let points = arm.base.representatives();
    let mut exists = Vec::with_capacity(targets.len());
    for (&target, witness) in targets.iter().zip(answers) {
        exists.push(witness.is_some());
        if let Some(witness) = witness {
            let mut sum = None;
            for term in witness.summands() {
                let mut point = points[term.index];
                if term.negative {
                    point = arm.base.curve().negate(point).unwrap();
                }
                sum = arm.base.curve().add(sum, Some(point)).unwrap();
            }
            assert_eq!(sum, Some(target), "signed witness {key}");
            write!(files.witnesses, "{key},{},{}", target.x(), target.y()).unwrap();
            for term in witness.summands() {
                write!(
                    files.witnesses,
                    ",{}{}",
                    if term.negative { "-" } else { "+" },
                    term.index
                )
                .unwrap();
            }
            writeln!(files.witnesses).unwrap();
        } else {
            writeln!(files.witnesses, "{key},{},{},none", target.x(), target.y()).unwrap();
        }
    }
    let count = exists.iter().filter(|&&x| x).count();
    writeln!(
        files.csv,
        "{key},{},{},{},{},{},{},{},{}",
        arm.base.backend().name(),
        arm.base.raw_root_count(),
        points.len(),
        targets.len(),
        count,
        arm.prep_ns,
        arm.conversion_ns,
        setup
    )
    .unwrap();
    writeln!(files.csv, "query,{key},{elapsed}").unwrap();
    write!(files.fixtures, "columns,{key}").unwrap();
    for point in points {
        write!(files.fixtures, ",{}:{}", point.x(), point.y()).unwrap();
    }
    writeln!(files.fixtures).unwrap();
    exists
}

fn run_field<const B: u32>(files: &mut Metrics, schedule: &[Seeds]) {
    let start = Instant::now();
    let (curve, points) = fixture::<B>();
    let (a, b) = curve.coefficients();
    let order = points.len() as u64 + 1;
    let p = curve.modulus();
    let fixture_ns = start.elapsed().as_nanos();
    writeln!(files.fixtures, "curve,{p},{a},{b},{order}").unwrap();
    writeln!(files.csv, "fixture,{p},{a},{b},{order},{fixture_ns}").unwrap();
    for seeds in schedule.iter().filter(|row| row.p == p) {
        let start = Instant::now();
        let mut rng = SplitMix64(seeds.targets);
        let targets: Vec<_> = (0..QUERY_COUNT)
            .map(|_| points[rng.below(points.len())])
            .collect();
        writeln!(
            files.csv,
            "target_setup,{p},{},{},{}",
            seeds.depth,
            seeds.replicate,
            start.elapsed().as_nanos()
        )
        .unwrap();

        let start = Instant::now();
        let torus = FactorBase::torus_subgroup(curve, seeds.depth, None, Backend::Auto).unwrap();
        let torus_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        let direct = torus.direct_control().unwrap();
        let direct_ns = start.elapsed().as_nanos();
        assert_eq!(torus.representatives(), direct.representatives());
        let arms = [
            Arm {
                name: "torus_circuit",
                base: &torus,
                prep_ns: torus_ns,
                conversion_ns: 0,
            },
            Arm {
                name: "same_base_direct",
                base: &direct,
                prep_ns: torus_ns,
                conversion_ns: direct_ns,
            },
        ];
        for m in [2, 4] {
            let order = if seeds.replicate % 2 == 0 {
                [0, 1, 1, 0]
            } else {
                [1, 0, 0, 1]
            };
            let mut expected = None;
            for (slot, index) in order.into_iter().enumerate() {
                let exists = record(files, seeds, "paired", &arms[index], m, slot, &targets);
                match &expected {
                    Some(previous) => assert_eq!(&exists, previous, "same-base parity"),
                    None => expected = Some(exists),
                }
            }
        }

        let start = Instant::now();
        let velu = velu_base(curve, seeds.depth);
        let velu_ns = start.elapsed().as_nanos();
        let k = torus
            .representatives()
            .len()
            .min(velu.representatives().len());
        assert!(k > 0);
        let start = Instant::now();
        let torus_subset = subset(&torus, k, seeds.torus_subset);
        let torus_subset_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        let velu_subset = subset(&velu, k, seeds.velu_subset);
        let velu_subset_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        let (random, _) =
            FactorBase::random_control(curve, order, points[0], k, seeds.random_base, 100_000)
                .unwrap();
        let random_ns = start.elapsed().as_nanos();
        let coverage_arms = [
            Arm {
                name: "torus",
                base: &torus_subset,
                prep_ns: torus_ns,
                conversion_ns: torus_subset_ns,
            },
            Arm {
                name: "velu",
                base: &velu_subset,
                prep_ns: velu_ns,
                conversion_ns: velu_subset_ns,
            },
            Arm {
                name: "random",
                base: &random,
                prep_ns: random_ns,
                conversion_ns: 0,
            },
        ];
        let coverage_targets = if B == 7 { points.as_slice() } else { &targets };
        for m in [2, 4] {
            for (slot, arm) in coverage_arms.iter().enumerate() {
                assert_eq!(arm.base.representatives().len(), k);
                record(files, seeds, "coverage", arm, m, slot, coverage_targets);
            }
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let schedule = load_seeds(Path::new(&args[1]));
    let output = Path::new(&args[2]);
    std::fs::create_dir(output).unwrap();
    let open = |name| BufWriter::new(File::create(output.join(name)).unwrap());
    let mut files = Metrics {
        csv: open("raw.csv"),
        witnesses: open("witnesses.csv"),
        fixtures: open("fixtures.csv"),
    };
    writeln!(files.csv,"mode,p,depth,replicate,m,arm,slot,backend,raw_roots,columns,queries,hits,prep_ns,conversion_ns,priming_ns").unwrap();
    run_field::<7>(&mut files, &schedule);
    run_field::<13>(&mut files, &schedule);
    run_field::<17>(&mut files, &schedule);
    files.csv.flush().unwrap();
    files.witnesses.flush().unwrap();
    files.fixtures.flush().unwrap();
}
