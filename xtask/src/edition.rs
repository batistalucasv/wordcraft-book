//! The book ready to build: citations numbered, reference lists written.

use crate::{
    book::{Book, Chapter, Publication, Reference},
    i18n::{self, Catalog},
    missing, text,
};
use std::path::PathBuf;

/// The words the tool itself puts in the book.
#[derive(Default)]
pub struct Labels {
    pub contents: String,
    pub references: String,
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
    pub conventions_examples: String,
    pub callout_note_example: String,
    pub callout_tip_example: String,
    pub callout_warning_example: String,
    pub list_of_figures: String,
    pub back_blurb: String,
    pub inside_this_guide: String,
    pub back_highlight_1: String,
    pub back_highlight_2: String,
    pub back_highlight_3: String,
    pub back_highlight_4: String,
    pub authorship_heading: String,
    pub organizer_label: String,
    pub authors_label: String,
    pub year_label: String,
    pub edition_label: String,
    pub languages_label: String,
    pub subjects_label: String,
    pub identifier_label: String,
    pub cataloging_heading: String,
    pub project_links_heading: String,
    pub book_site_label: String,
    pub wordcraft_repo_label: String,
    pub artcraft_label: String,
    pub artcraft_org_label: String,
    pub trademark_notice: String,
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
pub const WORDS: [&str; 45] = [
    "Contents",
    "References",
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
    "Menu paths like **File** > **Options** > **Advanced** show the tab, group or dialog, and command or setting in order, while inline pills such as `Ctrl+S`, `⌘S`, `wordcraft-cli`, and `Normal.dotx` mark keys, commands, and file names.",
    "**Note:** Extra context, platform differences, or file-format behavior you should know before using a feature.",
    "**Tip:** A faster workflow, keyboard shortcut, or practical habit that saves time during everyday editing.",
    "**Warning:** Alpha limitations, actions that overwrite files or clear undo history, or settings that need extra care.",
    "List of Figures",
    "Write, format, review, and ship polished documents in WordCraft without guesswork. This hands-on guide walks through every ribbon tab, dialog, and keyboard shortcut—from clean typography and multi-column layouts to track changes, mail merge, equations, and scripting.",
    "Inside This Guide",
    "• Document essentials: templates, fonts, styles, themes, and page layout",
    "• Rich elements: tables, images, headers, citations, footnotes, and equations",
    "• Collaboration and review: comments, tracked changes, and document comparison",
    "• Power workflows: mail merge, content controls, accessibility, and automation",
    "Authorship and Publishing",
    "Organization and edition",
    "Authors",
    "Year",
    "Edition",
    "Languages",
    "Subjects",
    "ISBN / Identifier",
    "Cataloging-in-Publication (Template)",
    "Project and Ecosystem Links",
    "Online book edition",
    "WordCraft repository",
    "ArtCraft & Craft Wiki",
    "ArtCraft organization",
    "ArtCraft, WordCraft, and the names, logos, and icons of the Craft Apps are trademarks of ArtCraft.",
];

pub struct Edition {
    pub title: String,
    pub subtitle: String,
    pub credit: String,
    pub wordcraft_version: String,
    pub publication: Publication,
    pub all_languages: String,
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

    /// Formatted edition tagline including the publication year when present.
    pub fn edition_with_year(&self) -> String {
        if self.publication.year.is_empty() {
            self.edition_line()
        } else {
            format!("{} ({})", self.edition_line().trim_end_matches('.'), self.publication.year)
        }
    }

    /// Cover footer combining edition, year, organizer/authors, and license credit.
    pub fn cover_footer(&self) -> String {
        let mut meta = vec![self.edition_with_year()];
        if !self.publication.organizer.is_empty() {
            meta.push(format!("{}: {}", self.labels.organizer_label, self.publication.organizer));
        }
        let mut lines = vec![meta.join(" · ")];
        if !self.publication.authors.is_empty() {
            lines.push(format!("{}: {}", self.labels.authors_label, self.publication.authors));
        }
        lines.push(self.credit.clone());
        lines.join("\n")
    }

    /// Metadata lines for the back cover, matching the cover's author/edition/year decision.
    pub fn back_meta_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if !self.publication.organizer.is_empty() {
            lines.push(format!("{}: {}", self.labels.organizer_label, self.publication.organizer));
        }
        if !self.publication.authors.is_empty() {
            lines.push(format!("{}: {}", self.labels.authors_label, self.publication.authors));
        }
        lines.push(self.edition_with_year());
        for (label, url) in self.link_entries() {
            lines.push(format!("{label}: {url}"));
        }
        lines.push(self.credit.clone());
        lines
    }

