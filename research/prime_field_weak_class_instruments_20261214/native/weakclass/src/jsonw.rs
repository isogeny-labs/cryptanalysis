//! A tiny JSON writer. Floats are emitted with fixed precision so a replay of the
//! same run is byte-identical and so no value is silently rounded to zero.

pub fn f(v: f64) -> String {
    if v.is_finite() {
        format!("{:.9}", v)
    } else {
        // NaN and both infinities become JSON null: a missing value is never a zero.
        "null".to_string()
    }
}

pub fn s(v: &str) -> String {
    let mut out = String::with_capacity(v.len() + 2);
    out.push('"');
    for c in v.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn obj(fields: &[(&str, String)]) -> String {
    let inner: Vec<String> = fields
        .iter()
        .map(|(k, v)| format!("{}:{}", s(k), v))
        .collect();
    format!("{{{}}}", inner.join(","))
}

pub fn arr(items: &[String]) -> String {
    format!("[{}]", items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_shapes() {
        assert_eq!(s("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
        assert_eq!(obj(&[("k", "1".into())]), "{\"k\":1}");
        assert_eq!(arr(&["1".into(), "2".into()]), "[1,2]");
        assert_eq!(f(f64::NAN), "null");
        assert_eq!(f(0.5), "0.500000000");
    }
}
