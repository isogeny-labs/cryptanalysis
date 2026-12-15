//! Minimal JSON value, writer and parser (no dependencies).
use std::fmt::Write;

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

pub fn obj(kv: Vec<(&str, J)>) -> J {
    J::Obj(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
pub fn s(x: &str) -> J {
    J::Str(x.to_string())
}
pub fn n<T: Into<f64>>(x: T) -> J {
    J::Num(x.into())
}

impl J {
    pub fn get(&self, k: &str) -> Option<&J> {
        match self {
            J::Obj(v) => v.iter().find(|(a, _)| a == k).map(|(_, b)| b),
            _ => None,
        }
    }
    pub fn str(&self) -> &str {
        match self {
            J::Str(x) => x,
            _ => "",
        }
    }
    pub fn num(&self) -> f64 {
        match self {
            J::Num(x) => *x,
            _ => f64::NAN,
        }
    }
    pub fn arr(&self) -> &[J] {
        match self {
            J::Arr(v) => v,
            _ => &[],
        }
    }
    pub fn gs(&self, k: &str) -> String {
        self.get(k).map(|x| x.str().to_string()).unwrap_or_default()
    }
    pub fn gn(&self, k: &str) -> f64 {
        self.get(k).map(|x| x.num()).unwrap_or(f64::NAN)
    }
    pub fn gb(&self, k: &str) -> bool {
        matches!(self.get(k), Some(J::Bool(true)))
    }
    pub fn write(&self, out: &mut String) {
        match self {
            J::Null => out.push_str("null"),
            J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            J::Num(x) => {
                if x.is_finite() {
                    if x.fract() == 0.0 && x.abs() < 1e15 {
                        let _ = write!(out, "{}", *x as i64);
                    } else {
                        let _ = write!(out, "{x}");
                    }
                } else {
                    out.push_str("null")
                }
            }
            J::Str(t) => {
                out.push('"');
                for ch in t.chars() {
                    match ch {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        '\t' => out.push_str("\\t"),
                        c if (c as u32) < 0x20 => {
                            let _ = write!(out, "\\u{:04x}", c as u32);
                        }
                        c => out.push(c),
                    }
                }
                out.push('"');
            }
            J::Arr(v) => {
                out.push('[');
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    x.write(out);
                }
                out.push(']');
            }
            J::Obj(v) => {
                out.push('{');
                for (i, (k, x)) in v.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    J::Str(k.clone()).write(out);
                    out.push(':');
                    x.write(out);
                }
                out.push('}');
            }
        }
    }
    pub fn to_string(&self) -> String {
        let mut o = String::new();
        self.write(&mut o);
        o
    }
}

pub fn parse(src: &str) -> Result<J, String> {
    let b: Vec<char> = src.chars().collect();
    let mut i = 0;
    let v = val(&b, &mut i)?;
    Ok(v)
}

fn ws(b: &[char], i: &mut usize) {
    while *i < b.len() && b[*i].is_whitespace() {
        *i += 1;
    }
}

fn val(b: &[char], i: &mut usize) -> Result<J, String> {
    ws(b, i);
    match b.get(*i) {
        None => Err("eof".into()),
        Some('n') => {
            *i += 4;
            Ok(J::Null)
        }
        Some('t') => {
            *i += 4;
            Ok(J::Bool(true))
        }
        Some('f') => {
            *i += 5;
            Ok(J::Bool(false))
        }
        Some('"') => Ok(J::Str(string(b, i)?)),
        Some('[') => {
            *i += 1;
            let mut v = vec![];
            loop {
                ws(b, i);
                if b.get(*i) == Some(&']') {
                    *i += 1;
                    return Ok(J::Arr(v));
                }
                v.push(val(b, i)?);
                ws(b, i);
                if b.get(*i) == Some(&',') {
                    *i += 1;
                }
            }
        }
        Some('{') => {
            *i += 1;
            let mut v = vec![];
            loop {
                ws(b, i);
                if b.get(*i) == Some(&'}') {
                    *i += 1;
                    return Ok(J::Obj(v));
                }
                let k = string(b, i)?;
                ws(b, i);
                if b.get(*i) != Some(&':') {
                    return Err("expected :".into());
                }
                *i += 1;
                v.push((k, val(b, i)?));
                ws(b, i);
                if b.get(*i) == Some(&',') {
                    *i += 1;
                }
            }
        }
        Some(_) => {
            let st = *i;
            while *i < b.len() && (b[*i].is_ascii_digit() || "+-.eE".contains(b[*i])) {
                *i += 1;
            }
            let t: String = b[st..*i].iter().collect();
            t.parse::<f64>().map(J::Num).map_err(|e| format!("{e}: {t}"))
        }
    }
}

fn string(b: &[char], i: &mut usize) -> Result<String, String> {
    if b.get(*i) != Some(&'"') {
        return Err("expected string".into());
    }
    *i += 1;
    let mut o = String::new();
    while *i < b.len() {
        match b[*i] {
            '"' => {
                *i += 1;
                return Ok(o);
            }
            '\\' => {
                *i += 1;
                match b[*i] {
                    'n' => o.push('\n'),
                    't' => o.push('\t'),
                    'u' => {
                        let h: String = b[*i + 1..*i + 5].iter().collect();
                        o.push(char::from_u32(u32::from_str_radix(&h, 16).unwrap_or(63)).unwrap_or('?'));
                        *i += 4;
                    }
                    c => o.push(c),
                }
                *i += 1;
            }
            c => {
                o.push(c);
                *i += 1;
            }
        }
    }
    Err("unterminated string".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let j = obj(vec![("a", n(3.0)), ("b", J::Arr(vec![s("x\"y"), J::Null, J::Bool(true)])), ("c", n(2.5))]);
        let t = j.to_string();
        assert_eq!(parse(&t).unwrap(), j);
    }
}
