//! Minimal reader for `formalization.yaml` `status.axioms`.
//!
//! This is not a general YAML parser. It reads the `status:` block and the
//! `axioms:` list inside it. Quoted and unquoted names are accepted.

/// Parsed `status.axioms` list, in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YamlAxioms {
    /// Axiom names as written, quotes stripped.
    pub axioms: Vec<String>,
}

/// Why YAML ingest failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum YamlError {
    /// `status.axioms` was absent.
    MissingAxioms,
    /// A list item was empty or malformed.
    Malformed(String),
}

impl core::fmt::Display for YamlError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::MissingAxioms => f.write_str("formalization.yaml missing status.axioms"),
            Self::Malformed(s) => write!(f, "formalization.yaml malformed: {s}"),
        }
    }
}

/// Parse `status.axioms` from a formal-papers `formalization.yaml`.
pub fn parse_status_axioms(text: &str) -> Result<YamlAxioms, YamlError> {
    let mut in_status = false;
    let mut in_axioms = false;
    let mut axioms = Vec::new();
    let mut saw_axioms_key = false;

    for raw in text.lines() {
        let line = strip_comment(raw);
        if line.trim().is_empty() {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let trimmed = line.trim();

        if indent == 0 {
            in_status = trimmed == "status:";
            in_axioms = false;
            continue;
        }
        if !in_status {
            continue;
        }
        if trimmed == "axioms:" {
            in_axioms = true;
            saw_axioms_key = true;
            continue;
        }
        if in_axioms {
            if let Some(item) = trimmed.strip_prefix("- ") {
                let name = unquote(item.trim());
                if name.is_empty() {
                    return Err(YamlError::Malformed(trimmed.to_string()));
                }
                axioms.push(name);
                continue;
            }
            if indent <= 2 && (trimmed.ends_with(':') || !trimmed.starts_with('-')) {
                in_axioms = false;
            }
        }
    }

    if !saw_axioms_key {
        return Err(YamlError::MissingAxioms);
    }
    Ok(YamlAxioms { axioms })
}

fn strip_comment(line: &str) -> &str {
    let mut in_quote = false;
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => in_quote = !in_quote,
            b'#' if !in_quote => return &line[..i],
            _ => {}
        }
        i += 1;
    }
    line
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    if s.len() >= 2 {
        let b = s.as_bytes();
        if (b[0] == b'"' && b[s.len() - 1] == b'"') || (b[0] == b'\'' && b[s.len() - 1] == b'\'') {
            return s[1..s.len() - 1].to_string();
        }
    }
    s.to_string()
}

/// Canonical YAML-axioms body.
pub fn render_yaml_axioms(axioms: &[String]) -> String {
    let mut out = String::from("MTR-YAML1\n");
    for ax in axioms {
        out.push_str("axiom ");
        out.push_str(ax);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_and_unquoted() {
        let y = "status:\n  axioms:\n    - \"propext\"\n    - Classical.choice\n    - Quot.sound\n  sorry_count: 0\n";
        let p = parse_status_axioms(y).unwrap();
        assert_eq!(p.axioms, vec!["propext", "Classical.choice", "Quot.sound"]);
    }
}
