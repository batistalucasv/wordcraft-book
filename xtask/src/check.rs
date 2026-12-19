//! Defects that show in the sources, before the book is built.

use crate::{
    book::{self, Book, Chapter},
    i18n, missing, text,
};
use std::collections::BTreeSet;

/// Every defect in the book, one line each.
pub fn book(book: &Book) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let listed: BTreeSet<_> = book.config.chapters.iter().collect();
    if listed.len() != book.config.chapters.len() {
        problems.push("book.toml: a chapter is listed twice".to_owned());
    }
    for name in book::names_in(&book.root.join("chapters"))? {
        if !listed.contains(&name) {
            problems.push(format!("chapters/{name}: not listed in book.toml"));
        }
    }
    let attribution = book::read(&book.root.join("ATTRIBUTION.md"))?;
    if book.cover.is_some() && !attribution.contains("`assets/cover.png`") {
        problems.push("assets/cover.png: no row in ATTRIBUTION.md".to_owned());
    }
    for chapter in &book.chapters {
        let mut found = lines(&chapter.text, &chapter.config.title, &book.config.banned_terms);
        found.extend(references(chapter));
        found.extend(figures(chapter, &book.config.translations, &attribution)?);
        found.extend(missing::problems(chapter));
        problems.extend(found.into_iter().map(|p| format!("chapters/{}: {p}", chapter.name)));
    }
    problems.extend(i18n::problems(book)?);
    Ok(problems)
}

fn lines(source: &str, title: &str, banned: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    if source.lines().next() != Some(&format!("# {title}")) {
        problems.push(format!("text.md:1: the first line must be `# {title}`, the title in chapter.toml"));
    }
    let mut topics = BTreeSet::new();
    let mut previous_is_paragraph = false;
    for (i, line) in source.lines().enumerate() {
        let mut problem = |what: &str| problems.push(format!("text.md:{}: {what}", i + 1));
        let (mark, body) = text::split_mark(line);
        if i > 0 && mark == "# " {
            problem("only the chapter title uses `# `");
        }
        if mark == "## " && !topics.insert(body) {
            problem("this topic heading is already used in the chapter");
        }
        if line.contains("![") && text::figure(line).is_none_or(|f| f.alt.trim().is_empty() || f.caption.trim().is_empty()) {
            problem("a figure is a line of its own: `![caption](figures/file.png \"alt text\")`, or `missing/` and what it must show");
        }
        if line.starts_with([' ', '\t']) || line.starts_with("* ") || line.starts_with("```") || line.contains("[^") || line.contains("](/") {
            problem("WordCraft's import does not carry nested or `*` lists, code blocks, footnotes or relative links");
        }
        if ["TODO", "FIXME", "TBD", "MARKER-", "Lorem ipsum"].iter().any(|m| line.contains(m)) {
            problem("placeholder text");
        }
        if let Some(term) = banned.iter().find(|t| line.contains(t.as_str())) {
            problem(&format!("`{term}` is another company's name for a feature (AGENTS.md, rule 22)"));
        }
        let is_paragraph = !line.is_empty() && mark.is_empty() && !line.starts_with(['|', '!']);
        if is_paragraph && previous_is_paragraph {
            problem("a paragraph is one line, with an empty line after it");
        }
        previous_is_paragraph = is_paragraph;
    }
    problems
}

fn references(chapter: &Chapter) -> Vec<String> {
    let mut problems = Vec::new();
    let cited: BTreeSet<_> = match text::citations(&chapter.text) {
        Ok(tags) => tags.into_iter().collect(),
        Err(e) => return vec![format!("text.md: {e}")],
    };
    let mut listed = BTreeSet::new();
    for r in &chapter.references {
        if !listed.insert(r.tag.as_str()) {
            problems.push(format!("references.toml: `{}` is listed twice", r.tag));
        }
        if !r.url.starts_with("https://") {
            problems.push(format!("references.toml: `{}` needs an https address", r.tag));
        }
        if [&r.author, &r.title, &r.accessed].iter().any(|field| field.trim().is_empty()) || r.year.as_deref() == Some("") {
            problems.push(format!("references.toml: `{}` has an empty field", r.tag));
        }
    }
    problems.extend(
        cited
            .difference(&listed)
            .map(|tag| format!("text.md: `{tag}` is cited but not in references.toml")),
    );
    problems.extend(listed.difference(&cited).map(|tag| format!("references.toml: `{tag}` is never cited")));
    problems
}