    /// Key-value bibliographic rows for authorship and publishing blocks.
    pub fn authorship_rows(&self) -> Vec<(String, String)> {
        let edition_value = self.edition_with_year();
        [
            (&self.labels.organizer_label, self.publication.organizer.as_str()),
            (&self.labels.authors_label, self.publication.authors.as_str()),
            (&self.labels.year_label, self.publication.year.as_str()),
            (&self.labels.edition_label, edition_value.as_str()),
            (&self.labels.languages_label, self.all_languages.as_str()),
            (&self.labels.identifier_label, self.publication.identifier.as_str()),
        ]
        .into_iter()
        .filter(|(_, val)| !val.is_empty())
        .map(|(k, v)| (k.clone(), v.to_owned()))
        .collect()
    }

    /// Non-empty external links for project and ecosystem navigation.
    pub fn link_entries(&self) -> Vec<(&str, &str)> {
        [
            (self.labels.source_repository.as_str(), self.publication.book_repo.as_str()),
            (self.labels.book_site_label.as_str(), self.publication.book_site.as_str()),
            (self.labels.wordcraft_repo_label.as_str(), self.publication.wordcraft_repo.as_str()),
            (self.labels.artcraft_label.as_str(), self.publication.artcraft_site.as_str()),
            (self.labels.artcraft_org_label.as_str(), self.publication.artcraft_org.as_str()),
        ]
        .into_iter()
        .filter(|(_, url)| !url.is_empty())
        .collect()
    }

    /// Library-style Cataloging-in-Publication (CIP) template card text.
    pub fn cataloging_card(&self) -> String {
        let mut lines = vec![format!(
            "{}: {} / {}: {}; {}: {}. — {} ({}). — {}.",
            self.title,
            self.subtitle,
            self.labels.organizer_label.to_lowercase(),
            self.publication.organizer,
            self.labels.authors_label.to_lowercase(),
            self.publication.authors,
            self.labels.edition_for_wordcraft,
            self.wordcraft_version,
            self.publication.year,
        )];
        if !self.all_languages.is_empty() {
            lines.push(format!("{}: {}.", self.labels.languages_label, self.all_languages));
        }
        if !self.publication.identifier.is_empty() {
            lines.push(format!("{}: {}.", self.labels.identifier_label, self.publication.identifier));
        }
        if !self.publication.subjects.is_empty() {
            lines.push(format!("{}: {}", self.labels.subjects_label, self.publication.subjects));
        }
        lines.join("\n")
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
            conventions_examples: word("Menu paths like **File** > **Options** > **Advanced** show the tab, group or dialog, and command or setting in order, while inline pills such as `Ctrl+S`, `⌘S`, `wordcraft-cli`, and `Normal.dotx` mark keys, commands, and file names."),
            callout_note_example: word("**Note:** Extra context, platform differences, or file-format behavior you should know before using a feature."),
            callout_tip_example: word("**Tip:** A faster workflow, keyboard shortcut, or practical habit that saves time during everyday editing."),
            callout_warning_example: word("**Warning:** Alpha limitations, actions that overwrite files or clear undo history, or settings that need extra care."),
            list_of_figures: word("List of Figures"),
            back_blurb: word("Write, format, review, and ship polished documents in WordCraft without guesswork. This hands-on guide walks through every ribbon tab, dialog, and keyboard shortcut—from clean typography and multi-column layouts to track changes, mail merge, equations, and scripting."),
            inside_this_guide: word("Inside This Guide"),
            back_highlight_1: word("• Document essentials: templates, fonts, styles, themes, and page layout"),
            back_highlight_2: word("• Rich elements: tables, images, headers, citations, footnotes, and equations"),
            back_highlight_3: word("• Collaboration and review: comments, tracked changes, and document comparison"),
            back_highlight_4: word("• Power workflows: mail merge, content controls, accessibility, and automation"),
            authorship_heading: word("Authorship and Publishing"),
            organizer_label: word("Organization and edition"),
            authors_label: word("Authors"),
            year_label: word("Year"),
            edition_label: word("Edition"),
            languages_label: word("Languages"),
            subjects_label: word("Subjects"),
            identifier_label: word("ISBN / Identifier"),
            cataloging_heading: word("Cataloging-in-Publication (Template)"),
            project_links_heading: word("Project and Ecosystem Links"),
            book_site_label: word("Online book edition"),
            wordcraft_repo_label: word("WordCraft repository"),
            artcraft_label: word("ArtCraft & Craft Wiki"),
            artcraft_org_label: word("ArtCraft organization"),
            trademark_notice: word("ArtCraft, WordCraft, and the names, logos, and icons of the Craft Apps are trademarks of ArtCraft."),
        };
        let translate_field = |value: &str| {
            if value.is_empty() {
                String::new()
            } else {
                word(value)
            }
        };
        let mut publication = book.config.publication.clone();
        publication.authors = translate_field(&publication.authors);
        publication.disclaimer = translate_field(&publication.disclaimer);
        publication.subjects = translate_field(&publication.subjects);
        publication.identifier = translate_field(&publication.identifier);

