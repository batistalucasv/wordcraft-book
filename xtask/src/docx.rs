//! Builds an edition with `wordcraft-cli`.
//!
//! WordCraft opens the whole book as one Markdown file. Its import drops pictures, so the Markdown holds a marker
//! wherever a command has to put something: the title page, the contents, the pictures and the table styles.

use crate::{
    edition::Edition,
    text::{self, Figure},
};
use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Points: the text width of an A4 page with the default margins.
const FIGURE_WIDTH: f64 = 450.0;

pub struct WordCraft {
    program: PathBuf,
}

impl WordCraft {
    /// Finds `wordcraft-cli` and refuses any version but the pinned one: the book must not depend on who builds it.
    pub fn find(version: &str) -> Result<WordCraft, String> {
        let program = env::var_os("WORDCRAFT_CLI").map_or_else(|| PathBuf::from("wordcraft-cli"), PathBuf::from);
        let wordcraft = WordCraft { program };
        let found = wordcraft.run(&["--version"])?;
        if found.trim() == format!("wordcraft-cli {version}") {
            Ok(wordcraft)
        } else {
            Err(format!("book.toml pins WordCraft {version}, but this is `{}`", found.trim()))
        }
    }

    pub fn run(&self, args: &[&str]) -> Result<String, String> {
        let name = self.program.display();
        let output = Command::new(&self.program)
            .args(args)
            .output()
            .map_err(|e| format!("{name}: {e} (set WORDCRAFT_CLI to its path)"))?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if output.status.success() {
            Ok(stdout)
        } else {
            Err(format!("{name} {}\n{stdout}{}", args.join(" "), String::from_utf8_lossy(&output.stderr)))
        }
    }
}

/// Builds `<dist>/<file name>.docx` and `.pdf`, checks them and returns the docx.
pub fn build(edition: &Edition, wordcraft: &WordCraft, dist: &Path) -> Result<PathBuf, String> {
    let work = dist.join(".work");
    fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let write = |extension: &str, content: String| {
        let path = work.join(format!("{}.{extension}", edition.file_name));
        fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display())).map(|()| path)
    };
    let docx = dist.join(format!("{}.docx", edition.file_name));
    let pdf = dist.join(format!("{}.pdf", edition.file_name));
    let (markdown, mut commands) = script(edition);
    let source = write("md", markdown)?;
    let mut steps = vec![json!({"command": "layout.size", "params": {"name": "A4"}})];
    steps.append(&mut commands);
    let job = write("json", json!({"file": source, "commands": steps, "save": [docx]}).to_string())?;
    wordcraft.run(&["run", "--script", &job.to_string_lossy()])?;
    wordcraft.run(&["validate", &docx.to_string_lossy()])?;
    wordcraft.run(&["convert", "--strict", &docx.to_string_lossy(), &pdf.to_string_lossy()])?;
    nothing_lost(edition, &wordcraft.run(&["text", &docx.to_string_lossy()])?)?;
    Ok(docx)
}

/// The Markdown WordCraft opens, and the commands that finish the book.
fn script(edition: &Edition) -> (String, Vec<Value>) {
    let select = |marker: &str| json!({"command": "select.text", "params": {"text": marker}});
    let command = |id: &str, params: Value| json!({"command": id, "params": params});
    let mut markdown = String::new();
    let mut commands = vec![
        command("file.properties", json!({"title": edition.title, "subject": edition.subtitle})),
        command("styles.modify", json!({"style": "Normal", "para": {"align": "justify"}})),
        command("styles.modify", json!({"style": "Heading1", "para": {"pageBreakBefore": true}})),
        command("styles.modify", json!({"style": "Heading2", "para": {"spaceBefore": 24}})),
        command("styles.modify", json!({"style": "Heading3", "para": {"spaceBefore": 16}})),
        command("styles.modify", json!({"style": "Quote", "para": {"align": "left", "indentLeft": 18}})),
    ];
    for (marker, text, style) in [
        ("MARKER-TITLE", &edition.title, "Title"),
        ("MARKER-SUBTITLE", &edition.subtitle, "Subtitle"),
        ("MARKER-CREDIT", &edition.credit, "Normal"),
    ] {
        markdown.push_str(&format!("{marker}\n\n"));
        commands.extend([
            select(marker),
            command("text.insert", json!({"text": text, "raw": true})),
            command("styles.apply", json!({"style": style})),
        ]);
        if style == "Title" {
            commands.push(command("para.set", json!({"props": {"spaceBefore": 200}})));
        }
    }
    markdown.push_str("MARKER-CONTENTS\n\n");

    let (mut figures, mut tables) = (0, 0);
    for (chapter_idx, chapter) in edition.chapters.iter().enumerate() {
        let chapter_num = chapter_idx + 1;
        let mut topic_num = 0;
        let mut in_table = false;
        let mut in_fence = false;
        for line in chapter.text.lines() {
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
                markdown.push_str(line);
            } else if in_fence {
                markdown.push_str(line);
            } else if let Some(rest) = line.strip_prefix("# ") {
                markdown.push_str(&format!("# {chapter_num}. {rest}"));
            } else if let Some(rest) = line.strip_prefix("## ") {
                topic_num += 1;
                markdown.push_str(&format!("## {chapter_num}.{topic_num} {rest}"));
            } else if let Some(Figure { caption, file, alt }) = text::figure(line) {
                figures += 1;
                let marker = format!("MARKER-FIGURE-{figures}-END");
                markdown.push_str(&marker);
                commands.extend([
                    select(&marker),
                    command(
                        "insert.picture",
                        json!({"path": chapter.folder.join(file), "width": FIGURE_WIDTH, "alt": alt}),
                    ),
                    command(
                        "references.caption",
                        json!({"label": edition.labels.figure, "text": text::visible(caption), "position": "below"}),
                    ),
                ]);
            } else if line.starts_with('|') && !in_table {
                tables += 1;
                let marker = format!("MARKER-TABLE-{tables}-END ");
                markdown.push_str(&format!("| {marker}{}", line[1..].trim_start()));
                commands.extend([
                    select(&marker),
                    command("table.style", json!({"style": "GridTable1Light"})),
                    command("table.repeatHeader", json!({})),
                    command("text.delete", json!({})),
                ]);
            } else {
                markdown.push_str(line);
            }
            in_table = line.starts_with('|');
            markdown.push('\n');
        }
        markdown.push('\n');
    }
    commands.extend([
        select("MARKER-CONTENTS"),
        command("references.toc", json!({"levels": 2, "title": edition.labels.contents})),
        command("insert.pageNumber", json!({"position": "bottom", "align": "center"})),
        command("layout.differentFirstPage", json!({"value": true})),
        command("review.language", json!({"lang": edition.language, "scope": "document"})),
        command("references.updateFields", json!({"all": true})),
    ]);
    (markdown, commands)
}

