//! The book ready to build: citations numbered, reference lists written.

use crate::{
    book::{Book, Chapter, Reference},
    i18n::{self, Catalog},
    missing, text,
};
use std::path::PathBuf;

/// The words the tool itself puts in the book.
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
}

/// The English of `Labels`.
pub const WORDS: [&str; 9] = [
    "Contents",
    "References",
    "Accessed",
    "Figure",
    "Illustration to come",
    "Previous",
    "Next",
    "Download",
    "Read like a book",
];

pub struct Edition {
    pub title: String,
    pub subtitle: String,
    pub credit: String,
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
            contents: "C".into(),
            references: "R".into(),
            accessed: "Seen".into(),
            figure: "F".into(),
            missing: "M".into(),
            previous: "P".into(),
            next: "N".into(),
            download: "D".into(),
            read_mode: "B".into(),
        };
        let text = number_citations("B [@b]. A [@a]. B [@b].", &[reference("a"), reference("b")], &labels).unwrap();
        assert!(text.starts_with("B [1]. A [2]. B [1].\n\n## R\n\n[1] Author b."), "{text}");
        assert!(text.contains("\n\n[2] Author a."), "{text}");
    }
}
