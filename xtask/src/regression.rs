//! Compares the built book with what each chapter last recorded in `regression.json`.
//!
//! The record holds the chapter's shape in the docx, so content can't disappear unnoticed, and what WordCraft says
//! about each command the chapter explains, so a newer WordCraft can't make the book wrong unnoticed.

use crate::{book::Chapter, docx::WordCraft};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// `2 What open source means`: the level, then the text.
    headings: Vec<String>,
    /// `4x3`: rows and columns, in order.
    tables: Vec<String>,
    /// Each picture's alt text.
    figures: Vec<String>,
    list_items: usize,
    commands: BTreeMap<String, Command>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Command {
    label: String,
    location: String,
    shortcut: String,
}

/// The record of every chapter, read from the built docx and from WordCraft.
pub fn measure(chapters: &[Chapter], wordcraft: &WordCraft, docx: &Path) -> Result<Vec<Record>, String> {
    let json = |text: String| serde_json::from_str::<Value>(&text).map_err(|e| format!("wordcraft-cli: {e}"));
    // `wordcraft-cli inspect` truncates at 2,000 blocks; `convert` to JSON emits the full body.
    let dump = docx.with_extension("regression-inspect.json");
    wordcraft.run(&["convert", &docx.to_string_lossy(), &dump.to_string_lossy()])?;
    let raw = fs::read_to_string(&dump).map_err(|e| format!("{}: {e}", dump.display()));
    let _ = fs::remove_file(&dump);
    let mut records = shapes(&json(raw?)?);
    if records.len() != chapters.len() {
        return Err(format!("the docx has {} chapter headings for {} chapters", records.len(), chapters.len()));
    }
    let known = json(wordcraft.run(&["commands", "--json"])?)?;
    for (record, chapter) in records.iter_mut().zip(chapters) {
        record.commands = commands(&chapter.config.commands, &known).map_err(|e| format!("chapters/{}: {e}", chapter.name))?;
    }
    Ok(records)
}

fn shapes(document: &Value) -> Vec<Record> {
    let mut records: Vec<Record> = Vec::new();
    for block in document["body"].as_array().into_iter().flatten() {
        let kind = block["kind"].as_str().unwrap_or_default();
        let style = block["props"]["style"].as_str().unwrap_or_default();
        let text = block["text"].as_str().unwrap_or_default().replace('\u{fffc}', "");
        if kind == "para" && style == "Heading1" {
            records.push(Record::default());
        }
        // What comes before the first chapter is the title page and the contents.
        let Some(record) = records.last_mut() else { continue };
        if kind == "para" {
            if let Some(level) = style.strip_prefix("Heading") {
                record.headings.push(format!("{level} {text}"));
            }
            if block["props"]["numbering"].is_object() {
                record.list_items += 1;
            }
            let objects = block["objects"].as_array().into_iter().flatten();
            record.figures.extend(
                objects
                    .filter(|o| o["type"] == "image")
                    .map(|o| o["alt"].as_str().unwrap_or_default().to_owned()),
            );
        } else if kind == "table" {
            let rows = block["rows"].as_array().map_or(0, Vec::len);
            let cols = block["rows"]
                .as_array()
                .and_then(|r| r.first())
                .and_then(|r| r["cells"].as_array())
                .map_or(0, Vec::len);
            record.tables.push(format!("{rows}x{cols}"));
        }
    }
    records
}

fn commands(ids: &[String], known: &Value) -> Result<BTreeMap<String, Command>, String> {
    let mut found = BTreeMap::new();
    for id in ids {
        let command = known.as_array().into_iter().flatten().find(|c| c["id"] == id.as_str());
        let command = command.ok_or_else(|| format!("chapter.toml: this WordCraft has no command `{id}`"))?;
        let field = |name: &str| command[name].as_str().unwrap_or_default().to_owned();
        found.insert(
            id.clone(),
            Command {
                label: field("label"),
                location: field("location"),
                shortcut: field("shortcut"),
            },
        );
    }
    Ok(found)
}

fn file(chapter: &Chapter) -> PathBuf {
    chapter.folder.join("regression.json")
}

