//! The book ready to build: citations numbered, reference lists written.

use crate::{
    book::{Book, Chapter, Reference},
    i18n::{self, Catalog},
    missing, text,
};
use std::path::PathBuf;

/// The words the tool itself puts in the book.
#[derive(Default)]
pub struct Labels {
    pub contents: String,
    pub references: String,
    pub accessed: String,
    pub figure: String,
    pub missing: String,
    pub previous: String,
    pub next: String,
    pub download: String,
    pub read_mode: String,
    pub about_edition: String,
    pub edition_for_wordcraft: String,
    pub license_notice: String,
    pub source_repository: String,
    pub colophon: String,
    pub colophon_body: String,
    pub how_to_read: String,
    pub how_to_read_overview: String,
    pub conventions: String,
    pub conventions_shortcuts: String,
    pub conventions_callouts: String,
    pub list_of_figures: String,
    pub back_blurb: String,
    pub inside_this_guide: String,
    pub back_highlight_1: String,
    pub back_highlight_2: String,
    pub back_highlight_3: String,
    pub back_highlight_4: String,
}

impl Labels {
    /// Bullet highlights featured on the book's back cover and web overview.
    pub fn back_highlights(&self) -> [&str; 4] {
        [
            &self.back_highlight_1,
            &self.back_highlight_2,
            &self.back_highlight_3,
            &self.back_highlight_4,
        ]
    }
}

/// The English of `Labels`.
pub const WORDS: [&str; 27] = [
    "Contents",
    "References",
    "Accessed",
    "Figure",
    "Illustration to come",
    "Previous",
    "Next",
    "Download",
    "Read like a book",
    "About This Edition",
    "Alpha Edition — written for WordCraft",
    "Book text is licensed under CC BY-SA 4.0. The xtask build tools are MIT-licensed. Craft documentation excerpts draw from the Craft Wiki (CC BY-SA 4.0).",
    "Source repository",
    "Colophon",
    "This book is written in Markdown and compiled directly into Word documents, PDFs, and web pages using WordCraft itself and the repository's xtask pipeline.",
    "How to Read This Book",
    "Each chapter maps to a tab or workflow area in WordCraft, moving from your first saved document on the Home tab to styling, collaboration, and document automation.",
    "Conventions",
    "Keyboard shortcuts show Windows and Linux keys first using Ctrl; on macOS, substitute Cmd for Ctrl unless noted otherwise.",
    "Tip and Warning boxes highlight helpful workflows and important precautions when working with alpha builds.",
    "List of Figures",
    "Write, format, review, and ship polished documents in WordCraft without guesswork. This hands-on guide walks through every ribbon tab, dialog, and keyboard shortcut—from clean typography and multi-column layouts to track changes, mail merge, equations, and scripting.",
    "Inside This Guide",
    "• Document essentials: templates, fonts, styles, themes, and page layout",
    "• Rich elements: tables, images, headers, citations, footnotes, and equations",
    "• Collaboration and review: comments, tracked changes, and document comparison",
    "• Power workflows: mail merge, content controls, accessibility, and automation",
];

pub struct Edition {
    pub title: String,
    pub subtitle: String,
    pub credit: String,
    pub wordcraft_version: String,
    /// The language tag, such as `en-US`.
    pub language: String,
    /// The language's own name for itself.
    pub language_name: String,
    /// The folder of a translation's catalogs and pages; none for English.
    pub locale: Option<String>,
    /// The name of the built files, without an extension.
    pub file_name: String,
    pub cover: Option<PathBuf>,
    pub labels: Labels,
    pub chapters: Vec<EditionChapter>,
}

impl Edition {
    /// Formatted edition tagline naming the pinned WordCraft release.
    pub fn edition_line(&self) -> String {
        format!("{} {}.", self.labels.edition_for_wordcraft, self.wordcraft_version)
    }

    /// Repository URL line formatted with the localized label.
    pub fn source_line(&self) -> String {
        format!("{}: https://github.com/batistalucasv/wordcraft-book", self.labels.source_repository)
    }
}

pub struct EditionChapter {
    pub name: String,
    pub folder: PathBuf,
    /// Markdown, with `[1]` for each citation and the reference list at the end.
    pub text: String,
}

impl Edition {
    pub fn english(book: &Book) -> Result<Edition, String> {
        Edition::new(book, None)
    }

    pub fn translated(book: &Book, locale: &str) -> Result<Edition, String> {
        Edition::new(book, Some(locale))
    }

    /// English first, then every translation in `book.toml`.
    pub fn all(book: &Book) -> Result<Vec<Edition>, String> {
        let mut editions = vec![Edition::english(book)?];
        for locale in &book.config.translations {
            editions.push(Edition::translated(book, locale)?);
        }
        Ok(editions)
    }