        let mut language_names = vec!["English".to_owned()];
        for l in &book.config.translations {
            let cat = Catalog::load(&i18n::book_catalog(book, l))?;
            if let Some(name) = cat.id("language.name") {
                language_names.push(name.to_owned());
            }
        }
        let all_languages = language_names.join(", ");

        let mut chapters = Vec::new();
        for c in &book.chapters {
            let source = match locale.map(|l| i18n::chapter_catalog(c, l)).filter(|path| path.exists()) {
                Some(path) => {
                    let translated = Catalog::load(&path)?.translate(&c.text);
                    if c.name == "15-appendices" {
                        sort_localized_glossary(&translated)
                    } else {
                        translated
                    }
                }
                None => c.text.clone(),
            };
            chapters.push(chapter(c, &source, &labels)?);
        }
        Ok(Edition {
            title: word(&book.config.title),
            subtitle: word(&book.config.subtitle),
            credit: word(&book.config.credit),
            wordcraft_version: book.config.wordcraft.version.clone(),
            publication,
            all_languages,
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

/// Shortens a reference URL for display while keeping the full link target intact.
fn short_url(url: &str) -> String {
    let bare = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(url);
    let bare = bare.trim_end_matches('/');
    for marker in ["/blob/", "/tree/"] {
        if let Some((repo, rest)) = bare.split_once(marker) {
            if let Some((sha, path)) = rest.split_once('/') {
                if sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return format!("{repo} ({path})").replace(']', "%5D");
                }
            }
        }
    }
    bare.replace(']', "%5D")
}

fn glossary_sort_key(row: &str) -> String {
    let cell = text::cells(row).into_iter().next().unwrap_or_default();
    let visible = text::visible(cell);
    let mut out = String::with_capacity(visible.len());
    for ch in visible.chars() {
        let lower = match ch {
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' | 'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'É' | 'È' | 'Ê' | 'Ë' | 'é' | 'è' | 'ê' | 'ë' => 'e',
            'Í' | 'Ì' | 'Î' | 'Ï' | 'í' | 'ì' | 'î' | 'ï' => 'i',
            'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' | 'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'Ú' | 'Ù' | 'Û' | 'Ü' | 'ú' | 'ù' | 'û' | 'ü' => 'u',
            'Ç' | 'ç' => 'c',
            'Ñ' | 'ñ' => 'n',
            _ => ch.to_ascii_lowercase(),
        };
        if lower.is_ascii_alphanumeric() || lower == ' ' {
            out.push(lower);
        } else if ch.is_alphabetic() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        }
    }
    out
}

/// Re-sorts and re-buckets the 4 glossary tables (`A–D`, `E–L`, `M–P`, `Q–Z`) after translating
/// `15-appendices`, so localized editions keep true alphabetical glossary order without diverging from
/// the English source structure or catalog keys. Bails out unchanged if the glossary range contains
/// any unexpected non-blank content so prose can never be dropped silently.
fn sort_localized_glossary(markdown: &str) -> String {
    let lines: Vec<&str> = markdown.lines().collect();
    let Some(start) = lines.iter().position(|l| l.starts_with("### A–D") || l.starts_with("### A-D")) else {
        return markdown.to_owned();
    };
    let end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, l)| l.starts_with("## "))
        .map_or(lines.len(), |(idx, _)| idx);

    let mut headers = Vec::new();
    let mut rules = Vec::new();
    let mut subheadings = Vec::new();
    let mut rows = Vec::new();
    for &line in &lines[start..end] {
        if line.trim().is_empty() {
            continue;
        } else if line.starts_with("### ") {
            subheadings.push(line);
        } else if text::is_table_rule(line) {
            rules.push(line);
        } else if line.starts_with('|') {
            if headers.len() < subheadings.len() {
                headers.push(line);
            } else {
                rows.push(line);
            }
        } else {
            return markdown.to_owned();
        }
    }
    if subheadings.len() != 4 || headers.len() != 4 || rules.len() != 4 || rows.is_empty() {
        return markdown.to_owned();
    }

    rows.sort_by_key(|r| glossary_sort_key(r));
    let mut buckets: [Vec<&str>; 4] = Default::default();
    for row in rows {
        let first = glossary_sort_key(row).chars().next().unwrap_or('z');
        let idx = match first {
            'a'..='d' => 0,
            'e'..='l' => 1,
            'm'..='p' => 2,
            _ => 3,
        };
        buckets[idx].push(row);
    }

    let mut out = Vec::with_capacity(lines.len() + 4);
    out.extend(lines[..start].iter().copied());
    for i in 0..4 {
        if i > 0 {
            out.push("");
        }
        out.push(subheadings[i]);
        out.push("");
        out.push(headers[i]);
        out.push(rules[i]);
        out.extend(buckets[i].iter().copied());
    }
    if end < lines.len() {
        out.push("");
    }
    out.extend(lines[end..].iter().copied());
    let mut rebuilt = out.join("\n");
    if markdown.ends_with('\n') {
        rebuilt.push('\n');
    }
    rebuilt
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
        let year = r.year.as_ref().map_or(String::new(), |y| format!(" ({y})"));
        let display = short_url(&r.url);
        numbered.push_str(&format!("\n\n[{n}] **{}** — {}{year}: [{display}]({})", r.title, r.author, r.url));
    }
    numbered.push('\n');
    Ok(numbered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_keeps_its_first_number_and_the_list_follows_the_text() {
        let reference = |tag: &str, url: &str| Reference {
            tag: tag.to_owned(),
            author: format!("Author {tag}"),
            title: "T".to_owned(),
            year: None,
            url: url.to_owned(),
            accessed: "2026-12-19".to_owned(),
        };
        let labels = Labels {
            references: "R".into(),
            ..Labels::default()
        };
        let text = number_citations(
            "B [@b]. A [@a]. B [@b].",
            &[
                reference(
                    "a",
                    "https://github.com/org/wiki/tree/0123456789abcdef0123456789abcdef01234567/docs/wordcraft",
                ),
                reference("b", "https://github.com/org/repo/blob/0123456789abcdef0123456789abcdef01234567/README.md"),
            ],
            &labels,
        )
        .unwrap();
        assert!(text.starts_with("B [1]. A [2]. B [1].\n\n## R\n\n[1] **T** — Author b"), "{text}");
        assert!(text.contains("[github.com/org/repo (README.md)]("), "{text}");
        assert!(text.contains("\n\n[2] **T** — Author a"), "{text}");
        assert!(text.contains("[github.com/org/wiki (docs/wordcraft)]("), "{text}");
        assert!(
            !text::visible(&text).contains("0123456789abcdef"),
            "pinned sha must not appear in visible label: {text}"
        );
        assert!(!text.contains("2026-12-19"), "accessed date must not appear: {text}");
    }

    #[test]
    fn short_url_escapes_closing_bracket_in_label() {
        assert_eq!(short_url("https://example.org/a]b/"), "example.org/a%5Db");
    }

    #[test]
    fn sort_localized_glossary_reorders_and_rebuckets_translated_rows() {
        let md = "\
## Glossário

### A–D

| Termo | Significado |
| --- | --- |
| Indicador | Mark. |
| .docx | File. |

### E–L

| Termo | Significado |
| --- | --- |
| Estilo | Rule. |

### M–P

| Termo | Significado |
| --- | --- |
| Código aberto | Libre. |

### Q–Z

| Termo | Significado |
| --- | --- |
| Marca-d'água | Mark. |
| Quebra de página | Break. |
| Versão alfa | Early. |

## Resumo
Fim.
";
        let sorted = sort_localized_glossary(md);
        let ad = sorted.split("### A–D").nth(1).unwrap().split("### E–L").next().unwrap();
        assert!(ad.find("Código aberto").unwrap() < ad.find(".docx").unwrap(), "{ad}");
        let el = sorted.split("### E–L").nth(1).unwrap().split("### M–P").next().unwrap();
        assert!(el.find("Estilo").unwrap() < el.find("Indicador").unwrap(), "{el}");
        let mp = sorted.split("### M–P").nth(1).unwrap().split("### Q–Z").next().unwrap();
        assert!(mp.contains("Marca-d'água"), "{mp}");
        let qz = sorted.split("### Q–Z").nth(1).unwrap().split("## Resumo").next().unwrap();
        assert!(qz.find("Quebra de página").unwrap() < qz.find("Versão alfa").unwrap(), "{qz}");

        assert_eq!(glossary_sort_key("| Ñandu | Bird. |"), "nandu");
        assert!(glossary_sort_key("| Ωmega | Symbol. |").starts_with('ω'));
    }

    #[test]
    fn sort_localized_glossary_preserves_unrecognized_prose_unchanged() {
        let with_prose = "\
## Glossário

### A–D

| Termo | Significado |
| --- | --- |
| Zebra | Striped. |

Intro note between glossary tables.

### E–L

| Termo | Significado |
| --- | --- |
| Alfa | First. |

### M–P

| Termo | Significado |
| --- | --- |
| Meio | Mid. |

### Q–Z

| Termo | Significado |
| --- | --- |
| Todo | All. |

## Resumo
";
        assert_eq!(sort_localized_glossary(with_prose), with_prose);
    }
}
