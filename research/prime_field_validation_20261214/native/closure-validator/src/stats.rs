//! Statistics and a CSV reader, written for this validator.
//!
//! Every function here is reimplemented from its definition rather than taken
//! from a producer's crate, so that a re-derived number is independent evidence
//! and not an echo of the code that produced it.

/// Arithmetic mean. `None` on an empty sample (never 0.0).
pub fn mean(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    Some(xs.iter().sum::<f64>() / xs.len() as f64)
}

/// Population standard deviation (divide by n).
pub fn sd_pop(xs: &[f64]) -> Option<f64> {
    let m = mean(xs)?;
    Some((xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / xs.len() as f64).sqrt())
}

/// Sample standard deviation (divide by n-1). `None` for n < 2.
pub fn sd_sample(xs: &[f64]) -> Option<f64> {
    if xs.len() < 2 {
        return None;
    }
    let m = mean(xs)?;
    Some((xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (xs.len() - 1) as f64).sqrt())
}

/// Geometric mean of strictly positive values. `None` if empty or any value <= 0.
pub fn geomean(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() || xs.iter().any(|x| *x <= 0.0) {
        return None;
    }
    Some((xs.iter().map(|x| x.ln()).sum::<f64>() / xs.len() as f64).exp())
}

/// z = (x - mean) / sd. `None` when sd is 0 or undefined, so a degenerate null
/// gives "unknown", not a spurious infinity.
pub fn zscore(x: f64, null: &[f64], sample_sd: bool) -> Option<f64> {
    let m = mean(null)?;
    let s = if sample_sd { sd_sample(null)? } else { sd_pop(null)? };
    if s == 0.0 || !s.is_finite() {
        return None;
    }
    Some((x - m) / s)
}

/// A whitespace-free CSV with a header row. Returns (header, rows).
pub struct Csv {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Csv {
    pub fn read(path: &str) -> Result<Csv, String> {
        let s = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let mut lines = s.lines().filter(|l| !l.trim().is_empty());
        let header: Vec<String> = lines
            .next()
            .ok_or_else(|| format!("{path}: empty"))?
            .split(',')
            .map(|x| x.trim().to_string())
            .collect();
        let mut rows = vec![];
        for (n, l) in lines.enumerate() {
            let r: Vec<String> = l.split(',').map(|x| x.trim().to_string()).collect();
            if r.len() != header.len() {
                return Err(format!("{path}:{}: {} fields, header has {}", n + 2, r.len(), header.len()));
            }
            rows.push(r);
        }
        Ok(Csv { header, rows })
    }

    pub fn col(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }

    /// Field of a row by column name, as text.
    pub fn get<'a>(&'a self, row: &'a [String], name: &str) -> Option<&'a str> {
        self.col(name).and_then(|i| row.get(i)).map(|s| s.as_str())
    }

    /// Field of a row by column name, as f64. Empty or unparseable gives `None`.
    pub fn num(&self, row: &[String], name: &str) -> Option<f64> {
        self.get(row, name).and_then(|s| if s.is_empty() { None } else { s.parse::<f64>().ok() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_match_hand_values() {
        let xs = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        assert!((mean(&xs).unwrap() - 5.0).abs() < 1e-12);
        // textbook example: population sd 2, sample sd 2 * sqrt(8/7)
        assert!((sd_pop(&xs).unwrap() - 2.0).abs() < 1e-12);
        assert!((sd_sample(&xs).unwrap() - 2.0 * (8.0f64 / 7.0).sqrt()).abs() < 1e-12);
    }

    #[test]
    fn geomean_of_powers_is_exact_enough() {
        // geometric mean of 1,2,4,8 is 2^1.5
        let g = geomean(&[1.0, 2.0, 4.0, 8.0]).unwrap();
        assert!((g - 2.0f64.powf(1.5)).abs() < 1e-12);
        // a telescoping ratio chain: geomean of ratios = (last/first)^(1/k)
        let levels = [10.0, 50.0, 250.0, 1250.0];
        let ratios: Vec<f64> = levels.windows(2).map(|w| w[1] / w[0]).collect();
        assert!((geomean(&ratios).unwrap() - 5.0).abs() < 1e-12);
    }

    #[test]
    fn degenerate_inputs_are_none_not_zero() {
        assert_eq!(mean(&[]), None);
        assert_eq!(sd_sample(&[1.0]), None);
        assert_eq!(geomean(&[1.0, 0.0]), None, "a zero makes the geometric mean undefined");
        assert_eq!(geomean(&[1.0, -2.0]), None);
        assert_eq!(zscore(1.0, &[2.0, 2.0, 2.0], false), None, "sd 0 must not give infinity");
    }

    #[test]
    fn zscore_definition() {
        let null = [1.0, 2.0, 3.0, 4.0, 5.0];
        // population sd of 1..5 is sqrt(2)
        let z = zscore(6.0, &null, false).unwrap();
        assert!((z - 3.0 / 2.0f64.sqrt()).abs() < 1e-12);
    }
}
