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

/// The row of dashes under a table's header.
pub fn is_table_rule(line: &str) -> bool {
    line.starts_with('|') && line.contains('-') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// A table row's cells.
pub fn cells(line: &str) -> Vec<&str> {
    line.trim().trim_matches('|').split('|').map(str::trim).collect()
}

/// What the reader sees of a line or cell: no emphasis marks and no link addresses.
pub fn visible(text: &str) -> String {
    let mut seen = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let (before, link) = rest.split_at(open);
        seen.push_str(before);
        let parts = link[1..].split_once("](").filter(|(label, _)| !label.contains(']'));
        if let Some((label, (_, after))) = parts.and_then(|(label, tail)| Some((label, tail.split_once(')')?))) {
            seen.push_str(label);
            rest = after;
        } else {
            seen.push('[');
            rest = &link[1..];
        }
    }
    seen.push_str(rest);
    one_spaced(&seen.replace(['*', '`'], ""))
}

/// Rewrites each unit of translatable text and keeps everything around it. A unit is a line's text without its block
/// mark, a table cell, or a figure's caption or alt text.
pub fn map_units(markdown: &str, mut change: impl FnMut(&str) -> String) -> String {
    let mut out = String::with_capacity(markdown.len());
    for line in markdown.lines() {
        if line.is_empty() || is_table_rule(line) {
            out.push_str(line);
        } else if line.starts_with('|') {
            let row: Vec<String> = cells(line)
                .into_iter()
                .map(|c| if c.is_empty() { String::new() } else { change(c) })
                .collect();
            out.push_str(&format!("| {} |", row.join(" | ")));
        } else if let Some(figure @ Figure { caption, file, alt }) = figure(line) {
            // A missing illustration's alt text is an instruction to whoever makes it, not text for the reader.
            let alt = if figure.is_missing() { alt.to_owned() } else { change(alt) };
            out.push_str(&format!("![{}]({file} \"{alt}\")", change(caption)));
        } else {
            let (mark, body) = split_mark(line);
            out.push_str(mark);
            out.push_str(&change(body));
        }
        out.push('\n');
    }
    out
}

/// The units of a text, in order, each once.
pub fn units(markdown: &str) -> Vec<String> {
    let mut units: Vec<String> = Vec::new();
    map_units(markdown, |unit| {
        if !units.iter().any(|u| u == unit) {
            units.push(unit.to_owned());
        }
        String::new()
    });
    units
}

pub fn one_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every piece of text a reader must find in the built book, in order.
pub fn visible_pieces(markdown: &str) -> Vec<String> {
    let mut pieces = Vec::new();
    for line in markdown.lines().filter(|l| !l.is_empty() && !is_table_rule(l)) {
        if line.starts_with('|') {
            pieces.extend(cells(line).into_iter().map(visible));
        } else if let Some(figure) = figure(line) {
            pieces.push(visible(figure.caption));
        } else {
            pieces.push(visible(split_mark(line).1));
        }
    }
    pieces.retain(|p| !p.is_empty());
    pieces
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

    #[test]
    fn visible_text_drops_marks_and_addresses_only() {
        assert_eq!(visible("See **the** [site](https://x.y/z) [1], `a` [b] c."), "See the site [1], a [b] c.");
        assert_eq!(
            visible_pieces("# T\n\n| A | [B](https://b) |\n|---|---|\n| 1 |  |\n\n![C](figures/c.png \"alt\")"),
            ["T", "A", "B", "1", "C"]
        );
    }
}