/// One line for each thing that differs from a chapter's record.
pub fn compare(chapters: &[Chapter], measured: &[Record]) -> Result<Vec<String>, String> {
    let mut changes = Vec::new();
    for (chapter, now) in chapters.iter().zip(measured) {
        let path = file(chapter);
        if !path.exists() {
            changes.push(format!("chapters/{}: no regression.json yet", chapter.name));
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let before: Record = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        changes.extend(differences(&before, now).into_iter().map(|d| format!("chapters/{}: {d}", chapter.name)));
    }
    Ok(changes)
}

pub fn update(chapters: &[Chapter], measured: &[Record]) -> Result<(), String> {
    for (chapter, record) in chapters.iter().zip(measured) {
        let path = file(chapter);
        let text = serde_json::to_string_pretty(record).map_err(|e| e.to_string())?;
        fs::write(&path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn differences(before: &Record, now: &Record) -> Vec<String> {
    let mut found = Vec::new();
    for (what, old, new) in [
        ("headings", &before.headings, &now.headings),
        ("tables", &before.tables, &now.tables),
        ("figures", &before.figures, &now.figures),
    ] {
        if old != new {
            let only = |a: &[String], b: &[String]| a.iter().filter(|x| !b.contains(x)).cloned().collect::<Vec<_>>();
            let (gone, added) = (only(old, new), only(new, old));
            if gone.is_empty() && added.is_empty() {
                found.push(format!("{what} changed order or number: {old:?} is now {new:?}"));
            } else {
                found.push(format!("{what} changed: gone {gone:?}, added {added:?}"));
            }
        }
    }
    if before.list_items != now.list_items {
        found.push(format!("list items: {} are now {}", before.list_items, now.list_items));
    }
    for (id, old) in &before.commands {
        match now.commands.get(id) {
            None => found.push(format!("command `{id}` is no longer explained")),
            Some(new) if new != old => found.push(format!("command `{id}` changed in WordCraft, so check the text: {old:?} is now {new:?}")),
            Some(_) => {}
        }
    }
    let added = now.commands.keys().filter(|id| !before.commands.contains_key(*id));
    found.extend(added.map(|id| format!("command `{id}` is new in the chapter")));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn document() -> Value {
        json!({"body": [
            {"kind": "para", "props": {"style": "Title"}, "text": "Book"},
            {"kind": "para", "props": {"style": "Heading1"}, "text": "\u{fffc}One\u{fffc}"},
            {"kind": "para", "props": {"style": "ListParagraph", "numbering": {"num": 1}}, "text": "a"},
            {"kind": "table", "rows": [{"cells": [{}, {}, {}]}, {"cells": [{}, {}, {}]}]},
            {"kind": "para", "props": {"style": "Heading1"}, "text": "Two"},
            {"kind": "para", "props": {"style": "Heading2"}, "text": "Topic"},
            {"kind": "para", "props": {"style": "Normal"}, "text": "", "objects": [{"type": "image", "alt": "A square"}]},
        ]})
    }

    #[test]
    fn content_is_recorded_under_its_own_chapter() {
        let records = shapes(&document());
        assert_eq!(records.len(), 2);
        assert_eq!(
            (
                records[0].headings.len(),
                records[0].tables.len(),
                records[0].list_items,
                records[0].figures.len()
            ),
            (1, 1, 1, 0)
        );
        assert_eq!(
            (
                records[1].headings.len(),
                records[1].tables.len(),
                records[1].list_items,
                records[1].figures.len()
            ),
            (2, 0, 0, 1)
        );
    }

    #[test]
    fn every_kind_of_lost_content_is_a_difference() {
        let before = shapes(&document());
        for gone in [2, 3, 5, 6] {
            let mut document = document();
            document["body"].as_array_mut().unwrap().remove(gone);
            let changes: usize = before.iter().zip(shapes(&document)).map(|(old, new)| differences(old, &new).len()).sum();
            assert_eq!(changes, 1, "without block {gone}");
        }
        let mut swapped = document();
        swapped["body"]
            .as_array_mut()
            .unwrap()
            .push(json!({"kind": "para", "props": {"style": "Heading2"}, "text": "Topic"}));
        assert_eq!(differences(&before[1], &shapes(&swapped)[1]).len(), 1, "a repeated heading");
    }

    #[test]
    fn a_command_wordcraft_moved_or_dropped_is_noticed() {
        let ids = ["format.bold".to_owned()];
        let bold = |shortcut: &str| json!([{"id": "format.bold", "label": "Bold", "location": "Home › Font", "shortcut": shortcut}]);
        let record = |known: &Value| Record {
            commands: commands(&ids, known).unwrap(),
            ..Record::default()
        };
        assert!(differences(&record(&bold("Mod+B")), &record(&bold("Mod+B"))).is_empty());
        assert_eq!(differences(&record(&bold("Mod+B")), &record(&bold("Mod+G"))).len(), 1);
        assert!(commands(&ids, &json!([])).is_err());
    }
}