fn figures(chapter: &Chapter, translations: &[String], attribution: &str) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let used: BTreeSet<String> = chapter
        .text
        .lines()
        .filter_map(text::figure)
        .filter(|f| !f.is_missing())
        .map(|f| f.file.to_owned())
        .collect();
    let figures_dir = chapter.folder.join("figures");
    let mut on_disk = BTreeSet::new();
    for name in book::names_in(&figures_dir)? {
        let path = figures_dir.join(&name);
        if path.is_dir() {
            if !translations.contains(&name) {
                problems.push(format!("figures/{name}: unexpected folder in figures/"));
            }
            let locale_dir = path;
            for loc_name in book::names_in(&locale_dir)? {
                let loc_rel = format!("figures/{name}/{loc_name}");
                let base_rel = format!("figures/{loc_name}");
                if !used.contains(&base_rel) {
                    problems.push(format!("{loc_rel}: not used in the text"));
                } else {
                    if ![".png", ".jpg", ".jpeg"].iter().any(|e| loc_rel.ends_with(e)) {
                        problems.push(format!("{loc_rel}: figures are PNG or JPEG"));
                    }
                    if !attribution.contains(&format!("`chapters/{}/{loc_rel}`", chapter.name)) {
                        problems.push(format!("{loc_rel}: no row in ATTRIBUTION.md"));
                    }
                }
            }
        } else {
            on_disk.insert(format!("figures/{name}"));
        }
    }
    problems.extend(used.difference(&on_disk).map(|f| format!("{f}: used in the text but missing")));
    problems.extend(on_disk.difference(&used).map(|f| format!("{f}: not used in the text")));
    for file in &used {
        if ![".png", ".jpg", ".jpeg"].iter().any(|e| file.ends_with(e)) {
            problems.push(format!("{file}: figures are PNG or JPEG"));
        }
        if !attribution.contains(&format!("`chapters/{}/{file}`", chapter.name)) {
            problems.push(format!("{file}: no row in ATTRIBUTION.md"));
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{ChapterConfig, Reference};

    fn chapter(text: &str, tags: &[&str]) -> Chapter {
        let reference = |tag: &&str| Reference {
            tag: (*tag).to_owned(),
            author: "A".to_owned(),
            title: "T".to_owned(),
            year: None,
            url: "https://example.org".to_owned(),
            accessed: "2026-12-19".to_owned(),
        };
        Chapter {
            name: "01-x".to_owned(),
            folder: "no-such-folder".into(),
            config: ChapterConfig {
                title: "T".to_owned(),
                commands: Vec::new(),
            },
            text: text.to_owned(),
            references: tags.iter().map(reference).collect(),
        }
    }

    #[test]
    fn each_defect_in_the_text_is_reported_once() {
        let good = "# T\n\nOne [@a].\n\n1. Step\n2. Step\n\n| A |\n|---|\n\n![C](figures/a.png \"alt\")\n";
        assert_eq!(lines(good, "T", &["Brand".to_owned()]), Vec::<String>::new());
        for bad in [
            "# Other",
            "# T\n\n# Second title",
            "# T\n\n## Same\n\n## Same",
            "# T\n\nOne\nTwo",
            "# T\n\n![C](figures/a.png)",
            "# T\n\n![C](figures/a.png \"\")",
            "# T\n\n- Item\n  - Nested",
            "# T\n\nNote[^1]",
            "# T\n\nTODO",
            "# T\n\nUse Brand here",
        ] {
            assert_eq!(lines(bad, "T", &["Brand".to_owned()]).len(), 1, "{bad}");
        }
    }

    #[test]
    fn citations_and_references_must_match_both_ways() {
        assert!(references(&chapter("[@a] [@b] [@a]", &["a", "b"])).is_empty());
        for bad in [
            chapter("[@a] [@b]", &["a"]),
            chapter("[@a]", &["a", "b"]),
            chapter("[@a]", &["a", "a"]),
            chapter("[@a", &[]),
        ] {
            assert_eq!(references(&bad).len(), 1, "{}", bad.text);
        }
    }

    #[test]
    fn a_figure_needs_its_file_and_its_attribution() {
        let c = chapter("![C](figures/a.png \"alt\")", &[]);
        assert_eq!(figures(&c, &[], "| `chapters/01-x/figures/a.png` |").unwrap().len(), 1);
        assert_eq!(figures(&c, &[], "").unwrap().len(), 2);
    }

    #[test]
    fn localized_figure_resolution_and_validation() {
        let dir = std::env::temp_dir().join(format!("wordcraft-book-locfig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ch_dir = dir.join("01-x");
        std::fs::create_dir_all(ch_dir.join("figures/pt-br")).unwrap();
        std::fs::write(ch_dir.join("figures/a.png"), b"en").unwrap();
        std::fs::write(ch_dir.join("figures/pt-br/a.png"), b"pt").unwrap();

        let mut c = chapter("![C](figures/a.png \"alt\")", &[]);
        c.folder = ch_dir.clone();

        // Missing attribution for localized file fails check; adding both passes.
        let errs = figures(&c, &["pt-br".to_owned()], "| `chapters/01-x/figures/a.png` |").unwrap();
        assert_eq!(errs, ["figures/pt-br/a.png: no row in ATTRIBUTION.md"]);
        assert!(figures(
            &c,
            &["pt-br".to_owned()],
            "| `chapters/01-x/figures/a.png` | `chapters/01-x/figures/pt-br/a.png` |"
        )
        .unwrap()
        .is_empty());

        // book::figure_path picks pt-br when present and falls back otherwise.
        assert_eq!(
            book::figure_path(&ch_dir, Some("pt-br"), "figures/a.png"),
            ch_dir.join("figures/pt-br/a.png")
        );
        assert_eq!(book::figure_path(&ch_dir, Some("es"), "figures/a.png"), ch_dir.join("figures/a.png"));
        assert_eq!(book::figure_path(&ch_dir, None, "figures/a.png"), ch_dir.join("figures/a.png"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cover_artwork_requires_attribution() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let mut b = Book::load(&fixture).unwrap();
        b.cover = Some(fixture.join("cover.png"));
        let problems = book(&b).unwrap();
        assert!(problems.iter().any(|p| p == "assets/cover.png: no row in ATTRIBUTION.md"), "{problems:?}");
    }
}