    fn new(book: &Book, locale: Option<&str>) -> Result<Edition, String> {
        let catalog = locale.map_or_else(|| Ok(Catalog::default()), |l| Catalog::load(&i18n::book_catalog(book, l)))?;
        let word = |english: &str| catalog.get(english).to_owned();
        let labels = Labels {
            contents: word("Contents"),
            references: word("References"),
            accessed: word("Accessed"),
            figure: word("Figure"),
            missing: word("Illustration to come"),
            previous: word("Previous"),
            next: word("Next"),
            download: word("Download"),
            read_mode: word("Read like a book"),
            about_edition: word("About This Edition"),
            edition_for_wordcraft: word("Alpha Edition — written for WordCraft"),
            license_notice: word("Book text is licensed under CC BY-SA 4.0. The xtask build tools are MIT-licensed. Craft documentation excerpts draw from the Craft Wiki (CC BY-SA 4.0)."),
            source_repository: word("Source repository"),
            colophon: word("Colophon"),
            colophon_body: word("This book is written in Markdown and compiled directly into Word documents, PDFs, and web pages using WordCraft itself and the repository's xtask pipeline."),
            how_to_read: word("How to Read This Book"),
            how_to_read_overview: word("Each chapter maps to a tab or workflow area in WordCraft, moving from your first saved document on the Home tab to styling, collaboration, and document automation."),
            conventions: word("Conventions"),
            conventions_shortcuts: word("Keyboard shortcuts show Windows and Linux keys first using Ctrl; on macOS, substitute Cmd for Ctrl unless noted otherwise."),
            conventions_callouts: word("Tip and Warning boxes highlight helpful workflows and important precautions when working with alpha builds."),
            list_of_figures: word("List of Figures"),
            back_blurb: word("Write, format, review, and ship polished documents in WordCraft without guesswork. This hands-on guide walks through every ribbon tab, dialog, and keyboard shortcut—from clean typography and multi-column layouts to track changes, mail merge, equations, and scripting."),
            inside_this_guide: word("Inside This Guide"),
            back_highlight_1: word("• Document essentials: templates, fonts, styles, themes, and page layout"),
            back_highlight_2: word("• Rich elements: tables, images, headers, citations, footnotes, and equations"),
            back_highlight_3: word("• Collaboration and review: comments, tracked changes, and document comparison"),
            back_highlight_4: word("• Power workflows: mail merge, content controls, accessibility, and automation"),
        };
        let mut chapters = Vec::new();
        for c in &book.chapters {
            let source = match locale.map(|l| i18n::chapter_catalog(c, l)).filter(|path| path.exists()) {
                Some(path) => Catalog::load(&path)?.translate(&c.text),
                None => c.text.clone(),
            };
            chapters.push(chapter(c, &source, &labels)?);
        }
        Ok(Edition {
            title: word(&book.config.title),
            subtitle: word(&book.config.subtitle),
            credit: word(&book.config.credit),
            wordcraft_version: book.config.wordcraft.version.clone(),
            language: catalog.id("language.tag").unwrap_or("en-US").to_owned(),
            language_name: catalog.id("language.name").unwrap_or("English").to_owned(),
            locale: locale.map(str::to_owned),
            file_name: locale.map_or_else(|| "wordcraft-book".to_owned(), |l| format!("wordcraft-book.{l}")),
            cover: book.cover.clone(),
            labels,
            chapters,
        })
    }
}

fn chapter(chapter: &Chapter, source: &str, labels: &Labels) -> Result<EditionChapter, String> {
    let text = number_citations(&missing::with_notices(source, &labels.missing), &chapter.references, labels)
        .map_err(|e| format!("chapters/{}: {e}", chapter.name))?;
    Ok(EditionChapter {
        name: chapter.name.clone(),
        folder: chapter.folder.clone(),
        text,
    })
}

/// Numbers the citations in the order they first appear and adds the list they point to.
fn number_citations(source: &str, references: &[Reference], labels: &Labels) -> Result<String, String> {
    let mut order: Vec<&str> = Vec::new();
    for tag in text::citations(source)? {
        if !order.contains(&tag) {
            order.push(tag);
        }
    }
    let mut numbered = source.trim_end().to_owned();
    if !order.is_empty() {
        numbered.push_str(&format!("\n\n## {}", labels.references));
    }
    for (i, tag) in order.iter().enumerate() {
        let n = i + 1;
        numbered = numbered.replace(&format!("[@{tag}]"), &format!("[{n}]"));
        let r = references
            .iter()
            .find(|r| r.tag == *tag)
            .ok_or_else(|| format!("`{tag}` is cited but not in references.toml"))?;
        let year = r.year.as_ref().map_or(String::new(), |y| format!(" {y}."));
        numbered.push_str(&format!(
            "\n\n[{n}] {}. *{}*.{year} [{url}]({url}). {} {}.",
            r.author,
            r.title,
            labels.accessed,
            r.accessed,
            url = r.url
        ));
    }
    numbered.push('\n');
    Ok(numbered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_keeps_its_first_number_and_the_list_follows_the_text() {
        let reference = |tag: &str| Reference {
            tag: tag.to_owned(),
            author: format!("Author {tag}"),
            title: "T".to_owned(),
            year: None,
            url: "https://example.org".to_owned(),
            accessed: "2026-12-19".to_owned(),
        };
        let labels = Labels {
            references: "R".into(),
            accessed: "Seen".into(),
            ..Labels::default()
        };
        let text = number_citations("B [@b]. A [@a]. B [@b].", &[reference("a"), reference("b")], &labels).unwrap();
        assert!(text.starts_with("B [1]. A [2]. B [1].\n\n## R\n\n[1] Author b."), "{text}");
        assert!(text.contains("\n\n[2] Author a."), "{text}");
    }
}
