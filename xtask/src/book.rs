//! The book's sources as they are on disk.

use serde::{de::DeserializeOwned, Deserialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// `book.toml`.
#[derive(Deserialize)]
pub struct Config {
    pub title: String,
    pub subtitle: String,
    pub credit: String,
    pub banned_terms: Vec<String>,
    /// Locales the book is built in besides English, such as `pt-br`.
    #[serde(default)]
    pub translations: Vec<String>,
    pub chapters: Vec<String>,
    pub wordcraft: WordCraft,
    #[serde(default)]
    pub publication: Publication,
}

/// The WordCraft that builds the book. CI also reads `url` and `sha256`.
#[derive(Deserialize)]
pub struct WordCraft {
    pub version: String,
}

/// Bibliographic, authorship, and project metadata from `[publication]` in `book.toml`.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Publication {
    pub year: String,
    pub organizer: String,
    pub authors: String,
    pub disclaimer: String,
    pub subjects: String,
    pub identifier: String,
    pub book_repo: String,
    pub book_site: String,
    pub wordcraft_repo: String,
    pub artcraft_site: String,
    pub artcraft_org: String,
}

/// A chapter's `chapter.toml`.
#[derive(Clone, Deserialize)]
pub struct ChapterConfig {
    pub title: String,
    /// Ids of the WordCraft commands the chapter explains.
    #[serde(default)]
    pub commands: Vec<String>,
}

/// An entry of a chapter's `references.toml`.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub tag: String,
    pub author: String,
    pub title: String,
    /// Left out when the source shows no date.
    pub year: Option<String>,
    pub url: String,
    pub accessed: String,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct References {
    #[serde(default)]
    reference: Vec<Reference>,
}

#[derive(Clone)]
pub struct Chapter {
    /// The folder's name in `chapters/`.
    pub name: String,
    pub folder: PathBuf,
    pub config: ChapterConfig,
    pub text: String,
    pub references: Vec<Reference>,
}

pub struct Book {
    pub root: PathBuf,
    pub config: Config,
    pub cover: Option<PathBuf>,
    pub chapters: Vec<Chapter>,
}

pub fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn read_toml<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    toml::from_str(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

/// The names in a folder, sorted; none when there is no folder.
pub fn names_in(folder: &Path) -> Result<Vec<String>, String> {
    if !folder.exists() {
        return Ok(Vec::new());
    }
    let entries = fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", folder.display()))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

/// Resolves a chapter figure path, preferring `figures/<locale>/<name>` when present.
pub fn figure_path(chapter_folder: &Path, locale: Option<&str>, file: &str) -> PathBuf {
    if let (Some(locale), Some(name)) = (locale, file.strip_prefix("figures/")) {
        let localized = chapter_folder.join("figures").join(locale).join(name);
        if localized.is_file() {
            return localized;
        }
    }
    chapter_folder.join(file)
}

impl Book {
    pub fn load(root: &Path) -> Result<Book, String> {
        let config: Config = read_toml(&root.join("book.toml"))?;
        let mut chapters = Vec::new();
        for name in &config.chapters {
            let folder = root.join("chapters").join(name);
            let references = folder.join("references.toml");
            chapters.push(Chapter {
                name: name.clone(),
                config: read_toml(&folder.join("chapter.toml"))?,
                text: read(&folder.join("text.md"))?,
                references: if references.exists() {
                    read_toml::<References>(&references)?.reference
                } else {
                    Vec::new()
                },
                folder,
            });
        }
        let cover = root.join("assets/cover.png");
        Ok(Book {
            root: root.to_owned(),
            config,
            cover: cover.exists().then_some(cover),
            chapters,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figure_path_prefers_localized_screenshot_when_present() {
        let dir = std::env::temp_dir().join(format!("wordcraft-book-figpath-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("figures/pt-br")).unwrap();
        fs::write(dir.join("figures/a.png"), "").unwrap();
        fs::write(dir.join("figures/pt-br/a.png"), "").unwrap();
        assert_eq!(figure_path(&dir, None, "figures/a.png"), dir.join("figures/a.png"));
        assert_eq!(figure_path(&dir, Some("pt-br"), "figures/a.png"), dir.join("figures/pt-br/a.png"));
        assert_eq!(figure_path(&dir, Some("pt-br"), "figures/b.png"), dir.join("figures/b.png"));
        let _ = fs::remove_dir_all(&dir);
    }
}
