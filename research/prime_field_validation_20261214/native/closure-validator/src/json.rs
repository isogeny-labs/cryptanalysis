//! Minimal JSON reader, written for this validator. No dependency on any
//! producer's parser: the point of V2 is that the numbers are re-read by code
//! the producing sessions did not write.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(BTreeMap<String, J>),
}

impl J {
    /// Field of an object, or `None`.
    pub fn get(&self, k: &str) -> Option<&J> {
        match self {
            J::Obj(m) => m.get(k),
            _ => None,
        }
    }
    /// Field as f64. Missing field or wrong type gives `None` — never 0.0,
    /// because a missing counter must stay "unknown", not become zero.
    pub fn f(&self, k: &str) -> Option<f64> {
        match self.get(k) {
            Some(J::Num(x)) => Some(*x),
            _ => None,
        }
    }
    pub fn i(&self, k: &str) -> Option<i64> {
        self.f(k).map(|x| x as i64)
    }
    pub fn s(&self, k: &str) -> Option<&str> {
        match self.get(k) {
            Some(J::Str(s)) => Some(s.as_str()),
            _ => None,
        }
    }
    pub fn b(&self, k: &str) -> Option<bool> {
        match self.get(k) {
            Some(J::Bool(v)) => Some(*v),
            _ => None,
        }
    }
    /// Exercised by the parser tests; the study modules read objects only.
    #[allow(dead_code)]
    pub fn arr(&self) -> Option<&Vec<J>> {
        match self {
            J::Arr(v) => Some(v),
            _ => None,
        }
    }
}

pub fn parse(s: &str) -> Result<J, String> {
    let b = s.as_bytes();
    let mut i = 0usize;
    let v = val(b, &mut i)?;
    skip_ws(b, &mut i);
    if i != b.len() {
        return Err(format!("trailing input at byte {i}"));
    }
    Ok(v)
}

fn skip_ws(b: &[u8], i: &mut usize) {
    while *i < b.len() && (b[*i] as char).is_ascii_whitespace() {
        *i += 1;
    }
}

