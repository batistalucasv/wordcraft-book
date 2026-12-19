//! Translation catalogs, in the format of ArtCraft's craft-i18n: `context<TAB>English<TAB>translation`.
//!
//! The English text is the key, so a changed English line has no translation until someone writes one, and the book
//! shows it in English meanwhile. `#` starts an untranslated row, `#~` a row whose English left the book.

use crate::{
    book::{self, Book, Chapter},
    edition, text,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Default)]
pub struct Catalog {
    /// Translated rows, by English text.
    translated: BTreeMap<String, String>,
    untranslated: BTreeSet<String>,
    /// Rows no longer in the book, kept for reuse.
    retired: BTreeMap<String, String>,
    /// `@id` rows.
    ids: BTreeMap<String, String>,
    /// Standalone comment lines (excluding the generated header).
    comments: Vec<String>,
}

const HEADER: &str = "# context<TAB>English<TAB>translation. Delete a row's # once it is translated.";

impl Catalog {
    fn parse(source: &str) -> Result<Catalog, String> {
        let mut catalog = Catalog::default();
        for (i, line) in source.lines().enumerate() {
            let at = |what: &str| format!("line {}: {what}", i + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            let (context, english, translation) = match fields[..] {
                [context, english, translation] => (context, english, translation),
                // A comment, or an empty line.
                [only] if only.is_empty() || only.starts_with('#') => {
                    if only.starts_with('#') && only != HEADER {
                        catalog.comments.push(only.to_owned());
                    }
                    continue;
                }
                _ => return Err(at("a row is `context<TAB>English<TAB>translation`")),
            };
            if context != "@id"
                && (catalog.translated.contains_key(english) || catalog.untranslated.contains(english) || catalog.retired.contains_key(english))
            {
                return Err(at("this English text already has a row"));
            }
            let new = match context {
                "" if translation.is_empty() => return Err(at("an untranslated row starts with `#`")),
                "" => catalog.translated.insert(english.to_owned(), translation.to_owned()).is_none(),
                "#" => catalog.untranslated.insert(english.to_owned()),
                "#~" => catalog.retired.insert(english.to_owned(), translation.to_owned()).is_none(),
                "@id" => catalog.ids.insert(english.to_owned(), translation.to_owned()).is_none(),
                _ => return Err(at(&format!("unknown context `{context}`"))),
            };
            if !new {
                return Err(at("this English text already has a row"));
            }
        }
        Ok(catalog)
    }

    pub fn load(path: &Path) -> Result<Catalog, String> {
        Catalog::parse(&book::read(path)?).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The translation, or the English text when there is none yet.
    pub fn get<'a>(&'a self, english: &'a str) -> &'a str {
        self.translated.get(english).map_or(english, String::as_str)
    }

    pub fn id(&self, name: &str) -> Option<&str> {
        self.ids.get(name).map(String::as_str)
    }

    /// The chapter's text with every translated unit replaced.
    pub fn translate(&self, english: &str) -> String {
        text::map_units(english, |unit| self.get(unit).to_owned())
    }

    /// The catalog for the units the book has now: translations are kept, new text is untranslated, old text retired.
    fn updated(&self, units: &[String]) -> String {
        let mut rows = format!("{HEADER}\n");
        for comment in &self.comments {
            rows.push_str(&format!("{comment}\n"));
        }
        for (id, value) in &self.ids {
            rows.push_str(&format!("@id\t{id}\t{value}\n"));
        }
        for unit in units {
            match self.translated.get(unit).or_else(|| self.retired.get(unit)) {
                Some(translation) => rows.push_str(&format!("\t{unit}\t{translation}\n")),
                None => rows.push_str(&format!("#\t{unit}\t\n")),
            }
        }
        for (english, translation) in self.translated.iter().chain(&self.retired).filter(|(e, _)| !units.contains(e)) {
            rows.push_str(&format!("#~\t{english}\t{translation}\n"));
        }
        rows
    }

    fn problems(&self, units: &[String]) -> Vec<String> {
        let mut problems = Vec::new();
        let known = |u: &String| self.translated.contains_key(u) || self.untranslated.contains(u);
        let missing = units.iter().filter(|u| !known(u)).count();
        let stale = self.translated.keys().chain(&self.untranslated).filter(|u| !units.contains(u)).count();
        if missing + stale > 0 {
            problems.push(format!("{missing} new and {stale} old English text(s): run `cargo xtask i18n --update`"));
        }
        for (english, translation) in &self.translated {
            if anchors(english) != anchors(translation) {
                problems.push(format!("the translation must keep the same links and citations: {english}"));
            }
        }
        problems
    }
}

/// The link addresses and citations in a text, sorted: a translation may move them but not change them.
fn anchors(text: &str) -> Vec<&str> {
    let links = text.split("](").skip(1).filter_map(|t| t.split_once(')')).map(|(address, _)| address);
    let citations = text.split("[@").skip(1).map(|t| t.split_once(']').map_or(t, |(tag, _)| tag));
    let mut found: Vec<&str> = links.chain(citations).collect();
    found.sort_unstable();
    found
}

pub fn book_catalog(book: &Book, locale: &str) -> PathBuf {
    book.root.join("i18n").join(format!("{locale}.tsv"))
}

pub fn chapter_catalog(chapter: &Chapter, locale: &str) -> PathBuf {
    chapter.folder.join("i18n").join(format!("{locale}.tsv"))
}

fn book_words(book: &Book) -> Vec<String> {
    let config = &book.config;
    let pub_meta = &config.publication;
    [
        config.title.as_str(),
        &config.subtitle,
        &config.credit,
        &pub_meta.authors,
        &pub_meta.disclaimer,
        &pub_meta.subjects,
        &pub_meta.identifier,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .map(str::to_owned)
    .chain(edition::WORDS.into_iter().map(str::to_owned))
    .collect()
}

/// What is wrong with the catalogs of every language in `book.toml`.
pub fn problems(book: &Book) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let words = book_words(book);
    for locale in &book.config.translations {
        let path = book_catalog(book, locale);
        let catalog = Catalog::load(&path)?;
        for id in ["language.name", "language.tag"] {
            if catalog.id(id).is_none() {
                problems.push(format!("{}: no `@id` row for `{id}`", path.display()));
            }
        }
        for word in &words {
            if !catalog.translated.contains_key(word) && !catalog.untranslated.contains(word) {
                problems.push(format!("{}: no row for `{word}`", path.display()));
            }
        }
        for chapter in &book.chapters {
            let path = chapter_catalog(chapter, locale);
            let name = format!("chapters/{}/i18n/{locale}.tsv", chapter.name);
            if path.exists() {
                let found = Catalog::load(&path)?.problems(&text::units(&chapter.text));
                problems.extend(found.into_iter().map(|p| format!("{name}: {p}")));
            } else {
                problems.push(format!("{name}: missing, so run `cargo xtask i18n --update`"));
            }
        }
    }
    Ok(problems)
}

pub fn update(book: &Book) -> Result<(), String> {
    let words = book_words(book);
    for locale in &book.config.translations {
        let book_path = book_catalog(book, locale);
        let book_cat = if book_path.exists() {
            Catalog::load(&book_path)?
        } else {
            Catalog::default()
        };
        if let Some(parent) = book_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(&book_path, book_cat.updated(&words)).map_err(|e| format!("{}: {e}", book_path.display()))?;
        for chapter in &book.chapters {
            let path = chapter_catalog(chapter, locale);
            let catalog = if path.exists() { Catalog::load(&path)? } else { Catalog::default() };
            let folder = chapter.folder.join("i18n");
            fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
            fs::write(&path, catalog.updated(&text::units(&chapter.text))).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// One line per language and chapter: how much is translated.
pub fn progress(book: &Book) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for locale in &book.config.translations {
        for chapter in &book.chapters {
            let path = chapter_catalog(chapter, locale);
            let catalog = if path.exists() { Catalog::load(&path)? } else { Catalog::default() };
            let units = text::units(&chapter.text);
            let done = units.iter().filter(|u| catalog.translated.contains_key(*u)).count();
            lines.push(format!("{locale}: {}: {done} of {} translated", chapter.name, units.len()));
        }
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGLISH: &str = "# Title\n\nSee [it](https://x.y) [@a].\n\n- Item\n\n| A | 1 |\n|---|---|\n\n![Cap](figures/a.png \"Alt\")\n";

    fn translated() -> Catalog {
        Catalog::parse("\tTitle\tTítulo\n\tSee [it](https://x.y) [@a].\tVeja [isto](https://x.y) [@a].\n\tAlt\tTexto\n#\tItem\t\n").unwrap()
    }

    #[test]
    fn translation_keeps_the_structure_and_shows_english_where_it_has_nothing() {
        let expected = "# Título\n\nVeja [isto](https://x.y) [@a].\n\n- Item\n\n| A | 1 |\n|---|---|\n\n![Cap](figures/a.png \"Texto\")\n";
        assert_eq!(translated().translate(ENGLISH), expected);
    }

    #[test]
    fn update_keeps_translations_and_retires_old_text_until_it_returns() {
        let changed = ENGLISH.replace("# Title", "# New title");
        let updated = translated().updated(&text::units(&changed));
        assert!(
            updated.contains("#\tNew title\t\n") && updated.contains("#~\tTitle\tTítulo\n"),
            "{updated}"
        );
        let catalog = Catalog::parse(&updated).unwrap();
        assert!(catalog.problems(&text::units(&changed)).is_empty());
        let back = Catalog::parse(&catalog.updated(&text::units(ENGLISH))).unwrap();
        assert_eq!(back.get("Title"), "Título");
    }

    #[test]
    fn stale_catalogs_and_changed_anchors_are_problems() {
        let units = text::units(ENGLISH);
        let catalog = Catalog::parse(&translated().updated(&units)).unwrap();
        assert!(catalog.problems(&units).is_empty());
        assert_eq!(catalog.problems(&units[1..]).len(), 1);
        for wrong in [
            "Veja [isto](https://x.z) [@a].",
            "Veja [isto](https://x.y).",
            "Veja [isto](https://x.y) [@b].",
        ] {
            let mut bad = Catalog::parse(&catalog.updated(&units)).unwrap();
            bad.translated.insert("See [it](https://x.y) [@a].".to_owned(), wrong.to_owned());
            assert_eq!(bad.problems(&units).len(), 1, "{wrong}");
        }
        for malformed in [
            "\tA\t\n",
            "\tA\tB\n\tA\tC\n",
            "\tA\tB\n#\tA\t\n",
            "\tA\tB\n#~\tA\tC\n",
            "\tA\n",
            "menu\tA\tB\n",
        ] {
            assert!(Catalog::parse(malformed).is_err(), "{malformed}");
        }
    }

    #[test]
    fn update_preserves_ids_and_comments() {
        let raw = "# note\n@id\tlanguage.tag\tpt-BR\n\tTitle\tTítulo\n";
        let updated = Catalog::parse(raw).unwrap().updated(&["Title".to_owned()]);
        assert!(
            updated.contains("# note\n") && updated.contains("@id\tlanguage.tag\tpt-BR\n"),
            "{updated}"
        );
    }
}
