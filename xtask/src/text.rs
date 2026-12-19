//! The Markdown the chapters use: one block per line, so each line is one unit to check and translate.

/// A figure: a line holding only `![caption](figures/file.png "alt text")`.
#[derive(Debug, PartialEq, Eq)]
pub struct Figure<'a> {
    pub caption: &'a str,
    pub file: &'a str,
    pub alt: &'a str,
}

pub fn figure(line: &str) -> Option<Figure<'_>> {
    let (caption, rest) = line.trim().strip_prefix("![")?.split_once("](")?;
    let (file, alt) = rest.strip_suffix("\")")?.split_once(" \"")?;
    Some(Figure { caption, file, alt })
}

/// A line split into its block mark (`## `, `- `, `1. `, `> ` or nothing) and its text.
pub fn split_mark(line: &str) -> (&str, &str) {
    let hashes = line.len() - line.trim_start_matches('#').len();
    let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let mark = if hashes > 0 && line[hashes..].starts_with(' ') {
        hashes + 1
    } else if digits > 0 && line[digits..].starts_with(". ") {
        digits + 2
    } else if line.starts_with("- ") || line.starts_with("> ") {
        2
    } else {
        0
    };
    line.split_at(mark)
}

/// The tags cited in a text, in order, repeats included. An error names the malformed citation.
pub fn citations(text: &str) -> Result<Vec<&str>, String> {
    let mut tags = Vec::new();
    for part in text.split("[@").skip(1) {
        let tag = part.split_once(']').map_or(part, |(tag, _)| tag);
        if tag.len() == part.len() || tag.is_empty() || !tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(format!(
                "malformed citation `[@{tag}`: use one `[@tag]` per source, with letters, digits and hyphens"
            ));
        }
        tags.push(tag);
    }
    Ok(tags)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_split_from_the_text() {
        for (line, mark, text) in [
            ("## A title", "## ", "A title"),
            ("12. Step", "12. ", "Step"),
            ("- Item", "- ", "Item"),
            ("> Note", "> ", "Note"),
            ("2026 was a year. Yes", "", "2026 was a year. Yes"),
            ("#hash", "", "#hash"),
        ] {
            assert_eq!(split_mark(line), (mark, text));
        }
    }

    #[test]
    fn citations_keep_their_order_and_reject_malformed_ones() {
        assert_eq!(citations("B [@b]. A [@a]. B [@b].").unwrap(), ["b", "a", "b"]);
        for bad in ["open [@a", "two [@a; @b]", "empty [@]"] {
            assert!(citations(bad).is_err(), "{bad}");
        }
    }
}
