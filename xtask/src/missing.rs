//! Illustrations the text already has a place for, but nobody has made yet.
//!
//! In `text.md`: `![caption](missing/file.png "what the picture must show")`. The book shows a notice there, and the
//! chapter's `missing-figures.md` lists them.

use crate::{
    book::{Book, Chapter},
    text::{self, Figure},
};
use std::{fs, path::PathBuf};

const FOLDER: &str = "missing/";

impl Figure<'_> {
    pub fn is_missing(&self) -> bool {
        self.file.starts_with(FOLDER)
    }
}

/// Replaces each missing illustration with a notice the reader sees.
pub fn with_notices(markdown: &str, label: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    for line in markdown.lines() {
        match text::figure(line).filter(Figure::is_missing) {
            Some(figure) => out.push_str(&format!("> **{label}:** {}", figure.caption)),
            None => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

fn file(chapter: &Chapter) -> PathBuf {
    chapter.folder.join("missing-figures.md")
}

/// What the chapter's `missing-figures.md` must say; nothing when no illustration is missing.
fn list(markdown: &str) -> Option<String> {
    let mut rows = String::new();
    let mut heading = "";
    for line in markdown.lines() {
        let (mark, body) = text::split_mark(line);
        if mark.starts_with('#') {
            heading = body;
        }
        if let Some(figure) = text::figure(line).filter(Figure::is_missing) {
            let name = &figure.file[FOLDER.len()..];
            rows.push_str(&format!("| `figures/{name}` | {heading} | {} | {} |\n", figure.caption, figure.alt));
        }
    }
    let head = "# Missing illustrations\n\nWritten by `cargo xtask figures --update`. To add one, save it in `figures/`, change `missing/` to `figures/` in `text.md`, replace what it must show with its alt text, add a row to `ATTRIBUTION.md` and run the command again.\n\n| File to add | Under the heading | Caption | What it must show |\n|---|---|---|---|\n";
    (!rows.is_empty()).then(|| format!("{head}{rows}"))
}

pub fn problems(chapter: &Chapter) -> Vec<String> {
    let mut problems = Vec::new();
    let mut names: Vec<&str> = chapter
        .text
        .lines()
        .filter_map(text::figure)
        .map(|f| f.file.trim_start_matches(FOLDER))
        .collect();
    names.retain(|n| !n.starts_with("figures/"));
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    if names.len() != count {
        problems.push("text.md: two missing illustrations have the same file name".to_owned());
    }
    if fs::read_to_string(file(chapter)).ok() != list(&chapter.text) {
        problems.push("missing-figures.md does not match the text: run `cargo xtask figures --update`".to_owned());
    }
    problems
}

pub fn update(book: &Book) -> Result<(), String> {
    for chapter in &book.chapters {
        let path = file(chapter);
        let result = match list(&chapter.text) {
            Some(text) => fs::write(&path, text),
            None if path.exists() => fs::remove_file(&path),
            None => Ok(()),
        };
        result.map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// One line per chapter: how many illustrations it has and how many it lacks.
pub fn progress(book: &Book) -> Vec<String> {
    let count = |c: &Chapter| {
        let (missing, made): (Vec<_>, Vec<_>) = c.text.lines().filter_map(text::figure).partition(Figure::is_missing);
        format!("{}: {} made, {} missing", c.name, made.len(), missing.len())
    };
    book.chapters.iter().map(count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# T\n\n## Bold\n\n![The button](missing/bold.png \"The Home tab\")\n\n![Made](figures/a.png \"alt\")\n";

    #[test]
    fn a_missing_illustration_is_listed_under_its_heading_and_announced_in_the_text() {
        let listed = list(TEXT).unwrap();
        assert!(
            listed.ends_with("|---|---|---|---|\n| `figures/bold.png` | Bold | The button | The Home tab |\n"),
            "{listed}"
        );
        assert_eq!(list(&TEXT.replace("missing/", "figures/")), None);
        let shown = with_notices(TEXT, "Illustration to come");
        assert!(
            shown.contains("\n> **Illustration to come:** The button\n") && shown.contains("figures/a.png"),
            "{shown}"
        );
    }
}
