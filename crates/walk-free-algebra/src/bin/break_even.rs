//! Isolated worker for the held-out integer polynomial experiment.

use std::env;
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::str::FromStr;
use std::time::Instant;
use walk_free_algebra::polynomial::{EvaluationMethod, LongBatchPolicy, Polynomial, TaylorTable};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const PREFIXES: [usize; 4] = [1, 64, 1024, 8192];

struct QueryPoint {
    coordinates: Vec<i128>,
    answer: i128,
}

struct Fixture {
    polynomial: Polynomial,
    radii: Vec<i128>,
    points: Vec<QueryPoint>,
    queries: Vec<usize>,
}

fn numbers<T: FromStr>(line: &str) -> Result<Vec<T>>
where
    T::Err: std::error::Error + 'static,
{
    line.split_ascii_whitespace()
        .map(|value| value.parse().map_err(Into::into))
        .collect()
}

impl Fixture {
    fn read(path: &Path) -> Result<Self> {
        let payload = fs::read_to_string(path)?;
        let mut lines = payload.lines();
        let header = numbers::<usize>(lines.next().ok_or("missing fixture header")?)?;
        let &[dimension, radius, term_count, point_count] = header.as_slice() else {
            return Err("fixture header requires four fields".into());
        };
        let mut terms = Vec::with_capacity(term_count);
        for _ in 0..term_count {
            let line = lines.next().ok_or("missing term")?;
            let (coefficient, exponents) = line.split_once('\t').ok_or("invalid term")?;
            terms.push((numbers(exponents)?, coefficient.parse()?));
        }
        let polynomial = Polynomial::new(dimension, terms)?;
        let radii = vec![i128::try_from(radius)?; dimension];
        let mut points = Vec::with_capacity(point_count);
        for _ in 0..point_count {
            let line = lines.next().ok_or("missing point")?;
            let (answer, coordinates) = line.split_once('\t').ok_or("invalid point")?;
            points.push(QueryPoint {
                coordinates: numbers(coordinates)?,
                answer: answer.parse()?,
            });
        }
        let queries = numbers::<usize>(lines.next().ok_or("missing query order")?)?;
        if queries.len() != PREFIXES[3]
            || queries.iter().any(|&index| index >= points.len())
            || lines.next().is_some()
        {
            return Err("invalid query order or trailing input".into());
        }
        Ok(Self {
            polynomial,
            radii,
            points,
            queries,
        })
    }

    fn taylor(&self) -> walk_free_algebra::Result<TaylorTable> {
        TaylorTable::new_factored(&self.polynomial, &self.radii, &[2, 3, 5], 1024, 65536)
    }

    fn check(&self) -> Result<()> {
        let horner = self.polynomial.compile_horner();
        let taylor = self.taylor();
        // Report a Taylor budget error after verifying the Horner arm.
        let mut checked_taylor = 0;
        for (index, &point) in self.queries.iter().enumerate() {
            let query = &self.points[point];
            if horner.evaluate(&query.coordinates)? != query.answer {
                return Err(format!("Horner mismatch at query {index}").into());
            }
            if let Ok(taylor) = &taylor {
                if taylor.evaluate(&query.coordinates)? != query.answer {
                    return Err(format!("Taylor mismatch at query {index}").into());
                }
                checked_taylor += 1;
            }
        }
        if let Err(error) = taylor {
            println!("check_error\t{}\t{error}", self.queries.len());
            return Err(error.into());
        }
        println!("check\t{}\t{checked_taylor}", self.queries.len());
        Ok(())
    }
}

struct Memory {
    rss_kib: u64,
    peak_kib: u64,
}

fn memory() -> Result<Memory> {
    let status = fs::read_to_string("/proc/self/status")?;
    let read_field = |label: &str| -> Result<u64> {
        let value = status
            .lines()
            .find_map(|line| line.strip_prefix(label))
            .and_then(|value| value.split_ascii_whitespace().next())
            .ok_or("missing Linux process memory field")?;
        Ok(value.parse()?)
    };
    Ok(Memory {
        rss_kib: read_field("VmRSS:")?,
        peak_kib: read_field("VmHWM:")?,
    })
}