/// Fails unless every piece of the sources is in the built book, in order, and no marker is left.
fn nothing_lost(edition: &Edition, built: &str) -> Result<(), String> {
    let built = text::one_spaced(built);
    if let Some(at) = built.find("MARKER-") {
        return Err(format!(
            "{}: a marker was left in the book: {}",
            edition.file_name,
            built[at..].chars().take(40).collect::<String>()
        ));
    }
    let mut rest = built.as_str();
    for piece in edition.chapters.iter().flat_map(|c| text::visible_pieces(&c.text)) {
        let at = rest
            .find(&piece)
            .ok_or_else(|| format!("{}: missing from the built book, or out of order: {piece}", edition.file_name))?;
        rest = &rest[at + piece.len()..];
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{book::Book, check};

    /// Builds the small book in `tests/fixture` with the pinned WordCraft.
    #[test]
    fn wordcraft_builds_every_kind_of_block_and_keeps_the_text() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let book = Book::load(&fixture).unwrap();
        assert_eq!(check::book(&book).unwrap(), Vec::<String>::new());
        let wordcraft = WordCraft::find(&book.config.wordcraft.version).unwrap();
        let edition = Edition::english(&book).unwrap();
        let dist = env::temp_dir().join(format!("wordcraft-book-fixture-{}", std::process::id()));
        let docx = build(&edition, &wordcraft, &dist).unwrap();

        let inspected: Value = serde_json::from_str(&wordcraft.run(&["inspect", &docx.to_string_lossy()]).unwrap()).unwrap();
        let blocks = inspected["blocks"].as_array().unwrap();
        let with = |key: &str, value: &str| blocks.iter().filter(|b| b[key] == value).count();
        assert_eq!(with("style", "Heading1"), 2);
        assert_eq!(with("type", "table"), 2);
        assert_eq!(with("style", "Caption"), 2);
        let alts: Vec<_> = blocks
            .iter()
            .filter_map(|b| b["objects"].as_array())
            .flatten()
            .filter(|o| o["type"] == "image")
            .map(|o| &o["alt"])
            .collect();
        assert_eq!(alts, ["A blue square", "The same blue square"]);
        assert!(blocks
            .iter()
            .any(|b| b["style"] == "TOC1" && b["text"].as_str().is_some_and(|t| t.starts_with("2. Second chapter"))));

        // Partly translated: `build` itself checks that the translated and the English text are all there.
        let docx = build(&Edition::translated(&book, "pt-br").unwrap(), &wordcraft, &dist).unwrap();
        let text = wordcraft.run(&["text", &docx.to_string_lossy()]).unwrap();
        for piece in [
            "Sumário",
            "Primeiro capítulo",
            "Figura 1",
            "Ilustração a incluir: Um quadrado que falta",
            "Second chapter",
        ] {
            assert!(text.contains(piece), "{piece}");
        }
    }

    #[test]
    fn lost_moved_or_unfinished_text_is_an_error() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let edition = Edition::english(&Book::load(&fixture).unwrap()).unwrap();
        let pieces: Vec<String> = edition.chapters.iter().flat_map(|c| text::visible_pieces(&c.text)).collect();
        assert!(nothing_lost(&edition, &pieces.join("\n")).is_ok());
        assert!(nothing_lost(&edition, &pieces[..pieces.len() - 1].join("\n")).is_err());
        assert!(nothing_lost(&edition, &pieces.iter().rev().cloned().collect::<Vec<_>>().join("\n")).is_err());
        assert!(nothing_lost(&edition, &format!("{}\nMARKER-FIGURE-1-END", pieces.join("\n"))).is_err());
    }
}
