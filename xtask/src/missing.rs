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
            let cell = |s: &str| s.replace('|', "\\|");
            rows.push_str(&format!(
                "| `figures/{name}` | {} | {} | {} |\n",
                cell(heading),
                cell(figure.caption),
                cell(figure.alt)
            ));
        }
    }
    let head = "# Missing illustrations\n\nWritten by `cargo xtask figures --update`. To add one, save it in `figures/`, change `missing/` to `figures/` in `text.md`, replace what it must show with its alt text, add a row to `ATTRIBUTION.md` and run the command again.\n\n| File to add | Under the heading | Caption | What it must show |\n|---|---|---|---|\n";
    (!rows.is_empty()).then(|| format!("{head}{rows}"))
}

pub fn problems(chapter: &Chapter) -> Vec<String> {
    let mut problems = Vec::new();
    let figures: Vec<_> = chapter.text.lines().filter_map(text::figure).collect();
    let mut missing_names: Vec<&str> = Vec::new();
    let mut made_names: Vec<&str> = Vec::new();
    for figure in &figures {
        if let Some(name) = figure.file.strip_prefix(FOLDER) {
            if ![".png", ".jpg", ".jpeg"].iter().any(|e| name.ends_with(e)) {
                problems.push(format!("{}: figures are PNG or JPEG", figure.file));
            }
            missing_names.push(name);
        } else if let Some(name) = figure.file.strip_prefix("figures/") {
            made_names.push(name);
        }
    }
    let count = missing_names.len();
    missing_names.sort_unstable();
    missing_names.dedup();
    if missing_names.len() != count {
        problems.push("text.md: two missing illustrations have the same file name".to_owned());
    }
    for name in &missing_names {
        if made_names.contains(name) || chapter.folder.join("figures").join(name).exists() {
            problems.push(format!("missing/{name}: a figure with this name already exists in figures/"));
        }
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

/// Placeholders (`missing/`) are forbidden in release builds and CI.
pub fn release_problems(book: &Book) -> Vec<String> {
    let mut problems = Vec::new();
    for chapter in &book.chapters {
        for figure in chapter.text.lines().filter_map(text::figure).filter(|f| f.is_missing()) {
            problems.push(format!(
                "chapters/{}: {}: \"Illustration to come\" placeholders are forbidden in release builds (capture the figure or remove the placeholder, or pass --preview)",
                chapter.name, figure.file
            ));
        }
    }
    problems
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

    #[test]
    fn missing_figures_reject_collisions_bad_extensions_and_escape_pipes() {
        let mut chapter = Chapter {
            name: "01-x".to_owned(),
            folder: "no-such-folder".into(),
            config: crate::book::ChapterConfig {
                title: "T".to_owned(),
                commands: Vec::new(),
            },
            text: "# T\n\n![A](figures/bold.png \"alt\")\n\n![B](missing/bold.png \"show\")\n\n![C](missing/diagram.gif \"show\")\n".to_owned(),
            references: Vec::new(),
        };
        let found = problems(&chapter);
        assert!(found.iter().any(|p| p.contains("already exists in figures/")), "{found:?}");
        assert!(found.iter().any(|p| p.contains("figures are PNG or JPEG")), "{found:?}");

        chapter.text = "# T\n\n![Save As](missing/save.png \"The File | Save As menu\")\n".to_owned();
        let listed = list(&chapter.text).unwrap();
        assert!(
            listed.contains("| `figures/save.png` | T | Save As | The File \\| Save As menu |"),
            "{listed}"
        );
    }

    #[test]
    fn release_policy_forbids_missing_figures() {
        let book = Book {
            root: PathBuf::new(),
            config: crate::book::Config {
                title: "T".to_owned(),
                subtitle: "S".to_owned(),
                credit: "C".to_owned(),
                banned_terms: Vec::new(),
                translations: Vec::new(),
                chapters: Vec::new(),
                wordcraft: crate::book::WordCraft {
                    version: "0.21.0".to_owned(),
                },
                publication: crate::book::Publication::default(),
            },
            cover: None,
            chapters: vec![Chapter {
                name: "01-x".to_owned(),
                folder: PathBuf::new(),
                config: crate::book::ChapterConfig {
                    title: "T".to_owned(),
                    commands: Vec::new(),
                },
                text: "# T\n\n![Cap](missing/a.png \"alt\")\n".to_owned(),
                references: Vec::new(),
            }],
        };
        let errs = release_problems(&book);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].contains("missing/a.png"), "{errs:?}");

        let clean = Book {
            chapters: vec![Chapter {
                text: "# T\n\n![Cap](figures/a.png \"alt\")\n".to_owned(),
                ..book.chapters[0].clone()
            }],
            ..book
        };
        assert!(release_problems(&clean).is_empty());
    }
}