fn timed_queries(
    fixture: &Fixture,
    prefixes: &[usize],
    evaluate: impl Fn(&[i128]) -> walk_free_algebra::Result<i128>,
) -> Result<()> {
    let mut checksum = 0i128;
    let mut expected = 0i128;
    let mut total_ns = 0u128;
    let mut previous = 0;
    for &count in prefixes {
        let start = Instant::now();
        for &index in &fixture.queries[previous..count] {
            let point = &fixture.points[index];
            checksum = checksum.wrapping_add(evaluate(black_box(&point.coordinates))?);
        }
        total_ns += start.elapsed().as_nanos();
        black_box(checksum);
        let peak = memory()?.peak_kib;
        for &index in &fixture.queries[previous..count] {
            expected = expected.wrapping_add(fixture.points[index].answer);
        }
        if checksum != expected {
            return Err(format!("checksum mismatch at prefix {count}").into());
        }
        println!("query\t{count}\t{total_ns}\t{peak}\t{checksum}");
        previous = count;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Policy {
    Fixed(EvaluationMethod),
    Baseline,
    Long(LongBatchPolicy),
}

impl Policy {
    fn choose(
        self,
        fixture: &Fixture,
        count: usize,
    ) -> walk_free_algebra::Result<EvaluationMethod> {
        match self {
            Self::Fixed(method) => Ok(method),
            Self::Baseline => fixture.polynomial.suggest_method(&fixture.radii, count),
            Self::Long(policy) => {
                fixture
                    .polynomial
                    .suggest_long_batch_method(&fixture.radii, count, policy)
            }
        }
    }
}

/// Time just one known batch length. All policies use this same path.
/// Write results into a common buffer so the oracle is off the timed path.
fn batch(fixture: &Fixture, count: usize, policy: Policy) -> Result<()> {
    let queries = &fixture.queries[..count];
    let mut outputs = vec![0i128; count];
    let start = Instant::now();
    let method = black_box(policy).choose(fixture, count)?;
    let dispatched = Instant::now();
    let (compiled, end) = match method {
        EvaluationMethod::Horner => {
            let plan = black_box(fixture.polynomial.compile_horner());
            let compiled = Instant::now();
            for (&index, result) in queries.iter().zip(&mut outputs) {
                *result = plan.evaluate(black_box(&fixture.points[index].coordinates))?;
            }
            (compiled, Instant::now())
        }
        EvaluationMethod::Taylor => {
            let plan = black_box(fixture.taylor()?);
            let compiled = Instant::now();
            for (&index, result) in queries.iter().zip(&mut outputs) {
                *result = plan.evaluate(black_box(&fixture.points[index].coordinates))?;
            }
            (compiled, Instant::now())
        }
    };
    let peak = memory()?.peak_kib;
    let mut checksum = 0i128;
    for (position, (&index, &result)) in queries.iter().zip(black_box(&outputs)).enumerate() {
        if result != fixture.points[index].answer {
            return Err(format!("{method:?} mismatch at query {position}").into());
        }
        checksum = checksum.wrapping_add(result);
    }
    println!(
        "batch\t{count}\t{method:?}\t{}\t{}\t{}\t{peak}\t{checksum}",
        (dispatched - start).as_nanos(),
        (compiled - dispatched).as_nanos(),
        (end - compiled).as_nanos(),
    );
    Ok(())
}

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or("missing fixture path")?;
    let arm = args.next().ok_or("expected check, horner, or taylor")?;
    let prefixes = if let Some(arg) = args.next() {
        let text = arg.to_str().ok_or("invalid prefix list")?;
        numbers::<usize>(&text.replace(',', " "))?
    } else {
        PREFIXES.to_vec()
    };
    if args.next().is_some() {
        return Err("unexpected argument".into());
    }
    let fixture = Fixture::read(Path::new(&path))?;
    if prefixes.first().copied().unwrap_or(0) == 0
        || prefixes.last().copied().unwrap_or(0) > fixture.queries.len()
        || prefixes.windows(2).any(|pair| pair[0] >= pair[1])
    {
        return Err("prefixes must be increasing positive counts within the fixture".into());
    }
    if arm == "inspect" {
        // Used only for the pre-timing fixture manifest.
        println!("wide\t{}", fixture.polynomial.wide_gap_count());
        for count in prefixes {
            let baseline = Policy::Baseline.choose(&fixture, count)?;
            let cutoff = Policy::Long(LongBatchPolicy::LowerThreshold).choose(&fixture, count)?;
            let gaps = Policy::Long(LongBatchPolicy::CheckGaps).choose(&fixture, count)?;
            println!("{count}\t{baseline:?}\t{cutoff:?}\t{gaps:?}");
        }
        return Ok(());
    }
    if let Some(policy) = arm.to_str().and_then(|v| v.strip_prefix("batch-")) {
        let &[count] = prefixes.as_slice() else {
            return Err("batch policy requires a single query count".into());
        };
        let policy = match policy {
            "horner" => Policy::Fixed(EvaluationMethod::Horner),
            "taylor" => Policy::Fixed(EvaluationMethod::Taylor),
            "select" => Policy::Baseline,
            "cutoff" => Policy::Long(LongBatchPolicy::LowerThreshold),
            "gaps" => Policy::Long(LongBatchPolicy::CheckGaps),
            _ => return Err("unrecognized batch policy".into()),
        };
        return batch(&fixture, count, policy);
    }
    if arm == "check" {
        return fixture.check();
    }
    let baseline = memory()?;
    let start = Instant::now();
    if arm == "horner" {
        let horner = black_box(fixture.polynomial.compile_horner());
        let ns = start.elapsed().as_nanos();
        println!(
            "setup\t{ns}\t{}\t{}\t{}\t0",
            baseline.rss_kib,
            baseline.peak_kib,
            memory()?.peak_kib
        );
        timed_queries(&fixture, &prefixes, |point| horner.evaluate(point))
    } else if arm == "taylor" {
        let taylor = black_box(fixture.taylor()?);
        let ns = start.elapsed().as_nanos();
        println!(
            "setup\t{ns}\t{}\t{}\t{}\t{}",
            baseline.rss_kib,
            baseline.peak_kib,
            memory()?.peak_kib,
            taylor.size().model_bytes
        );
        timed_queries(&fixture, &prefixes, |point| taylor.evaluate(point))
    } else {
        Err("expected check, horner, or taylor".into())
    }
}