fn val(b: &[u8], i: &mut usize) -> Result<J, String> {
    skip_ws(b, i);
    if *i >= b.len() {
        return Err("unexpected end".into());
    }
    match b[*i] {
        b'{' => {
            *i += 1;
            let mut m = BTreeMap::new();
            skip_ws(b, i);
            if *i < b.len() && b[*i] == b'}' {
                *i += 1;
                return Ok(J::Obj(m));
            }
            loop {
                skip_ws(b, i);
                let k = match val(b, i)? {
                    J::Str(s) => s,
                    other => return Err(format!("object key is not a string: {other:?}")),
                };
                skip_ws(b, i);
                if *i >= b.len() || b[*i] != b':' {
                    return Err(format!("expected ':' at byte {i}"));
                }
                *i += 1;
                let v = val(b, i)?;
                m.insert(k, v);
                skip_ws(b, i);
                if *i < b.len() && b[*i] == b',' {
                    *i += 1;
                    continue;
                }
                if *i < b.len() && b[*i] == b'}' {
                    *i += 1;
                    return Ok(J::Obj(m));
                }
                return Err(format!("expected ',' or '}}' at byte {i}"));
            }
        }
        b'[' => {
            *i += 1;
            let mut v = vec![];
            skip_ws(b, i);
            if *i < b.len() && b[*i] == b']' {
                *i += 1;
                return Ok(J::Arr(v));
            }
            loop {
                v.push(val(b, i)?);
                skip_ws(b, i);
                if *i < b.len() && b[*i] == b',' {
                    *i += 1;
                    continue;
                }
                if *i < b.len() && b[*i] == b']' {
                    *i += 1;
                    return Ok(J::Arr(v));
                }
                return Err(format!("expected ',' or ']' at byte {i}"));
            }
        }
        b'"' => {
            *i += 1;
            let mut out = String::new();
            while *i < b.len() {
                match b[*i] {
                    b'"' => {
                        *i += 1;
                        return Ok(J::Str(out));
                    }
                    b'\\' => {
                        *i += 1;
                        if *i >= b.len() {
                            return Err("bad escape".into());
                        }
                        let c = b[*i];
                        *i += 1;
                        match c {
                            b'n' => out.push('\n'),
                            b't' => out.push('\t'),
                            b'r' => out.push('\r'),
                            b'b' => out.push('\u{8}'),
                            b'f' => out.push('\u{c}'),
                            b'u' => {
                                if *i + 4 > b.len() {
                                    return Err("bad \\u".into());
                                }
                                let h = std::str::from_utf8(&b[*i..*i + 4]).map_err(|e| e.to_string())?;
                                let n = u32::from_str_radix(h, 16).map_err(|e| e.to_string())?;
                                out.push(char::from_u32(n).unwrap_or('\u{fffd}'));
                                *i += 4;
                            }
                            other => out.push(other as char),
                        }
                    }
                    _ => {
                        let st = *i;
                        while *i < b.len() && b[*i] != b'"' && b[*i] != b'\\' {
                            *i += 1;
                        }
                        out.push_str(std::str::from_utf8(&b[st..*i]).map_err(|e| e.to_string())?);
                    }
                }
            }
            Err("unterminated string".into())
        }
        b't' if b[*i..].starts_with(b"true") => {
            *i += 4;
            Ok(J::Bool(true))
        }
        b'f' if b[*i..].starts_with(b"false") => {
            *i += 5;
            Ok(J::Bool(false))
        }
        b'n' if b[*i..].starts_with(b"null") => {
            *i += 4;
            Ok(J::Null)
        }
        _ => {
            let st = *i;
            if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') {
                *i += 1;
            }
            while *i < b.len()
                && (b[*i].is_ascii_digit() || b[*i] == b'.' || b[*i] == b'e' || b[*i] == b'E' || b[*i] == b'-' || b[*i] == b'+')
            {
                *i += 1;
            }
            let t = std::str::from_utf8(&b[st..*i]).map_err(|e| e.to_string())?;
            t.parse::<f64>().map(J::Num).map_err(|e| format!("bad number {t:?}: {e}"))
        }
    }
}

/// Read a JSON-lines file into one value per non-blank line.
pub fn read_jsonl(path: &str) -> Result<Vec<J>, String> {
    let s = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut out = vec![];
    for (n, ln) in s.lines().enumerate() {
        if ln.trim().is_empty() {
            continue;
        }
        out.push(parse(ln).map_err(|e| format!("{path}:{}: {e}", n + 1))?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalars_objects_arrays() {
        assert_eq!(parse("3.5").unwrap(), J::Num(3.5));
        assert_eq!(parse("-2e3").unwrap(), J::Num(-2000.0));
        assert_eq!(parse("true").unwrap(), J::Bool(true));
        assert_eq!(parse("null").unwrap(), J::Null);
        let v = parse(r#"{"a":1,"b":[1,2,{"c":"x\ny"}],"d":false}"#).unwrap();
        assert_eq!(v.f("a"), Some(1.0));
        assert_eq!(v.b("d"), Some(false));
        assert_eq!(v.get("b").unwrap().arr().unwrap().len(), 3);
        assert_eq!(v.get("b").unwrap().arr().unwrap()[2].s("c"), Some("x\ny"));
    }

    #[test]
    fn missing_field_is_none_not_zero() {
        // A missing counter must never read as 0: that would turn "unknown" into a
        // measured zero, which the cost-accounting rules forbid.
        let v = parse(r#"{"a":1}"#).unwrap();
        assert_eq!(v.f("absent"), None);
        assert_eq!(v.i("absent"), None);
        assert_eq!(v.s("a"), None, "a number must not read as a string");
    }

    #[test]
    fn rejects_malformed() {
        assert!(parse(r#"{"a":}"#).is_err());
        assert!(parse(r#"{"a":1,}"#).is_err());
        assert!(parse(r#"[1,2"#).is_err());
        assert!(parse(r#"{"a":1} junk"#).is_err());
    }

    #[test]
    fn unicode_escape() {
        assert_eq!(parse(r#""Aé""#).unwrap(), J::Str("Aé".into()));
    }
}
