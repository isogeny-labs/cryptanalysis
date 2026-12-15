//! Census of `[pcc:...]` tags and minted `PCC-*` ids in a report or PR body
//! (checklist item f). Informational per line; the lab's own
//! `tools/pcc/pcc.py lint-prose` remains the authority on PR bodies.

pub struct Census {
    pub bytes: usize,
    pub lines: usize,
    pub unverified_tags: usize,
    /// `[pcc:...]` tags that cite something other than the literal `unverified`
    pub other_tags: Vec<String>,
    pub minted_ids: usize,
    pub minted_examples: Vec<String>,
    pub blanket_statement: Option<String>,
    /// lines with a numeral and no `[pcc:` tag on the line (excluding headings,
    /// table rules and code)
    pub untagged_number_lines: Vec<String>,
}

pub fn census(text: &str) -> Census {
    let mut c = Census {
        bytes: text.len(),
        lines: text.lines().count(),
        unverified_tags: 0,
        other_tags: vec![],
        minted_ids: 0,
        minted_examples: vec![],
        blanket_statement: None,
        untagged_number_lines: vec![],
    };
    // tags
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(pos) = text[i..].find("[pcc:") {
        let start = i + pos;
        let rest = &text[start + 5..];
        let end = rest.find(']').map(|e| e + 5);
        match end {
            Some(e) => {
                let inner = &text[start + 5..start + e];
                if inner == "unverified" {
                    c.unverified_tags += 1;
                } else {
                    c.other_tags.push(inner.chars().take(40).collect());
                }
                i = start + e + 1;
            }
            None => {
                c.other_tags.push("unterminated".into());
                break;
            }
        }
    }
    let _ = b;
    // minted ids: `PCC-` followed by an id character (the literal "PCC-*" is a
    // phrase, not an id)
    let mut i = 0;
    while let Some(pos) = text[i..].find("PCC-") {
        let at = i + pos;
        let tail: String = text[at + 4..].chars().take(1).collect();
        if tail.chars().next().map(|ch| ch.is_ascii_alphanumeric()).unwrap_or(false) {
            c.minted_ids += 1;
            if c.minted_examples.len() < 5 {
                c.minted_examples.push(text[at..].chars().take(24).collect());
            }
        }
        i = at + 4;
    }
    for (n, line) in text.lines().enumerate() {
        let t = line.trim();
        if n < 12 && t.contains("[pcc:unverified]") && (t.contains("Every number") || t.contains("every number") || t.contains("All numbers") || t.contains("all numbers")) && c.blanket_statement.is_none() {
            c.blanket_statement = Some(t.chars().take(110).collect());
        }
        let has_digit = t.chars().any(|ch| ch.is_ascii_digit());
        let is_heading = t.starts_with('#');
        let is_rule = t.starts_with('|') && t.chars().all(|ch| matches!(ch, '|' | '-' | ':' | ' '));
        let is_code_or_link = t.starts_with("```") || t.starts_with("![") || t.starts_with("<");
        if has_digit && !t.contains("[pcc:") && !is_heading && !is_rule && !is_code_or_link && c.untagged_number_lines.len() < 400 {
            c.untagged_number_lines.push(t.chars().take(96).collect());
        }
    }
    c
}

impl Census {
    pub fn report(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("bytes {} lines {}\n", self.bytes, self.lines));
        s.push_str(&format!("[pcc:unverified] tags: {}\n", self.unverified_tags));
        s.push_str(&format!("[pcc:<other>] tags: {}{}\n", self.other_tags.len(), if self.other_tags.is_empty() { String::new() } else { format!(" {:?}", self.other_tags) }));
        s.push_str(&format!("minted `PCC-<id>` occurrences: {}{}\n", self.minted_ids, if self.minted_examples.is_empty() { String::new() } else { format!(" {:?}", self.minted_examples) }));
        s.push_str(&format!("blanket tag statement: {}\n", self.blanket_statement.as_deref().unwrap_or("(none in the first 12 lines)")));
        s.push_str(&format!("lines with a numeral and no tag on the line: {} (informational; producers use a blanket statement plus inline tags)\n", self.untagged_number_lines.len()));
        s.push_str(&format!("first untagged numeral lines: {:?}\n", self.untagged_number_lines.iter().take(6).collect::<Vec<_>>()));
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_and_ids() {
        let t = "Every number is [pcc:unverified].\nNo `PCC-*` id is minted; see PCC-7ab1 and PCC-7ab2. A verified cite [pcc:abc123].\n| a | b |\n|---|---|\n| 5 | 6 |\n## 1. Question\n";
        let c = census(t);
        assert_eq!(c.unverified_tags, 1);
        assert_eq!(c.other_tags, vec!["abc123".to_string()]);
        assert_eq!(c.minted_ids, 2, "the phrase PCC-* is not an id");
        assert!(c.blanket_statement.is_some());
        assert_eq!(c.untagged_number_lines, vec!["| 5 | 6 |".to_string()]);
    }
}
