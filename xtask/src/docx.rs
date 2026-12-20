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
    collections::{BTreeSet, HashMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Points: A4 page and margin geometry used to anchor cover/back-cover footers without overflow.
const PAGE_WIDTH_PT: f64 = 595.3;
const PAGE_HEIGHT_PT: f64 = 841.9;
const MARGIN_TOP_PT: f64 = 64.0;
const MARGIN_BOTTOM_PT: f64 = 64.0;
const MARGIN_LEFT_PT: f64 = 68.0;
const MARGIN_RIGHT_PT: f64 = 64.0;
const COVER_TEXT_WIDTH_PT: f64 = PAGE_WIDTH_PT - MARGIN_LEFT_PT - MARGIN_RIGHT_PT;
const COVER_BODY_HEIGHT_PT: f64 = PAGE_HEIGHT_PT - MARGIN_TOP_PT - MARGIN_BOTTOM_PT;
const COVER_TARGET_BOTTOM_PT: f64 = COVER_BODY_HEIGHT_PT - 14.0;
const COVER_WIDTH: f64 = 450.0;
const COVER_ART_FALLBACK_ASPECT: f64 = 756.0 / 1344.0;
/// Maximum chapter figure box (points) so wide screenshots stay inside margins and tall figures stay with text.
const MAX_FIGURE_WIDTH: f64 = 400.0;
const MAX_RIBBON_WIDTH: f64 = 463.0;
const MAX_FIGURE_HEIGHT: f64 = 225.0;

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

const MAX_DEFERRAL_PASSES: usize = 8;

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
    let mut deferred_tables = BTreeSet::new();
    let mut deferred_headings = BTreeSet::new();
    let mut last_short_starts = Vec::new();
    let mut last_short_headings = Vec::new();
    let mut last_markdown = String::new();
    let mut last_pdf = Vec::new();
    let mut converged = false;
    for _pass in 0..MAX_DEFERRAL_PASSES {
        let (markdown, mut commands, expected_tables, expected_headings) = script_with_deferred(edition, &deferred_tables, &deferred_headings);
        let source = write("md", markdown.clone())?;
        let mut steps = vec![json!({"command": "layout.size", "params": {"name": "A4"}})];
        steps.append(&mut commands);
        let job = write("json", json!({"file": source, "commands": steps, "save": [docx]}).to_string())?;
        wordcraft.run(&["run", "--script", &job.to_string_lossy()])?;
        wordcraft.run(&["validate", &docx.to_string_lossy()])?;
        wordcraft.run(&["convert", "--strict", &docx.to_string_lossy(), &pdf.to_string_lossy()])?;
        let pdf_bytes = fs::read(&pdf).map_err(|e| format!("{}: {e}", pdf.display()))?;
        let audit = audit_pdf_tables(&pdf_bytes)?;
        last_short_starts.clone_from(&audit.short_starts);
        last_short_headings.clone_from(&audit.short_headings);
        if next_deferral_step(
            &edition.file_name,
            expected_tables,
            expected_headings,
            &audit,
            &mut deferred_tables,
            &mut deferred_headings,
        )? {
            last_markdown = markdown;
            last_pdf = pdf_bytes;
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(format!(
            "{}: layout deferral did not converge within {MAX_DEFERRAL_PASSES} passes; remaining short-start tables: {last_short_starts:?}, short headings: {last_short_headings:?}",
            edition.file_name
        ));
    }
    nothing_lost(edition, &wordcraft.run(&["text", &docx.to_string_lossy()])?)?;
    let audit_dump = work.join(format!("{}.page-audit.json", edition.file_name));
    let expected_lists = markdown_list_summary(&last_markdown).total;
    audit_page_numbers(edition, wordcraft, &docx, &last_pdf, &audit_dump, expected_lists)?;
    Ok(docx)
}

/// The Markdown WordCraft opens, and the commands that finish the book.
#[cfg(test)]
fn script(edition: &Edition) -> (String, Vec<Value>) {
    let (markdown, commands, _, _) = script_with_deferred(edition, &BTreeSet::new(), &BTreeSet::new());
    (markdown, commands)
}

/// Like [`script`], deferring tables in `deferred_tables` and stranded headings in `deferred_headings`
/// onto the next page so `wordcraft-cli 0.21.0` does not leave `header + 1 row` or `< 4`-line headings
/// at a page foot. Also returns the emitted Markdown table and `##`/`###` heading counts for PDF parity.
fn script_with_deferred(
    edition: &Edition,
    deferred_tables: &BTreeSet<usize>,
    deferred_headings: &BTreeSet<usize>,
) -> (String, Vec<Value>, usize, usize) {
    let select = |marker: &str| json!({"command": "select.text", "params": {"text": marker}});
    let command = |id: &str, params: Value| json!({"command": id, "params": params});
    let cover_footer = edition.cover_footer();
    let cover_geom = cover_layout(edition, &cover_footer);
    let highlights = edition.labels.back_highlights();
    let back_lines = edition.back_meta_lines();
    let back_meta_before = back_meta_space_before(edition, &highlights, &back_lines);
    let mut markdown = String::new();
    let mut commands = vec![
        command("file.properties", json!({"title": edition.title, "subject": edition.subtitle})),
        command(
            "layout.margins",
            json!({"top": MARGIN_TOP_PT, "bottom": MARGIN_BOTTOM_PT, "left": MARGIN_LEFT_PT, "right": MARGIN_RIGHT_PT}),
        ),
        command("layout.hyphenation", json!({"value": true})),
        command(
            "styles.modify",
            json!({
                "style": "Normal",
                "chr": {"font": "Inter", "size": 10.5, "color": "#242424"},
                "para": {"align": "justify", "spaceAfter": 6.0, "lineSpacing": {"rule": "multiple", "value": 1.3}, "widowControl": true}
            }),
        ),
        command(
            "table.newStyle",
            json!({
                "name": "WordCraftBookTable",
                "para": {"align": "left"},
                "wholeTable": {
                    "borders": [
                        {"edges": "all", "style": "single", "width": 0.5, "color": "#E1E1E1"},
                        {"edges": "outside", "style": "single", "width": 0.75, "color": "#E1E1E1"}
                    ]
                },
                "headerRow": {
                    "fill": "3B5BDB",
                    "color": "FFFFFF",
                    "bold": true,
                    "borders": [
                        {"edges": "all", "style": "single", "width": 0.5, "color": "3B5BDB"},
                        {"edges": "bottom", "style": "single", "width": 1.25, "color": "2B47B5"}
                    ]
                },
                // `#EEF2FC` keeps `#DDE3F8` inline code pills legible on odd rows while staying on the `#3B5BDB` ramp.
                "band1Horz": {"fill": "EEF2FC"},
                "band2Horz": {"fill": "FFFFFF"},
                "firstColumn": {"bold": true}
            }),
        ),
        command(
            "styles.modify",
            json!({"style": "Hyperlink", "chr": {"color": "#2B47B5", "underline": "single"}}),
        ),
        command(
            "styles.modify",
            json!({
                "style": "ListParagraph",
                "chr": {"font": "Inter"},
                "para": {"align": "left", "keepLines": true, "spaceBefore": 2.0, "spaceAfter": 4.0}
            }),
        ),
        command(
            "styles.modify",
            json!({
                "style": "Title",
                "chr": {"font": "Inter", "size": 34.0, "bold": true, "color": "#3B5BDB", "spacing": -0.5},
                "para": {"align": "left", "spaceBefore": 8.0, "spaceAfter": 10.0, "lineSpacing": {"rule": "multiple", "value": 1.08}}
            }),
        ),
        command(
            "styles.modify",
            json!({
                "style": "Subtitle",
                "chr": {"font": "Inter", "size": 14.0, "color": "#4D4D4D", "spacing": 0.25},
                "para": {
                    "align": "left",
                    "spaceBefore": 0.0,
                    "spaceAfter": cover_geom.subtitle_after,
                    "borders": {"bottom": {"style": "single", "width": 2.25, "color": "#2B47B5", "space": 12.0}}
                }
            }),
        ),
        command("styles.create", json!({"name": "CoverEyebrow", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "CoverEyebrow",
                "chr": {"font": "Inter", "size": 10.0, "bold": true, "caps": true, "spacing": 2.5, "color": "#2B47B5"},
                "para": {
                    "align": "left",
                    "spaceBefore": cover_geom.eyebrow_before,
                    "spaceAfter": 10.0,
                    "borders": {"top": {"style": "single", "width": 4.5, "color": "#3B5BDB", "space": 16.0}}
                }
            }),
        ),
        command("styles.create", json!({"name": "CoverArt", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "CoverArt",
                "para": {
                    "align": "center",
                    "spaceBefore": 10.0,
                    "spaceAfter": 10.0,
                    "borders": {
                        "top": {"style": "single", "width": 0.75, "color": "#E1E1E1", "space": 4.0},
                        "bottom": {"style": "single", "width": 0.75, "color": "#E1E1E1", "space": 4.0},
                        "left": {"style": "single", "width": 0.75, "color": "#E1E1E1", "space": 4.0},
                        "right": {"style": "single", "width": 0.75, "color": "#E1E1E1", "space": 4.0}
                    }
                }
            }),
        ),
        command("styles.create", json!({"name": "CoverCredit", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "CoverCredit",
                "chr": {"font": "Inter", "size": 9.0, "color": "#4D4D4D"},
                "para": {
                    "align": "left",
                    "spaceBefore": cover_geom.credit_before,
                    "spaceAfter": 0.0,
                    "lineSpacing": {"rule": "multiple", "value": 1.25},
                    "borders": {"top": {"style": "single", "width": 0.75, "color": "#E1E1E1", "space": 10.0}}
                }
            }),
        ),
        command(
            "styles.modify",
            json!({
                "style": "Heading1",
                "chr": {"font": "Inter", "size": 24.0, "bold": true, "color": "#3B5BDB", "spacing": -0.25},
                "para": {
                    "pageBreakBefore": false,
                    "keepNext": true,
                    "keepLines": true,
                    "spaceBefore": 28.0,
                    "spaceAfter": 14.0,
                    "borders": {"bottom": {"style": "single", "width": 1.5, "color": "#3B5BDB", "space": 6.0}}
                }
            }),
        ),
        command(
            "styles.modify",
            json!({
                "style": "Heading2",
                "chr": {"font": "Inter", "size": 14.5, "bold": true, "color": "#2B47B5"},
                "para": {
                    "keepNext": true,
                    "keepLines": true,
                    "spaceBefore": 22.0,
                    "spaceAfter": 6.0,
                    "borders": {"bottom": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 3.0}}
                }
            }),
        ),
        command(
            "styles.modify",
            json!({
                "style": "Heading3",
                "chr": {"font": "Inter", "size": 11.5, "bold": true, "color": "#3B5BDB"},
                "para": {"keepNext": true, "keepLines": true, "spaceBefore": 14.0, "spaceAfter": 4.0}
            }),
        ),
        command(
            "styles.modify",
            json!({
                "style": "Quote",
                "chr": {"font": "Inter", "italic": false, "size": 10.0, "color": "#242424"},
                "para": {
                    "align": "left",
                    "keepLines": true,
                    "indentLeft": 14.0,
                    "indentRight": 14.0,
                    "spaceBefore": 10.0,
                    "spaceAfter": 10.0,
                    "lineSpacing": {"rule": "multiple", "value": 1.25},
                    "shading": "#EEF2FC",
                    "borders": {
                        "left": {"style": "single", "width": 3.0, "color": "#3B5BDB", "space": 8.0},
                        "top": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 6.0},
                        "bottom": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 6.0},
                        "right": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 8.0}
                    }
                }
            }),
        ),
        command("styles.create", json!({"name": "QuoteTip", "basedOn": "Quote"})),
        command(
            "styles.modify",
            json!({
                "style": "QuoteTip",
                "para": {
                    "keepLines": true,
                    "shading": "#EDF7F1",
                    "borders": {
                        "left": {"style": "single", "width": 3.0, "color": "#1E7E48", "space": 8.0},
                        "top": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 6.0},
                        "bottom": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 6.0},
                        "right": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 8.0}
                    }
                }
            }),
        ),
        command("styles.create", json!({"name": "QuoteWarning", "basedOn": "Quote"})),
        command(
            "styles.modify",
            json!({
                "style": "QuoteWarning",
                "para": {
                    "keepLines": true,
                    "shading": "#FDF3EC",
                    "borders": {
                        "left": {"style": "single", "width": 3.0, "color": "#C2591B", "space": 8.0},
                        "top": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 6.0},
                        "bottom": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 6.0},
                        "right": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 8.0}
                    }
                }
            }),
        ),
        command(
            "styles.modify",
            json!({
                "style": "TOCHeading",
                "chr": {"font": "Inter", "size": 20.0, "bold": true, "color": "#3B5BDB"},
                "para": {
                    "pageBreakBefore": true,
                    "spaceBefore": 12.0,
                    "spaceAfter": 14.0,
                    "borders": {"bottom": {"style": "single", "width": 1.5, "color": "#3B5BDB", "space": 6.0}}
                }
            }),
        ),
        command(
            "styles.modify",
            json!({"style": "TOC1", "chr": {"font": "Inter", "bold": true, "size": 10.0, "color": "#3B5BDB"}, "para": {"spaceBefore": 4.5, "spaceAfter": 1.5}}),
        ),
        command(
            "styles.modify",
            json!({"style": "TOC2", "chr": {"font": "Inter", "size": 9.0, "color": "#4D4D4D"}, "para": {"spaceAfter": 1.0, "indentLeft": 16.0}}),
        ),
        command(
            "styles.modify",
            json!({"style": "Caption", "chr": {"font": "Inter", "italic": true, "size": 9.0, "color": "#4D4D4D"}, "para": {"align": "center", "spaceBefore": 4.0, "spaceAfter": 12.0}}),
        ),
        command(
            "styles.modify",
            json!({
                "style": "Header",
                "chr": {"font": "Inter", "size": 8.5, "color": "#5C5C5C"},
                "para": {
                    "align": "right",
                    "spaceAfter": 4.0,
                    "borders": {"bottom": {"style": "single", "width": 0.5, "color": "#E1E1E1", "space": 4.0}}
                }
            }),
        ),
        command(
            "styles.modify",
            json!({"style": "Footer", "chr": {"font": "Inter", "size": 9.0, "color": "#4D4D4D"}}),
        ),
        command("styles.create", json!({"name": "FrontHeading", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "FrontHeading",
                "chr": {"font": "Inter", "size": 18.0, "bold": true, "color": "#3B5BDB"},
                "para": {
                    "align": "left",
                    "pageBreakBefore": false,
                    "keepNext": true,
                    "keepLines": true,
                    "spaceBefore": 12.0,
                    "spaceAfter": 12.0,
                    "borders": {"bottom": {"style": "single", "width": 1.5, "color": "#3B5BDB", "space": 5.0}}
                }
            }),
        ),
        command("styles.create", json!({"name": "FrontSubheading", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "FrontSubheading",
                "chr": {"font": "Inter", "size": 12.5, "bold": true, "color": "#2B47B5"},
                "para": {"align": "left", "keepNext": true, "keepLines": true, "spaceBefore": 16.0, "spaceAfter": 5.0}
            }),
        ),
        command("styles.create", json!({"name": "FrontBody", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "FrontBody",
                "chr": {"font": "Inter", "size": 10.5, "color": "#242424"},
                "para": {"align": "left", "spaceBefore": 0.0, "spaceAfter": 7.0, "lineSpacing": {"rule": "multiple", "value": 1.3}}
            }),
        ),
        command("styles.create", json!({"name": "FrontBox", "basedOn": "Quote"})),
        command(
            "styles.modify",
            json!({
                "style": "FrontBox",
                "chr": {"font": "Inter", "size": 9.0, "color": "#4D4D4D"},
                "para": {"align": "left", "keepLines": true, "spaceBefore": 6.0, "spaceAfter": 8.0, "lineSpacing": {"rule": "multiple", "value": 1.2}}
            }),
        ),
        command("styles.create", json!({"name": "FrontCompact", "basedOn": "FrontBody"})),
        command(
            "styles.modify",
            json!({
                "style": "FrontCompact",
                "chr": {"font": "Inter", "size": 9.5, "color": "#242424"},
                "para": {"align": "left", "spaceBefore": 0.0, "spaceAfter": 2.5, "lineSpacing": {"rule": "multiple", "value": 1.2}}
            }),
        ),
        command("styles.create", json!({"name": "CatalogBox", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "CatalogBox",
                "chr": {"font": "Inter", "size": 8.8, "color": "#242424"},
                "para": {
                    "align": "left",
                    "keepLines": true,
                    "indentLeft": 10.0,
                    "indentRight": 10.0,
                    "spaceBefore": 4.0,
                    "spaceAfter": 8.0,
                    "lineSpacing": {"rule": "multiple", "value": 1.25},
                    "shading": "#F9F9F9",
                    "borders": {
                        "left": {"style": "single", "width": 1.0, "color": "#3B5BDB", "space": 8.0},
                        "top": {"style": "single", "width": 1.0, "color": "#3B5BDB", "space": 6.0},
                        "bottom": {"style": "single", "width": 1.0, "color": "#3B5BDB", "space": 6.0},
                        "right": {"style": "single", "width": 1.0, "color": "#3B5BDB", "space": 8.0}
                    }
                }
            }),
        ),
        command("styles.create", json!({"name": "BackEyebrow", "basedOn": "CoverEyebrow"})),
        command(
            "styles.modify",
            json!({
                "style": "BackEyebrow",
                "para": {
                    "align": "left",
                    "spaceBefore": 28.0,
                    "spaceAfter": 8.0,
                    "borders": {"top": {"style": "single", "width": 4.5, "color": "#3B5BDB", "space": 14.0}}
                }
            }),
        ),
        command("styles.create", json!({"name": "BackTitle", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "BackTitle",
                "chr": {"font": "Inter", "size": 26.0, "bold": true, "color": "#3B5BDB", "spacing": -0.3},
                "para": {"align": "left", "spaceBefore": 4.0, "spaceAfter": 6.0, "lineSpacing": {"rule": "multiple", "value": 1.1}}
            }),
        ),
        command("styles.create", json!({"name": "BackSubtitle", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "BackSubtitle",
                "chr": {"font": "Inter", "size": 12.5, "color": "#4D4D4D"},
                "para": {
                    "align": "left",
                    "spaceBefore": 0.0,
                    "spaceAfter": 16.0,
                    "borders": {"bottom": {"style": "single", "width": 2.0, "color": "#2B47B5", "space": 10.0}}
                }
            }),
        ),
        command("styles.create", json!({"name": "BackBlurb", "basedOn": "FrontBody"})),
        command(
            "styles.modify",
            json!({
                "style": "BackBlurb",
                "chr": {"font": "Inter", "size": 10.5, "color": "#242424"},
                "para": {"align": "left", "spaceBefore": 12.0, "spaceAfter": 16.0, "lineSpacing": {"rule": "multiple", "value": 1.4}}
            }),
        ),
        command("styles.create", json!({"name": "BackSection", "basedOn": "FrontSubheading"})),
        command(
            "styles.modify",
            json!({
                "style": "BackSection",
                "chr": {"font": "Inter", "size": 11.5, "bold": true, "color": "#2B47B5"},
                "para": {"align": "left", "spaceBefore": 14.0, "spaceAfter": 8.0}
            }),
        ),
        command("styles.create", json!({"name": "BackHighlight", "basedOn": "FrontBody"})),
        command(
            "styles.modify",
            json!({
                "style": "BackHighlight",
                "chr": {"font": "Inter", "size": 10.0, "color": "#242424"},
                "para": {"align": "left", "indentLeft": 10.0, "spaceBefore": 0.0, "spaceAfter": 7.0, "lineSpacing": {"rule": "multiple", "value": 1.3}}
            }),
        ),
        command("styles.create", json!({"name": "BackMeta", "basedOn": "FrontBox"})),
        command(
            "styles.modify",
            json!({
                "style": "BackMeta",
                "chr": {"font": "Inter", "size": 9.0, "color": "#4D4D4D"},
                "para": {"align": "left", "spaceBefore": back_meta_before, "spaceAfter": 0.0}
            }),
        ),
        command("styles.create", json!({"name": "ReferenceItem", "basedOn": "Normal"})),
        command(
            "styles.modify",
            json!({
                "style": "ReferenceItem",
                "chr": {"font": "Inter", "size": 9.0, "color": "#4D4D4D"},
                "para": {
                    "align": "left",
                    "indentLeft": 14.0,
                    "indentFirst": -14.0,
                    "spaceBefore": 1.5,
                    "spaceAfter": 3.0,
                    "lineSpacing": {"rule": "multiple", "value": 1.15},
                    "keepLines": true
                }
            }),
        ),
    ];
    push_styled_blocks(
        &mut markdown,
        &mut commands,
        &[
            ("MARKER-EYEBROW", "WORDCRAFT", "CoverEyebrow"),
            ("MARKER-TITLE", &edition.title, "Title"),
            ("MARKER-SUBTITLE", &edition.subtitle, "Subtitle"),
        ],
    );
    if let Some(cover) = &edition.cover {
        markdown.push_str("MARKER-COVER\n\n");
        commands.extend([
            select("MARKER-COVER"),
            command(
                "insert.picture",
                json!({
                    "path": cover,
                    "width": cover_geom.art_width,
                    "alt": "Stylized WordCraft cover illustration featuring a dog-eared cream document page, pen, layered sheets, and ruler marks on a cobalt-blue editorial frame"
                }),
            ),
            command("styles.apply", json!({"style": "CoverArt"})),
        ]);
    }
    let has_figures = edition.chapters.iter().any(|c| c.text.lines().any(|l| text::figure(l).is_some()));
    let book_title_line = format!("{} — {}", edition.title, edition.subtitle);
    let authorship_block: String = edition
        .authorship_rows()
        .into_iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join("\n");
    let cataloging_block = edition.cataloging_card();
    let links_block: String = edition
        .link_entries()
        .into_iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join("\n");
    let legal_block = format!("{}\n{}", edition.labels.license_notice, edition.labels.trademark_notice);

    let (mut figures, mut tables, mut headings, mut callouts, mut refs, mut code_spans) = (0, 0, 0, 0, 0, 0);
    let mut figure_bookmarks: Vec<(usize, String)> = Vec::new();
    let mut code_commands: Vec<Value> = Vec::new();

    let mut verso_blocks: Vec<(&str, &str, &str)> = vec![("MARKER-CREDIT", &cover_footer, "CoverCredit")];
    push_styled_blocks(&mut markdown, &mut commands, &verso_blocks);
    verso_blocks.clear();

    // Start Section 1 (Front Matter) on a clean new page after the Cover.
    markdown.push_str("MARKER-FM-BREAK\n\n");
    commands.extend([
        select("MARKER-FM-BREAK"),
        command("text.delete", json!({})),
        command("layout.break", json!({"kind": "nextPage"})),
        command("text.delete", json!({})),
    ]);

    verso_blocks.push(("MARKER-FM-ABOUT", &edition.labels.authorship_heading, "FrontHeading"));
    verso_blocks.push(("MARKER-FM-BOOK", &book_title_line, "FrontSubheading"));
    if !authorship_block.is_empty() {
        verso_blocks.push(("MARKER-FM-EDITION", &authorship_block, "FrontCompact"));
    }
    if !edition.publication.disclaimer.is_empty() {
        verso_blocks.push(("MARKER-FM-DISCLAIMER", &edition.publication.disclaimer, "FrontBox"));
    }
    verso_blocks.extend([
        ("MARKER-FM-CIP-HEAD", edition.labels.cataloging_heading.as_str(), "FrontSubheading"),
        ("MARKER-FM-CIP-BODY", cataloging_block.as_str(), "CatalogBox"),
    ]);
    if !links_block.is_empty() {
        verso_blocks.push(("MARKER-FM-LINKS-HEAD", &edition.labels.project_links_heading, "FrontSubheading"));
        verso_blocks.push(("MARKER-FM-LINKS-BODY", &links_block, "FrontCompact"));
    }
    verso_blocks.extend([
        ("MARKER-FM-COLOPHON-HEAD", edition.labels.colophon.as_str(), "FrontSubheading"),
        ("MARKER-FM-COLOPHON-BODY", edition.labels.colophon_body.as_str(), "FrontCompact"),
        ("MARKER-FM-LICENSE", legal_block.as_str(), "FrontBox"),
        ("MARKER-FM-READ-HEAD", edition.labels.how_to_read.as_str(), "FrontHeading"),
        ("MARKER-FM-READ-BODY", edition.labels.how_to_read_overview.as_str(), "FrontBody"),
        ("MARKER-FM-CONV-HEAD", edition.labels.conventions.as_str(), "FrontSubheading"),
        ("MARKER-FM-CONV-KEYS", edition.labels.conventions_shortcuts.as_str(), "FrontBody"),
    ]);
    push_styled_blocks(&mut markdown, &mut commands, &verso_blocks);
    commands.extend([
        select(&edition.labels.how_to_read),
        command("para.set", json!({"props": {"pageBreakBefore": true}})),
    ]);

    let marked_examples = mark_inline_code(&edition.labels.conventions_examples, &mut code_spans, &mut code_commands);
    markdown.push_str(&format!("MARKER-FM-CONV-EX-END {marked_examples}\n\n"));
    commands.extend([
        select("MARKER-FM-CONV-EX-END "),
        command("styles.apply", json!({"style": "FrontBody"})),
        command("text.delete", json!({})),
    ]);
    push_styled_blocks(
        &mut markdown,
        &mut commands,
        &[("MARKER-FM-CONV-BOXES", edition.labels.conventions_callouts.as_str(), "FrontBody")],
    );
    for (marker, body, style) in [
        ("MARKER-FM-NOTE-END ", &edition.labels.callout_note_example, "Quote"),
        ("MARKER-FM-TIP-END ", &edition.labels.callout_tip_example, "QuoteTip"),
        ("MARKER-FM-WARN-END ", &edition.labels.callout_warning_example, "QuoteWarning"),
    ] {
        let marked = mark_inline_code(body, &mut code_spans, &mut code_commands);
        markdown.push_str(&format!("> {marker}{marked}\n\n"));
        commands.extend([
            select(marker),
            command("styles.apply", json!({"style": style})),
            command("text.delete", json!({})),
        ]);
    }

    if has_figures {
        markdown.push_str("MARKER-CONTENTSMARKER-FIGURES-HEAD\n\n");
        markdown.push_str("MARKER-TOF\n\n");
    } else {
        markdown.push_str("MARKER-CONTENTS\n\n");
    }

    for (chapter_idx, chapter) in edition.chapters.iter().enumerate() {
        let chapter_num = chapter_idx + 1;
        let flow = chapter_flow_directives(
            &chapter.text,
            &edition.labels.references,
            tables,
            headings,
            deferred_tables,
            deferred_headings,
        );
        headings += flow.heading_count;
        let mut topic_num = 0;
        let mut in_table = false;
        let mut after_table = false;
        let mut in_fence = false;
        let mut in_references = false;
        let break_marker = format!("MARKER-CH-{chapter_num}-BREAK");
        markdown.push_str(&format!("{break_marker}\n\n"));
        commands.extend([
            select(&break_marker),
            command("text.delete", json!({})),
            command("layout.break", json!({"kind": "nextPage"})),
            command("text.delete", json!({})),
        ]);
        for (line_idx, line) in chapter.text.lines().enumerate() {
            let pb_marker = flow
                .break_lines
                .contains(&line_idx)
                .then(|| format!("MARKER-PB-{chapter_num}-{line_idx}-END"));
            let post_table_gap =
                after_table && !in_fence && !line.trim_start().starts_with("```") && (is_plain_para_line(line, in_references) || is_list_line(line));
            let flow_props = para_flow_props(
                flow.break_lines.contains(&line_idx),
                flow.keep_next_lines.contains(&line_idx),
                flow.keep_lines_lines.contains(&line_idx),
                post_table_gap.then_some(8.0),
            );
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
                markdown.push_str(line);
            } else if in_fence {
                markdown.push_str(line);
            } else if let Some(rest) = line.strip_prefix("# ") {
                in_references = false;
                let marker = format!("MARKER-CH-{chapter_num}-END");
                markdown.push_str(&format!("# {marker}{chapter_num}. {rest}"));
                let start = if chapter_num == 1 { json!(1) } else { Value::Null };
                commands.extend([
                    select(&format!("{marker}{chapter_num}.")),
                    command("format.color", json!({"color": "2B47B5"})),
                    select(&marker),
                    command("text.delete", json!({})),
                    command("layout.pageNumberFormat", json!({"format": "decimal", "start": start})),
                    command("layout.differentFirstPage", json!({"value": true})),
                ]);
            } else if let Some(rest) = line.strip_prefix("## ") {
                in_references = rest == edition.labels.references;
                topic_num += 1;
                if let Some(m) = &pb_marker {
                    markdown.push_str(&format!("## {m}{chapter_num}.{topic_num} {rest}"));
                    commands.extend([
                        select(m),
                        command("para.set", json!({"props": {"pageBreakBefore": true}})),
                        command("text.delete", json!({})),
                    ]);
                } else {
                    markdown.push_str(&format!("## {chapter_num}.{topic_num} {rest}"));
                }
            } else if let (Some(m), Some(rest)) = (&pb_marker, line.strip_prefix("### ")) {
                markdown.push_str(&format!("### {m}{rest}"));
                commands.extend([
                    select(m),
                    command("para.set", json!({"props": {"pageBreakBefore": true}})),
                    command("text.delete", json!({})),
                ]);
            } else if in_references && line.starts_with('[') {
                refs += 1;
                let marker = format!("MARKER-REF-{refs}-END ");
                let marked = mark_inline_code(line, &mut code_spans, &mut code_commands);
                markdown.push_str(&format!("{marker}{marked}"));
                commands.extend([
                    select(&marker),
                    command("styles.apply", json!({"style": "ReferenceItem"})),
                    command("text.delete", json!({})),
                ]);
            } else if let Some((callout_style, body)) = callout_parts(line) {
                callouts += 1;
                let marker = format!("MARKER-CALLOUT-{callouts}-END ");
                let marked = mark_inline_code(&body, &mut code_spans, &mut code_commands);
                markdown.push_str(&format!("> {marker}{marked}"));
                commands.extend([
                    select(&marker),
                    command("styles.apply", json!({"style": callout_style})),
                    command("text.delete", json!({})),
                ]);
            } else if let Some(Figure { caption, file, alt }) = text::figure(line) {
                figures += 1;
                let visible_caption = text::visible(caption);
                figure_bookmarks.push((figures, visible_caption.clone()));
                let marker = format!("MARKER-FIGURE-{figures}-END");
                markdown.push_str(&marker);
                let path = crate::book::figure_path(&chapter.folder, edition.locale.as_deref(), file);
                commands.extend([
                    select(&marker),
                    command("insert.picture", json!({"path": &path, "width": figure_width(&path), "alt": alt})),
                    command("para.set", json!({"props": {"align": "center", "keepNext": true}})),
                    command(
                        "references.caption",
                        json!({"label": edition.labels.figure, "text": visible_caption, "position": "below"}),
                    ),
                    command("insert.bookmark", json!({"name": format!("_Fig{figures}")})),
                ]);
            } else if line.starts_with('|') && !in_table {
                tables += 1;
                let marker = format!("MARKER-TABLE-{tables}-END ");
                let marked = mark_inline_code_styled(line[1..].trim_start(), true, &mut code_spans, &mut code_commands);
                markdown.push_str(&format!("| {marker}{marked}"));
                commands.extend([
                    select(&marker),
                    command("table.style", json!({"style": "WordCraftBookTable"})),
                    command("table.look", json!({"headerRow": true, "bandedRows": true, "firstColumn": true})),
                    // Markdown import already marks row 0 as a header row; `table.repeatHeader`
                    // toggles it off, so set `headerRow: true` explicitly instead.
                    command("table.properties", json!({"headerRow": true})),
                ]);
                if flow.break_table_row0.contains(&tables) {
                    commands.push(command("para.set", json!({"props": {"pageBreakBefore": true}})));
                }
                commands.extend([
                    command("text.delete", json!({})),
                    // `Normal`'s explicit `#242424` run color overrides table `firstRow` color in 0.21.0,
                    // so apply white directly to row 0 for contrast on `#3B5BDB`.
                    command("table.selectRow", json!({})),
                    command("format.color", json!({"color": "FFFFFF"})),
                    command("table.selectTable", json!({})),
                    command("table.cellMargins", json!({"top": 4.5, "left": 6.5, "bottom": 4.5, "right": 6.5})),
                    command("table.properties", json!({"allowBreak": false, "widthPct": 100.0})),
                    command("para.set", json!({"props": {"align": "left"}})),
                ]);
            } else if text::is_table_rule(line) || line.starts_with('#') {
                markdown.push_str(line);
            } else if let Some(props) = flow_props {
                let flow_marker = format!("MARKER-FLOW-{chapter_num}-{line_idx}-END");
                if is_list_line(line) {
                    let (mark, body) = text::split_mark(line);
                    let marked = mark_inline_code(body, &mut code_spans, &mut code_commands);
                    markdown.push_str(&format!("{mark}{flow_marker}{marked}"));
                } else {
                    let marked = mark_inline_code(line, &mut code_spans, &mut code_commands);
                    markdown.push_str(&format!("{flow_marker}{marked}"));
                }
                commands.extend([
                    select(&flow_marker),
                    command("para.set", json!({"props": props})),
                    command("text.delete", json!({})),
                ]);
            } else {
                markdown.push_str(&mark_inline_code(line, &mut code_spans, &mut code_commands));
            }
            in_table = line.starts_with('|');
            if !line.trim().is_empty() {
                after_table = in_table && !in_fence;
            }
            markdown.push('\n');
        }
        markdown.push('\n');
    }
    commands.extend(code_commands);
    let back_meta = format!("{}MARKER-BC-TAIL", back_lines.join("\n"));
    markdown.push_str("MARKER-BACK-BREAK\n\n");
    commands.extend([
        select("MARKER-BACK-BREAK"),
        command("text.delete", json!({})),
        command("layout.break", json!({"kind": "nextPage"})),
        command("text.delete", json!({})),
    ]);
    push_styled_blocks(
        &mut markdown,
        &mut commands,
        &[
            ("MARKER-BC-EYEBROW", "WORDCRAFT", "BackEyebrow"),
            ("MARKER-BC-TITLE", &edition.title, "BackTitle"),
            ("MARKER-BC-SUBTITLE", &edition.subtitle, "BackSubtitle"),
            ("MARKER-BC-BLURB", &edition.labels.back_blurb, "BackBlurb"),
            ("MARKER-BC-INSIDE", &edition.labels.inside_this_guide, "BackSection"),
            ("MARKER-BC-H1", highlights[0], "BackHighlight"),
            ("MARKER-BC-H2", highlights[1], "BackHighlight"),
            ("MARKER-BC-H3", highlights[2], "BackHighlight"),
            ("MARKER-BC-H4", highlights[3], "BackHighlight"),
            ("MARKER-BC-META", &back_meta, "BackMeta"),
        ],
    );

    // Configure Front Matter (Section 1: roman i, ii, iii...) and Cover (Section 0) before generating TOC/TOF.
    // Set `differentFirstPage` on Cover only after inserting Section 1's header and footer so `insert.pageNumber`
    // targets Section 1's `default` footer rather than `first`.
    commands.extend([
        select(&edition.labels.authorship_heading),
        command("layout.pageNumberFormat", json!({"format": "lowerRoman", "start": 1})),
        command("insert.header", json!({"text": edition.title})),
        command("insert.closeHeader", json!({})),
        select(&edition.labels.authorship_heading),
        command("insert.pageNumber", json!({"position": "bottom", "align": "center"})),
        command("insert.closeHeader", json!({})),
        select(&edition.credit),
        command("layout.differentFirstPage", json!({"value": true})),
        select("MARKER-CONTENTS"),
        command("references.toc", json!({"levels": 2, "title": edition.labels.contents})),
    ]);
    if has_figures {
        commands.extend([
            select("MARKER-FIGURES-HEAD"),
            command("text.insert", json!({"text": edition.labels.list_of_figures, "raw": true})),
            command("styles.apply", json!({"style": "TOCHeading"})),
            select("MARKER-TOF"),
            command("text.delete", json!({})),
            command(
                "references.tableOfFigures",
                json!({
                    "label": edition.labels.figure,
                    "includeLabel": true,
                    "pageNumbers": true,
                    "rightAlign": true,
                    "tabLeader": "dot"
                }),
            ),
            command(
                "styles.modify",
                json!({
                    "style": "ListEntry",
                    "chr": {"font": "Inter", "size": 9.5, "color": "#2B47B5"},
                    "para": {"indentRight": 36.0, "spaceBefore": 1.0, "spaceAfter": 0.5}
                }),
            ),
        ]);
    }
    let bullet_levels: Vec<Value> = (0..9).map(|_| json!({"font": "Inter"})).collect();
    for num_id in bullet_list_ids(&markdown) {
        commands.push(command("list.define", json!({"num": num_id, "apply": false, "levels": bullet_levels})));
    }
    commands.extend([
        select("MARKER-BC-TAIL"),
        command("layout.differentFirstPage", json!({"value": true})),
        command("text.delete", json!({})),
        command("review.language", json!({"lang": edition.language, "scope": "document"})),
        command("references.updateToc", json!({})),
        command("references.updateFields", json!({"all": true})),
    ]);
    if has_figures {
        commands.push(command("references.updateFigures", json!({})));
    }
    for (fig_num, visible_caption) in figure_bookmarks {
        let entry = format!("{} {}: {}", edition.labels.figure, fig_num, visible_caption);
        commands.extend([
            select(&entry),
            command("insert.link", json!({"bookmark": format!("_Fig{fig_num}")})),
            command("format.underline", json!({"value": false})),
            command("format.color", json!({"color": "2B47B5"})),
        ]);
    }
    (markdown, commands, tables, headings)
}

struct CoverLayout {
    eyebrow_before: f64,
    subtitle_after: f64,
    art_width: f64,
    credit_before: f64,
}

/// Conservative line-wrap count for `font_pt` Inter text inside `width_pt`.
fn estimate_wrapped_lines(text: &str, font_pt: f64, width_pt: f64) -> usize {
    let char_width = |ch: char| -> f64 {
        let factor = match ch {
            'i' | 'l' | 'I' | 'j' | 'f' | 'r' | 't' | '!' | '.' | ',' | ':' | ';' | '|' | ' ' => 0.36,
            'm' | 'w' | 'M' | 'W' | '—' | '@' => 0.90,
            c if c.is_uppercase() => 0.72,
            _ => 0.58,
        };
        factor * font_pt * 1.06
    };
    let space_w = char_width(' ');
    text.split('\n')
        .map(|para| {
            let trimmed = para.trim();
            if trimmed.is_empty() {
                return 1;
            }
            let mut lines = 1usize;
            let mut line_w = 0.0f64;
            for word in trimmed.split_whitespace() {
                let word_w: f64 = word.chars().map(&char_width).sum();
                if line_w == 0.0 {
                    if word_w > width_pt {
                        lines += ((word_w / width_pt).ceil() as usize).saturating_sub(1);
                        line_w = word_w % width_pt;
                        if line_w == 0.0 {
                            line_w = width_pt;
                        }
                    } else {
                        line_w = word_w;
                    }
                } else if line_w + space_w + word_w <= width_pt {
                    line_w += space_w + word_w;
                } else {
                    lines += 1;
                    if word_w > width_pt {
                        lines += ((word_w / width_pt).ceil() as usize).saturating_sub(1);
                        line_w = word_w % width_pt;
                        if line_w == 0.0 {
                            line_w = width_pt;
                        }
                    } else {
                        line_w = word_w;
                    }
                }
            }
            lines
        })
        .sum::<usize>()
        .max(1)
}

fn cover_art_aspect(cover: &Path) -> f64 {
    let Ok(bytes) = fs::read(cover) else {
        return COVER_ART_FALLBACK_ASPECT;
    };
    let Some((w, h)) = image_size(&bytes) else {
        return COVER_ART_FALLBACK_ASPECT;
    };
    if w == 0 || h == 0 {
        return COVER_ART_FALLBACK_ASPECT;
    }
    f64::from(h) / f64::from(w)
}

/// Computes cover spacing and (under long titles/subtitles) artwork width so `CoverCredit`
/// anchors near the bottom of page 1 without ever overflowing onto page 2.
fn cover_layout(edition: &Edition, cover_footer: &str) -> CoverLayout {
    let title_lines = estimate_wrapped_lines(&edition.title, 34.0, COVER_TEXT_WIDTH_PT) as f64;
    let subtitle_lines = estimate_wrapped_lines(&edition.subtitle, 14.0, COVER_TEXT_WIDTH_PT) as f64;
    let credit_lines = estimate_wrapped_lines(cover_footer, 9.0, COVER_TEXT_WIDTH_PT) as f64;
    let compressed = title_lines > 1.0 || subtitle_lines > 1.0;

    let eyebrow_before = if compressed {
        14.0
    } else if edition.cover.is_some() {
        24.0
    } else {
        48.0
    };
    let subtitle_after = if compressed { 12.0 } else { 20.0 };

    let eyebrow_h = eyebrow_before + 42.6;
    let title_h = 8.0 + title_lines * 39.5 + 10.0;
    let subtitle_h = subtitle_lines * 18.0 + subtitle_after + 14.25;
    let used_above = eyebrow_h + title_h + subtitle_h;
    let credit_h = 11.0 + credit_lines * 12.5;

    let (art_width, art_h) = if let Some(cover) = &edition.cover {
        let aspect = cover_art_aspect(cover);
        let overhead = 38.0;
        let max_art_img_h = (COVER_TARGET_BOTTOM_PT - used_above - credit_h - 14.0 - overhead).max(80.0 * aspect);
        let art_w = (max_art_img_h / aspect).clamp(80.0, COVER_WIDTH);
        (art_w, art_w * aspect + overhead)
    } else {
        (0.0, 0.0)
    };

    let credit_before = (COVER_TARGET_BOTTOM_PT - used_above - art_h - credit_h).max(12.0);
    CoverLayout {
        eyebrow_before,
        subtitle_after,
        art_width,
        credit_before,
    }
}

/// Anchors `BackMeta` toward the lower half/foot of the back cover without creating a second page.
fn back_meta_space_before(edition: &Edition, highlights: &[&str; 4], back_lines: &[String]) -> f64 {
    let title_lines = estimate_wrapped_lines(&edition.title, 26.0, COVER_TEXT_WIDTH_PT) as f64;
    let subtitle_lines = estimate_wrapped_lines(&edition.subtitle, 12.5, COVER_TEXT_WIDTH_PT) as f64;
    let blurb_lines = estimate_wrapped_lines(&edition.labels.back_blurb, 10.5, COVER_TEXT_WIDTH_PT) as f64;
    let hl_h: f64 = highlights
        .iter()
        .map(|h| estimate_wrapped_lines(h, 10.0, COVER_TEXT_WIDTH_PT - 10.0) as f64 * 14.0 + 7.0)
        .sum();
    let meta_lines: f64 = back_lines
        .iter()
        .map(|l| estimate_wrapped_lines(l, 9.0, COVER_TEXT_WIDTH_PT - 28.0) as f64)
        .sum();

    let eyebrow_h = 28.0 + 14.0 + 4.5 + 12.1 + 8.0;
    let title_h = 4.0 + title_lines * 31.0 + 6.0;
    let subtitle_h = subtitle_lines * 16.5 + 16.0 + 12.0;
    let blurb_h = 12.0 + blurb_lines * 16.0 + 16.0;
    let section_h = 14.0 + 15.0 + 8.0;
    let used_above = eyebrow_h + title_h + subtitle_h + blurb_h + section_h + hl_h;
    let meta_h = 24.0 + meta_lines * 12.0;
    (COVER_TARGET_BOTTOM_PT - used_above - meta_h).max(24.0)
}

fn figure_width(path: &Path) -> f64 {
    let Ok(bytes) = fs::read(path) else {
        return MAX_FIGURE_WIDTH;
    };
    let Some((w, h)) = image_size(&bytes) else {
        return MAX_FIGURE_WIDTH;
    };
    if w == 0 || h == 0 {
        return MAX_FIGURE_WIDTH;
    }
    let max_width = if w >= h.saturating_mul(4) { MAX_RIBBON_WIDTH } else { MAX_FIGURE_WIDTH };
    (MAX_FIGURE_HEIGHT * f64::from(w) / f64::from(h)).min(max_width)
}

fn image_size(bytes: &[u8]) -> Option<(u32, u32)> {
    const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() >= 24 && bytes.starts_with(PNG_SIG) && &bytes[12..16] == b"IHDR" {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return Some((w, h));
    }
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut i = 2;
    while i + 1 < bytes.len() {
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if matches!(marker, 0x00 | 0x01 | 0xD0..=0xD8) {
            continue;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if len < 2 || i + len > bytes.len() {
            break;
        }
        if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) && len >= 7 {
            let h = u32::from(u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]));
            let w = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
            return Some((w, h));
        }
        i += len;
    }
    None
}

fn mark_inline_code(line: &str, counter: &mut usize, commands: &mut Vec<Value>) -> String {
    mark_inline_code_styled(line, false, counter, commands)
}

fn mark_inline_code_styled(line: &str, on_header: bool, counter: &mut usize, commands: &mut Vec<Value>) -> String {
    if !line.contains('`') {
        return line.to_owned();
    }
    let mut out = String::with_capacity(line.len() + 16);
    let mut rest = line;
    while let Some(start) = rest.find('`') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('`') else {
            out.push('`');
            out.push_str(after);
            rest = "";
            break;
        };
        let code = &after[..end];
        if code.is_empty() {
            out.push_str("``");
        } else {
            *counter += 1;
            let marker = format!("MCODE{}Z", *counter);
            // Keep short chips unbreakable on spaces and internal hyphens using U+2060 word joiners rather than
            // U+2011 so `JetBrains Mono` renders the hyphen directly without triggering fallback fonts.
            let rendered_code = if code.chars().count() <= 32 {
                nonbreaking_code(code)
            } else {
                code.to_owned()
            };
            out.push_str(&marker);
            out.push('`');
            out.push_str(&rendered_code);
            out.push('`');
            // JetBrains Mono carries ⌘⇧⌥⌃ at fixed 600-em width so pairs like ⇧⌘/⌥⌘ touch;
            // Inter sets those Mac symbol shortcuts cleanly without adding a fallback font.
            let font = if code.chars().any(|c| matches!(c, '⌘' | '⇧' | '⌥' | '⌃')) {
                "Inter"
            } else {
                "JetBrains Mono"
            };
            let (color, shading, border_color) = if on_header {
                ("#FFFFFF", "#2B47B5", "#2B47B5")
            } else {
                ("#2B47B5", "#DDE3F8", "#E1E1E1")
            };
            commands.extend([
                json!({"command": "select.text", "params": {"text": format!("{marker}{rendered_code}")}}),
                json!({
                    "command": "format.set",
                    "params": {
                        "props": {
                            "font": font,
                            "size": 9.5,
                            "color": color,
                            "shading": shading,
                            "border": {"style": "single", "width": 0.5, "color": border_color},
                            "noProof": true
                        }
                    }
                }),
                json!({"command": "select.text", "params": {"text": marker}}),
                json!({"command": "text.delete", "params": {}}),
            ]);
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// Replaces spaces with NBSP and attaches U+2060 word joiners to adjacent non-dash/non-space
/// characters around ASCII hyphens and en dashes, keeping standalone `-`/`--` free of fallback-font triggers.
fn nonbreaking_code(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::with_capacity(code.len() + 8);
    let is_dash = |c: char| matches!(c, '-' | '\u{2013}');
    for (idx, &ch) in chars.iter().enumerate() {
        if ch == ' ' {
            out.push('\u{00A0}');
        } else if is_dash(ch) {
            let join_before = idx > 0 && !is_dash(chars[idx - 1]) && !chars[idx - 1].is_whitespace();
            let join_after = idx + 1 < chars.len() && !is_dash(chars[idx + 1]) && !chars[idx + 1].is_whitespace();
            if join_before {
                out.push('\u{2060}');
            }
            out.push(ch);
            if join_after {
                out.push('\u{2060}');
            }
        } else {
            out.push(ch);
        }
    }
    out
}

struct MarkdownListSummary {
    bullet_ids: Vec<usize>,
    total: usize,
}

/// Derives 1-based numbering IDs assigned by WordCraft's Markdown importer to bullet lists
/// alongside the total list count so `build()` can cross-check against `numbering.json`.
fn markdown_list_summary(markdown: &str) -> MarkdownListSummary {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Kind {
        Bullet,
        Decimal,
    }
    let mut bullet_ids = Vec::new();
    let mut total = 0usize;
    let mut in_fence = false;
    let mut prev: Option<Kind> = None;
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            prev = None;
            continue;
        }
        if in_fence || trimmed.is_empty() {
            continue;
        }
        let s = line.trim_start();
        let indent = line.len() - s.len();
        let kind = if s.starts_with("- ") || s.starts_with("* ") || s.starts_with("+ ") {
            Some(Kind::Bullet)
        } else if is_ordered_list_item(s) {
            Some(Kind::Decimal)
        } else {
            None
        };
        if let Some(k) = kind {
            if !(prev.is_some() && indent >= 2) && prev != Some(k) {
                total += 1;
                if k == Kind::Bullet {
                    bullet_ids.push(total);
                }
                prev = Some(k);
            }
        } else if !(prev.is_some() && indent >= 2) {
            prev = None;
        }
    }
    MarkdownListSummary { bullet_ids, total }
}

/// Returns 1-based numbering IDs assigned by WordCraft's Markdown importer to bullet lists so we
/// can override their default `Arial` bullet glyph font to `Inter` in place via `list.define`.
fn bullet_list_ids(markdown: &str) -> Vec<usize> {
    markdown_list_summary(markdown).bullet_ids
}

fn push_styled_blocks(markdown: &mut String, commands: &mut Vec<Value>, blocks: &[(&str, &str, &str)]) {
    for (marker, text, style) in blocks {
        markdown.push_str(&format!("{marker}\n\n"));
        commands.extend([
            json!({"command": "select.text", "params": {"text": marker}}),
            json!({"command": "text.insert", "params": {"text": text, "raw": true}}),
            json!({"command": "styles.apply", "params": {"style": style}}),
        ]);
    }
}

fn callout_parts(line: &str) -> Option<(&'static str, String)> {
    if let Some(rest) = line.strip_prefix("> ") {
        let style = if rest.starts_with("**Warning:") || rest.starts_with("**Aviso:") {
            "QuoteWarning"
        } else if rest.starts_with("**Tip:") || rest.starts_with("**Dica:") {
            "QuoteTip"
        } else {
            "Quote"
        };
        return Some((style, rest.to_owned()));
    }
    for (prefix, bold_prefix, style) in [
        ("Warning: ", "**Warning:** ", "QuoteWarning"),
        ("Aviso: ", "**Aviso:** ", "QuoteWarning"),
        ("Tip: ", "**Tip:** ", "QuoteTip"),
        ("Dica: ", "**Dica:** ", "QuoteTip"),
        ("Note: ", "**Note:** ", "Quote"),
        ("Nota: ", "**Nota:** ", "Quote"),
    ] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return Some((style, format!("{bold_prefix}{rest}")));
        }
    }
    None
}

fn is_ordered_list_item(line: &str) -> bool {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0 && matches!(line.as_bytes().get(digits..digits + 2), Some(b". ") | Some(b") "))
}

fn is_list_line(line: &str) -> bool {
    line.starts_with("- ") || line.starts_with("* ") || line.starts_with("+ ") || is_ordered_list_item(line)
}

fn is_plain_para_line(line: &str, in_references: bool) -> bool {
    !line.trim().is_empty()
        && !line.starts_with('#')
        && !line.starts_with('|')
        && !line.starts_with("```")
        && callout_parts(line).is_none()
        && text::figure(line).is_none()
        && !is_list_line(line)
        && !(in_references && line.starts_with('['))
}

#[derive(Default)]
struct FlowDirectives {
    break_lines: HashSet<usize>,
    break_table_row0: HashSet<usize>,
    keep_next_lines: HashSet<usize>,
    keep_lines_lines: HashSet<usize>,
    heading_count: usize,
}

fn para_flow_props(break_before: bool, keep_next: bool, keep_lines: bool, space_before: Option<f64>) -> Option<Value> {
    if !break_before && !keep_next && !keep_lines && space_before.is_none() {
        return None;
    }
    let mut map = serde_json::Map::new();
    if break_before {
        map.insert("pageBreakBefore".into(), json!(true));
    }
    if keep_next {
        map.insert("keepNext".into(), json!(true));
    }
    if keep_lines {
        map.insert("keepLines".into(), json!(true));
    }
    if let Some(sb) = space_before {
        map.insert("spaceBefore".into(), json!(sb));
    }
    Some(Value::Object(map))
}

/// Computes per-line flow directives (`pageBreakBefore` for deferred tables/headings, `keepNext` on
/// lead-ins and initial list items, and `keepLines`/`keepNext` on short post-heading intros).
fn chapter_flow_directives(
    chapter_text: &str,
    references_heading: &str,
    starting_table_num: usize,
    starting_heading_num: usize,
    deferred_tables: &BTreeSet<usize>,
    deferred_headings: &BTreeSet<usize>,
) -> FlowDirectives {
    let mut flow = FlowDirectives::default();
    let lines: Vec<&str> = chapter_text.lines().collect();
    let mut fence_flags = vec![false; lines.len()];
    let mut in_fence = false;
    for (idx, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            fence_flags[idx] = true;
        } else {
            fence_flags[idx] = in_fence;
        }
    }

    let mut table_num = starting_table_num;
    let mut heading_num = starting_heading_num;
    let mut in_table = false;
    let mut in_references = false;
    let mut last_heading: Option<usize> = None;
    let mut paras_since_heading = 0usize;
    let mut first_para_est = usize::MAX;
    let mut last_plain_para: Option<usize> = None;
    let mut prev_was_list = false;

    for (line_idx, &line) in lines.iter().enumerate() {
        if fence_flags[line_idx] {
            in_table = false;
            last_heading = None;
            last_plain_para = None;
            prev_was_list = false;
            continue;
        }
        if line.trim().is_empty() {
            in_table = false;
            continue;
        }
        if line.starts_with("# ") {
            in_references = false;
            in_table = false;
            last_heading = None;
            first_para_est = usize::MAX;
            last_plain_para = None;
            prev_was_list = false;
        } else if let Some(rest) = line.strip_prefix("## ") {
            in_references = rest == references_heading;
            heading_num += 1;
            flow.heading_count += 1;
            if deferred_headings.contains(&heading_num) {
                flow.break_lines.insert(line_idx);
            }
            in_table = false;
            last_heading = Some(line_idx);
            paras_since_heading = 0;
            first_para_est = usize::MAX;
            last_plain_para = None;
            prev_was_list = false;
        } else if line.starts_with("### ") {
            heading_num += 1;
            flow.heading_count += 1;
            if deferred_headings.contains(&heading_num) {
                flow.break_lines.insert(line_idx);
            }
            in_table = false;
            last_heading = Some(line_idx);
            paras_since_heading = 0;
            first_para_est = usize::MAX;
            last_plain_para = None;
            prev_was_list = false;
        } else if line.starts_with('#') {
            in_table = false;
            last_heading = None;
            first_para_est = usize::MAX;
            last_plain_para = None;
            prev_was_list = false;
        } else if line.starts_with('|') {
            if !in_table {
                table_num += 1;
                if deferred_tables.contains(&table_num) {
                    if let Some(heading_line) = last_heading.filter(|_| paras_since_heading <= 1 || (paras_since_heading == 2 && first_para_est <= 4))
                    {
                        flow.break_lines.insert(heading_line);
                    } else if let Some(para_line) = last_plain_para {
                        flow.break_lines.insert(para_line);
                    } else {
                        flow.break_table_row0.insert(table_num);
                    }
                }
                last_heading = None;
                last_plain_para = None;
            }
            in_table = true;
            prev_was_list = false;
        } else if is_list_line(line) {
            in_table = false;
            paras_since_heading += 1;
            last_heading = None;
            last_plain_para = None;
            let next_non_empty = lines
                .iter()
                .enumerate()
                .skip(line_idx + 1)
                .find(|&(j, l)| !fence_flags[j] && !l.trim().is_empty())
                .map(|(_, l)| *l);
            let est = estimate_wrapped_lines(&text::visible(line), 10.5, COVER_TEXT_WIDTH_PT);
            if (!prev_was_list && next_non_empty.is_some_and(is_list_line))
                || (line.trim_end().ends_with(':') && next_non_empty.is_some_and(|n| !n.starts_with('#')))
                || (paras_since_heading <= 3 && est <= 2 && next_non_empty.is_some_and(|n| !n.starts_with("# ")))
            {
                flow.keep_next_lines.insert(line_idx);
            }
            prev_was_list = true;
        } else if !is_plain_para_line(line, in_references) {
            in_table = false;
            paras_since_heading += 1;
            last_heading = None;
            last_plain_para = None;
            prev_was_list = false;
        } else {
            in_table = false;
            prev_was_list = false;
            paras_since_heading += 1;
            let est_lines = estimate_wrapped_lines(&text::visible(line), 10.5, COVER_TEXT_WIDTH_PT);
            if paras_since_heading == 1 {
                first_para_est = est_lines;
            }
            let next_block = lines
                .iter()
                .enumerate()
                .skip(line_idx + 1)
                .find(|&(j, l)| !fence_flags[j] && !l.trim().is_empty())
                .map(|(_, l)| *l);
            if let Some(next_line) = next_block {
                if is_list_line(next_line) || next_line.starts_with('|') || text::figure(next_line).is_some() {
                    flow.keep_next_lines.insert(line_idx);
                }
                if last_heading.is_some() && !in_references && !next_line.starts_with("# ") {
                    if paras_since_heading == 1 {
                        if est_lines <= 6 {
                            flow.keep_lines_lines.insert(line_idx);
                        }
                        if est_lines <= 4 {
                            flow.keep_next_lines.insert(line_idx);
                        }
                    } else if paras_since_heading == 2 && first_para_est <= 2 && est_lines <= 5 {
                        flow.keep_lines_lines.insert(line_idx);
                    }
                }
            }
            last_plain_para = Some(line_idx);
        }
    }
    flow
}

fn is_pdf_delim(b: u8) -> bool {
    b.is_ascii_whitespace() || matches!(b, b'/' | b'<' | b'>' | b'[' | b']' | b'(' | b')')
}

fn parse_stream_length(dict: &str) -> Option<usize> {
    let after_key = find_pdf_key(dict, "/Length")?;
    let mut tokens = dict[after_key..].split_whitespace();
    let len_tok = tokens.next()?;
    let second = tokens.next();
    let third = tokens.next();
    if second == Some("0") && third.is_some_and(|t| t.starts_with('R')) {
        return None;
    }
    len_tok.parse::<usize>().ok()
}

fn find_line_token(haystack: &[u8], token: &[u8]) -> Option<(usize, usize)> {
    let mut i = 0;
    while i + token.len() <= haystack.len() {
        let line_start = i == 0 || haystack[i - 1] == b'\n' || haystack[i - 1] == b'\r';
        if line_start && haystack[i..].starts_with(token) {
            let after = i + token.len();
            if haystack.get(after) == Some(&b'\n') {
                return Some((i, after + 1));
            }
            if haystack.get(after..after + 2) == Some(b"\r\n") {
                return Some((i, after + 2));
            }
            if after == haystack.len() {
                return Some((i, after));
            }
        }
        i += 1;
    }
    None
}

/// Parses indirect object dictionaries from an uncompressed-object-stream PDF.
fn parse_pdf_objects(pdf: &[u8]) -> HashMap<u32, String> {
    let mut objects = HashMap::new();
    let mut i = 0;
    while i < pdf.len() {
        let line_start = i == 0 || pdf[i - 1] == b'\n' || pdf[i - 1] == b'\r';
        if !line_start || !pdf[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < pdf.len() && pdf[j].is_ascii_digit() {
            j += 1;
        }
        let Ok(id_str) = std::str::from_utf8(&pdf[i..j]) else {
            i = j + 1;
            continue;
        };
        let Ok(id) = id_str.parse::<u32>() else {
            i = j + 1;
            continue;
        };
        let body_start = if pdf.get(j..).is_some_and(|r| r.starts_with(b" 0 obj\n")) {
            j + 7
        } else if pdf.get(j..).is_some_and(|r| r.starts_with(b" 0 obj\r\n")) {
            j + 8
        } else {
            i = j + 1;
            continue;
        };
        let stream_pos = find_line_token(&pdf[body_start..], b"stream");
        let endobj_pos = find_line_token(&pdf[body_start..], b"endobj");
        match (stream_pos, endobj_pos) {
            (Some((s_rel, payload_rel)), Some((e_rel, _))) if s_rel < e_rel => {
                let dict_str = String::from_utf8_lossy(&pdf[body_start..body_start + s_rel]).into_owned();
                let payload_start = body_start + payload_rel;
                let search_from = parse_stream_length(&dict_str)
                    .and_then(|len| payload_start.checked_add(len))
                    .filter(|&pos| pos <= pdf.len())
                    .unwrap_or(payload_start);
                let Some((_, endstream_after)) = find_line_token(&pdf[search_from..], b"endstream") else {
                    break;
                };
                let Some((_, endobj_after)) = find_line_token(&pdf[search_from + endstream_after..], b"endobj") else {
                    break;
                };
                objects.insert(id, dict_str);
                i = search_from + endstream_after + endobj_after;
            }
            (_, Some((e_rel, e_after))) => {
                objects.insert(id, String::from_utf8_lossy(&pdf[body_start..body_start + e_rel]).into_owned());
                i = body_start + e_after;
            }
            _ => break,
        }
    }
    objects
}

fn find_pdf_key(dict: &str, key: &str) -> Option<usize> {
    let bytes = dict.as_bytes();
    let mut start = 0;
    while let Some(rel) = dict[start..].find(key) {
        let idx = start + rel;
        let after = idx + key.len();
        let next = bytes.get(after).copied();
        if next.is_some_and(|b| b.is_ascii_whitespace() || b == b'[' || b == b'/') {
            return Some(after);
        }
        start = after;
    }
    None
}

fn has_pdf_name(dict: &str, key: &str, val: &str) -> bool {
    let Some(after_key) = find_pdf_key(dict, key) else {
        return false;
    };
    let rest = dict[after_key..].trim_start();
    let Some(after_val) = rest.strip_prefix(val) else {
        return false;
    };
    after_val.as_bytes().first().is_none_or(|b| is_pdf_delim(*b))
}

fn parse_pdf_refs(slice: &str) -> Vec<u32> {
    let tokens: Vec<&str> = slice.split_whitespace().collect();
    let mut refs = Vec::new();
    for win in tokens.windows(3) {
        if win[1] == "0" && win[2].starts_with('R') {
            if let Ok(id) = win[0].parse::<u32>() {
                refs.push(id);
            }
        }
    }
    refs
}

fn extract_array_or_single_refs(dict: &str, key: &str) -> Vec<u32> {
    let Some(after_key) = find_pdf_key(dict, key) else {
        return Vec::new();
    };
    let rest = dict[after_key..].trim_start();
    if let Some(inside) = rest.strip_prefix('[').and_then(|s| s.split(']').next()) {
        parse_pdf_refs(inside)
    } else {
        parse_pdf_refs(rest).into_iter().take(1).collect()
    }
}

fn extract_pg_ref(dict: &str) -> Option<u32> {
    let after_key = find_pdf_key(dict, "/Pg")?;
    parse_pdf_refs(&dict[after_key..]).into_iter().next()
}

fn collect_page_ids(oid: u32, objects: &HashMap<u32, String>, visited: &mut HashSet<u32>, out: &mut Vec<u32>) {
    if !visited.insert(oid) {
        return;
    }
    let Some(dict) = objects.get(&oid) else {
        return;
    };
    if has_pdf_name(dict, "/Type", "/Pages") {
        for kid in extract_array_or_single_refs(dict, "/Kids") {
            collect_page_ids(kid, objects, visited, out);
        }
    } else {
        out.push(oid);
    }
}

fn first_page_of(oid: u32, objects: &HashMap<u32, String>, page_num_by_id: &HashMap<u32, usize>, depth: usize) -> Option<usize> {
    if depth > 16 {
        return None;
    }
    let dict = objects.get(&oid)?;
    if let Some(pg_id) = extract_pg_ref(dict) {
        if let Some(&pno) = page_num_by_id.get(&pg_id) {
            return Some(pno);
        }
    }
    for child in extract_array_or_single_refs(dict, "/K") {
        if let Some(pno) = first_page_of(child, objects, page_num_by_id, depth + 1) {
            return Some(pno);
        }
    }
    None
}

fn mcid_count_of(oid: u32, objects: &HashMap<u32, String>, depth: usize) -> usize {
    if depth > 16 {
        return 0;
    }
    let Some(dict) = objects.get(&oid) else {
        return 0;
    };
    let Some(after_k) = find_pdf_key(dict, "/K") else {
        return 0;
    };
    let rest = dict[after_k..].trim_start();
    if let Some(inside) = rest.strip_prefix('[').and_then(|s| s.split(']').next()) {
        let refs = parse_pdf_refs(inside);
        if !refs.is_empty() {
            return refs.into_iter().map(|c| mcid_count_of(c, objects, depth + 1)).sum();
        }
        return inside.split_whitespace().filter(|tok| tok.chars().all(|c| c.is_ascii_digit())).count();
    }
    let refs = parse_pdf_refs(rest);
    if let Some(&child) = refs.first() {
        mcid_count_of(child, objects, depth + 1)
    } else if rest.split_whitespace().next().is_some_and(|t| t.chars().all(|c| c.is_ascii_digit())) {
        1
    } else {
        0
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StructKind {
    Chapter,
    Heading,
    Table,
    Figure,
    Body,
}

struct StructItem {
    kind: StructKind,
    page: Option<usize>,
    mcids: usize,
}

fn walk_struct_layout(
    oid: u32,
    objects: &HashMap<u32, String>,
    page_num_by_id: &HashMap<u32, usize>,
    visited: &mut HashSet<u32>,
    tables: &mut Vec<Vec<usize>>,
    items: &mut Vec<StructItem>,
) {
    if !visited.insert(oid) {
        return;
    }
    let Some(dict) = objects.get(&oid) else {
        return;
    };
    if has_pdf_name(dict, "/S", "/Table") {
        let row_pages: Vec<usize> = extract_array_or_single_refs(dict, "/K")
            .into_iter()
            .filter_map(|tr| first_page_of(tr, objects, page_num_by_id, 0))
            .collect();
        let page = row_pages.first().copied();
        tables.push(row_pages);
        items.push(StructItem {
            kind: StructKind::Table,
            page,
            mcids: 0,
        });
        return;
    }
    if has_pdf_name(dict, "/S", "/H1") {
        items.push(StructItem {
            kind: StructKind::Chapter,
            page: first_page_of(oid, objects, page_num_by_id, 0),
            mcids: 1,
        });
        return;
    }
    if has_pdf_name(dict, "/S", "/H2") || has_pdf_name(dict, "/S", "/H3") {
        items.push(StructItem {
            kind: StructKind::Heading,
            page: first_page_of(oid, objects, page_num_by_id, 0),
            mcids: 1,
        });
        return;
    }
    if has_pdf_name(dict, "/S", "/Figure") {
        items.push(StructItem {
            kind: StructKind::Figure,
            page: first_page_of(oid, objects, page_num_by_id, 0),
            mcids: 1,
        });
        return;
    }
    if has_pdf_name(dict, "/S", "/P") || has_pdf_name(dict, "/S", "/L") || has_pdf_name(dict, "/S", "/BlockQuote") {
        items.push(StructItem {
            kind: StructKind::Body,
            page: first_page_of(oid, objects, page_num_by_id, 0),
            mcids: mcid_count_of(oid, objects, 0),
        });
        return;
    }
    for child in extract_array_or_single_refs(dict, "/K") {
        walk_struct_layout(child, objects, page_num_by_id, visited, tables, items);
    }
}

struct PdfStructTree {
    objects: HashMap<u32, String>,
    struct_root: u32,
    page_num_by_id: HashMap<u32, usize>,
}

impl PdfStructTree {
    fn parse(pdf: &[u8]) -> Result<Self, String> {
        let objects = parse_pdf_objects(pdf);
        if objects.values().any(|d| has_pdf_name(d, "/Type", "/ObjStm")) {
            return Err("PDF uses compressed /ObjStm object streams, which are unsupported by PDF audit".into());
        }
        let pages_root = objects
            .iter()
            .find(|(_, d)| has_pdf_name(d, "/Type", "/Pages") && !d.contains("/Parent"))
            .map(|(&id, _)| id)
            .ok_or_else(|| "PDF is missing an uncompressed root /Pages object".to_owned())?;
        let struct_root = objects
            .iter()
            .find(|(_, d)| has_pdf_name(d, "/Type", "/StructTreeRoot"))
            .map(|(&id, _)| id)
            .ok_or_else(|| "PDF is missing /StructTreeRoot (untagged PDF)".to_owned())?;
        let mut page_ids = Vec::new();
        collect_page_ids(pages_root, &objects, &mut HashSet::new(), &mut page_ids);
        if page_ids.is_empty() {
            return Err("PDF /Pages tree yielded zero page objects".into());
        }
        let page_num_by_id = page_ids.into_iter().enumerate().map(|(idx, id)| (id, idx + 1)).collect();
        Ok(Self {
            objects,
            struct_root,
            page_num_by_id,
        })
    }
}

#[derive(Debug)]
struct PdfTableAudit {
    table_count: usize,
    heading_count: usize,
    short_starts: Vec<usize>,
    short_headings: Vec<usize>,
}

/// Inspects a tagged PDF's `/StructTreeRoot` and returns total `/S/Table` and `/S/H2`+`/S/H3` counts,
/// 1-based indices of multi-page tables whose first page holds `<= header + 1 row`, and 1-based
/// indices of headings stranded at a page foot with `<= 3` MCIDs before continuing on the next page.
fn audit_pdf_tables(pdf: &[u8]) -> Result<PdfTableAudit, String> {
    let tree = PdfStructTree::parse(pdf)?;
    let mut tables = Vec::new();
    let mut items = Vec::new();
    walk_struct_layout(
        tree.struct_root,
        &tree.objects,
        &tree.page_num_by_id,
        &mut HashSet::new(),
        &mut tables,
        &mut items,
    );
    let mut short_starts = Vec::new();
    for (idx, row_pages) in tables.iter().enumerate() {
        let Some(&first) = row_pages.first() else {
            return Err(format!("PDF /Table {} had zero /TR rows with a resolved /Pg page", idx + 1));
        };
        let spans_pages = row_pages.iter().any(|&p| p != first);
        let rows_on_first = row_pages.iter().filter(|&&p| p == first).count();
        if spans_pages && rows_on_first <= 2 {
            short_starts.push(idx + 1);
        }
    }
    let mut heading_count = 0usize;
    let mut short_headings = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if item.kind != StructKind::Heading {
            continue;
        }
        heading_count += 1;
        let Some(h_pg) = item.page else { continue };
        let mut same_page_mcids = 0usize;
        let mut visual_block_on_page = false;
        let mut next_after_page = None;
        for nxt in &items[i + 1..] {
            if nxt.page == Some(h_pg) {
                match nxt.kind {
                    StructKind::Body => same_page_mcids += nxt.mcids,
                    StructKind::Table | StructKind::Figure | StructKind::Heading | StructKind::Chapter => {
                        visual_block_on_page = true;
                        break;
                    }
                }
            } else {
                next_after_page = Some(nxt.kind);
                break;
            }
        }
        if !visual_block_on_page && same_page_mcids <= 3 && matches!(next_after_page, Some(kind) if kind != StructKind::Chapter) {
            short_headings.push(heading_count);
        }
    }
    Ok(PdfTableAudit {
        table_count: tables.len(),
        heading_count,
        short_starts,
        short_headings,
    })
}

#[derive(Clone, Copy)]
enum OutlineTag {
    H1(Option<usize>),
    H2(Option<usize>),
    Figure(Option<usize>),
    Para(Option<usize>),
}

fn walk_struct_outline(oid: u32, tree: &PdfStructTree, visited: &mut HashSet<u32>, out: &mut Vec<OutlineTag>) {
    if !visited.insert(oid) {
        return;
    }
    let Some(dict) = tree.objects.get(&oid) else {
        return;
    };
    let tag = if has_pdf_name(dict, "/S", "/H1") {
        Some(OutlineTag::H1(first_page_of(oid, &tree.objects, &tree.page_num_by_id, 0)))
    } else if has_pdf_name(dict, "/S", "/H2") {
        Some(OutlineTag::H2(first_page_of(oid, &tree.objects, &tree.page_num_by_id, 0)))
    } else if has_pdf_name(dict, "/S", "/Figure") {
        Some(OutlineTag::Figure(first_page_of(oid, &tree.objects, &tree.page_num_by_id, 0)))
    } else if has_pdf_name(dict, "/S", "/P") {
        Some(OutlineTag::Para(first_page_of(oid, &tree.objects, &tree.page_num_by_id, 0)))
    } else {
        None
    };
    if let Some(t) = tag {
        out.push(t);
    }
    for child in extract_array_or_single_refs(dict, "/K") {
        walk_struct_outline(child, tree, visited, out);
    }
}

#[derive(Debug)]
struct PdfOutline {
    headings: Vec<(u8, usize)>,
    caption_pages: Vec<usize>,
}

/// Extracts `(level, pdf_page)` headings and chapter caption PDF pages from `/StructTreeRoot`.
fn extract_pdf_outline(tree: &PdfStructTree) -> Result<PdfOutline, String> {
    let mut tags = Vec::new();
    walk_struct_outline(tree.struct_root, tree, &mut HashSet::new(), &mut tags);
    let mut headings = Vec::new();
    for tag in &tags {
        match *tag {
            OutlineTag::H1(Some(p)) => headings.push((1, p)),
            OutlineTag::H2(Some(p)) => headings.push((2, p)),
            OutlineTag::H1(None) | OutlineTag::H2(None) => return Err("PDF heading lacked a resolved /Pg page".into()),
            OutlineTag::Figure(_) | OutlineTag::Para(_) => {}
        }
    }
    let ch1_pdf_page = headings
        .iter()
        .find(|&&(lvl, _)| lvl == 1)
        .map(|&(_, pg)| pg)
        .ok_or_else(|| "PDF /StructTreeRoot has no /H1 chapter heading".to_owned())?;
    let mut caption_pages = Vec::new();
    for (idx, tag) in tags.iter().enumerate() {
        let OutlineTag::Figure(fig_opt) = *tag else {
            continue;
        };
        let fig_pg = fig_opt.ok_or_else(|| "PDF /Figure lacked a resolved /Pg page".to_owned())?;
        if fig_pg < ch1_pdf_page {
            continue;
        }
        let cap_pg = match tags.get(idx + 1).copied() {
            Some(OutlineTag::Para(Some(p))) => p,
            _ => return Err(format!("PDF /Figure on page {fig_pg} was not immediately followed by a /P caption")),
        };
        caption_pages.push(cap_pg);
    }
    Ok(PdfOutline { headings, caption_pages })
}

#[derive(Debug, PartialEq, Eq)]
struct ListedEntry {
    level: u8,
    label: String,
    page: usize,
}

#[derive(Debug, Default)]
struct ListedNavigation {
    toc: Vec<ListedEntry>,
    lof: Vec<ListedEntry>,
}

fn has_right_dot_tab(block: &Value) -> bool {
    block["props"]["tabs"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|tab| tab["align"] == "right" && tab["leader"] == "dot")
}

fn extract_listed_page(block: &Value) -> Option<usize> {
    let field_page = |only_pageref: bool| {
        block["objects"].as_array().into_iter().flatten().find_map(|obj| {
            if obj["type"] != "field" {
                return None;
            }
            let is_pageref = obj["instr"].as_str().is_some_and(|s| s.trim_start().starts_with("PAGEREF"));
            if only_pageref && !is_pageref {
                return None;
            }
            obj["result"].as_str().and_then(|s| s.trim().parse::<usize>().ok())
        })
    };
    if let Some(p) = field_page(true).or_else(|| field_page(false)) {
        return Some(p);
    }
    let clean = block["text"].as_str().unwrap_or_default().replace('\u{fffc}', "");
    let (_, page_str) = clean.rsplit_once('\t')?;
    page_str.trim().parse::<usize>().ok()
}

fn extract_entry_label(block: &Value) -> String {
    block["text"]
        .as_str()
        .unwrap_or_default()
        .replace('\u{fffc}', "")
        .split('\t')
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn parse_doc_listed_entries(doc: &Value) -> Result<ListedNavigation, String> {
    let mut nav = ListedNavigation::default();
    for block in doc["body"].as_array().into_iter().flatten() {
        if block["kind"] != "para" {
            continue;
        }
        let style = block["props"]["style"].as_str().unwrap_or_default();
        let level = match style {
            "TOC1" => 1,
            "TOC2" => 2,
            "ListEntry" => 0,
            _ => continue,
        };
        let label = extract_entry_label(block);
        if !has_right_dot_tab(block) {
            return Err(format!("{style} entry `{label}` is missing a right-aligned dot-leader tab stop"));
        }
        let page = extract_listed_page(block).ok_or_else(|| format!("{style} entry `{label}` is missing a numeric page number"))?;
        let entry = ListedEntry { level, label, page };
        if level == 0 {
            nav.lof.push(entry);
        } else {
            nav.toc.push(entry);
        }
    }
    Ok(nav)
}

fn compare_listed_vs_pdf_pages(
    edition_name: &str,
    listed: &ListedNavigation,
    pdf_headings: &[(u8, usize)],
    pdf_captions: &[usize],
) -> Result<(), String> {
    let ch1_pdf_page = pdf_headings
        .iter()
        .find(|&&(lvl, _)| lvl == 1)
        .map(|&(_, pg)| pg)
        .ok_or_else(|| format!("{edition_name}: PDF /StructTreeRoot has no /H1 chapter heading"))?;
    let arabic_page = |pdf_pg: usize| -> Result<usize, String> {
        pdf_pg
            .checked_sub(ch1_pdf_page - 1)
            .filter(|&p| p >= 1)
            .ok_or_else(|| format!("{edition_name}: PDF page {pdf_pg} precedes chapter 1 (PDF p. {ch1_pdf_page})"))
    };
    if listed.toc.len() != pdf_headings.len() {
        return Err(format!(
            "{edition_name}: Contents has {} entries but rendered PDF has {} H1/H2 headings",
            listed.toc.len(),
            pdf_headings.len()
        ));
    }
    for (entry, &(pdf_lvl, pdf_pg)) in listed.toc.iter().zip(pdf_headings) {
        if entry.level != pdf_lvl {
            return Err(format!(
                "{edition_name}: Contents entry `{}` has level {} but PDF has H{pdf_lvl}",
                entry.label, entry.level
            ));
        }
        let actual = arabic_page(pdf_pg)?;
        if entry.page != actual {
            return Err(format!(
                "{edition_name}: Contents mismatch for `{}`: listed p. {}, rendered PDF p. {actual}",
                entry.label, entry.page
            ));
        }
    }
    if listed.lof.len() != pdf_captions.len() {
        return Err(format!(
            "{edition_name}: List of Figures has {} entries but rendered PDF has {} chapter figure captions",
            listed.lof.len(),
            pdf_captions.len()
        ));
    }
    for (entry, &cap_pdf_pg) in listed.lof.iter().zip(pdf_captions) {
        let actual = arabic_page(cap_pdf_pg)?;
        if entry.page != actual {
            return Err(format!(
                "{edition_name}: List of Figures mismatch for `{}`: listed p. {}, rendered PDF p. {actual}",
                entry.label, entry.page
            ));
        }
    }
    Ok(())
}

/// Fails loudly if derived bullet list IDs drift from the numbering tables WordCraft built
/// (for instance leaving an `Arial` bullet level or overwriting an ordered list with `Inter`).
fn audit_bullet_numbering(edition_name: &str, doc: &Value, expected_lists: usize) -> Result<(), String> {
    let numbering = doc
        .get("numbering")
        .ok_or_else(|| format!("{edition_name}: missing numbering object in audit dump"))?;
    let nums = numbering
        .get("nums")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{edition_name}: missing numbering.nums array in audit dump"))?;
    if nums.len() != expected_lists {
        return Err(format!(
            "{edition_name}: derived {expected_lists} Markdown lists but WordCraft built {} numbering entries",
            nums.len()
        ));
    }
    let abstracts = numbering
        .get("abstracts")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{edition_name}: missing numbering.abstracts array in audit dump"))?;
    for num in nums {
        let num_id = num.get("id").and_then(Value::as_u64).unwrap_or(0);
        let abstract_id = num
            .get("abstractId")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("{edition_name}: numbering entry {num_id} missing abstractId"))?;
        let abs = abstracts
            .iter()
            .find(|a| a.get("id").and_then(Value::as_u64) == Some(abstract_id))
            .ok_or_else(|| format!("{edition_name}: missing abstractId {abstract_id} for numId {num_id}"))?;
        let levels = abs
            .get("levels")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("{edition_name}: missing levels for abstractId {abstract_id}"))?;
        let top_fmt = levels.first().and_then(|l| l.get("format")).and_then(Value::as_str);
        for (idx, lvl) in levels.iter().enumerate() {
            let fmt = lvl.get("format").and_then(Value::as_str);
            let font = lvl.get("chr").and_then(|c| c.get("font")).and_then(Value::as_str);
            if fmt == Some("bullet") && font != Some("Inter") {
                return Err(format!(
                    "{edition_name}: bullet numbering numId={num_id} level {idx} uses {font:?} instead of `Inter`"
                ));
            }
            if top_fmt != Some("bullet") && font == Some("Inter") {
                return Err(format!(
                    "{edition_name}: ordered numbering numId={num_id} level {idx} was overwritten with `Inter`"
                ));
            }
        }
    }
    Ok(())
}

/// Verifies that every page number listed in Contents and List of Figures matches its actual
/// heading or figure caption page in the rendered PDF, and that entries keep dot-leader tabs.
fn audit_page_numbers(
    edition: &Edition,
    wordcraft: &WordCraft,
    docx: &Path,
    pdf: &[u8],
    dump_path: &Path,
    expected_lists: usize,
) -> Result<(), String> {
    let raw = wordcraft
        .run(&["convert", &docx.to_string_lossy(), &dump_path.to_string_lossy()])
        .and_then(|_| fs::read_to_string(dump_path).map_err(|e| format!("{}: {e}", dump_path.display())));
    let _ = fs::remove_file(dump_path);
    let doc: Value = serde_json::from_str(&raw?).map_err(|e| format!("{}: {e}", dump_path.display()))?;
    audit_bullet_numbering(&edition.file_name, &doc, expected_lists)?;
    let listed = parse_doc_listed_entries(&doc)?;
    let tree = PdfStructTree::parse(pdf)?;
    let outline = extract_pdf_outline(&tree)?;
    compare_listed_vs_pdf_pages(&edition.file_name, &listed, &outline.headings, &outline.caption_pages)?;
    println!(
        "{}: Contents ({}) and List of Figures ({}) match rendered PDF",
        edition.file_name,
        listed.toc.len(),
        listed.lof.len()
    );
    Ok(())
}

/// Validates PDF-to-Markdown table/heading alignment and advances deferral sets; returns `Ok(true)` once converged.
fn next_deferral_step(
    edition_name: &str,
    expected_tables: usize,
    expected_headings: usize,
    audit: &PdfTableAudit,
    deferred_tables: &mut BTreeSet<usize>,
    deferred_headings: &mut BTreeSet<usize>,
) -> Result<bool, String> {
    if audit.table_count != expected_tables {
        return Err(format!(
            "{edition_name}: expected {expected_tables} PDF tables in /StructTreeRoot, found {}",
            audit.table_count
        ));
    }
    if expected_headings > 0 && audit.heading_count != expected_headings {
        return Err(format!(
            "{edition_name}: expected {expected_headings} PDF H2/H3 headings in /StructTreeRoot, found {}",
            audit.heading_count
        ));
    }
    if audit.short_starts.is_empty() && audit.short_headings.is_empty() {
        return Ok(true);
    }
    let added_tables = audit.short_starts.iter().filter(|t| deferred_tables.insert(**t)).count();
    let added_headings = audit.short_headings.iter().filter(|h| deferred_headings.insert(**h)).count();
    if added_tables + added_headings == 0 {
        return Err(format!(
            "{edition_name}: layout deferral stalled on short-start tables {:?} and short headings {:?}",
            audit.short_starts, audit.short_headings
        ));
    }
    Ok(false)
}

/// Fails if the built docx contains any missing-illustration notice ("Illustration to come" or its translation).
pub fn forbid_missing_notices(edition: &Edition, wordcraft: &WordCraft, docx: &Path) -> Result<(), String> {
    let built = text::one_spaced(&wordcraft.run(&["text", &docx.to_string_lossy()])?);
    for needle in [edition.labels.missing.as_str(), "Illustration to come"] {
        if built.contains(needle) {
            return Err(format!(
                "{}: release build contains missing-illustration notice `{needle}`",
                edition.file_name
            ));
        }
    }
    Ok(())
}

/// Fails unless every piece of the sources is in the built book, in order, and no marker is left.
fn nothing_lost(edition: &Edition, built: &str) -> Result<(), String> {
    let built = text::one_spaced(&built.replace('\u{2060}', "").replace('\u{2011}', "-"));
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
            .any(|b| b["style"] == "TOC1" && b["text"].as_str().is_some_and(|t| t == "1. First chapter\t1")));
        assert!(blocks
            .iter()
            .any(|b| b["style"] == "TOC1" && b["text"].as_str().is_some_and(|t| t.starts_with("2. Second chapter\t"))));
        assert!(blocks.iter().any(|b| b["style"] == "TOCHeading" && b["text"] == "List of Figures"));
        assert!(blocks
            .iter()
            .any(|b| b["style"] == "ListEntry" && b["text"].as_str().is_some_and(|t| t.starts_with("Figure 1: ") && t.ends_with("\t1"))));
        assert!(blocks.iter().any(|b| b["style"] == "Quote"));
        assert!(blocks.iter().any(|b| b["style"] == "QuoteTip"));
        assert!(blocks.iter().any(|b| b["style"] == "QuoteWarning"));
        assert!(
            !blocks
                .iter()
                .any(|b| b["style"] == "TOCHeading" && b["text"].as_str().is_some_and(|t| t.is_empty())),
            "List of Figures must not leave an empty TOCHeading paragraph"
        );
        assert!(blocks.iter().any(|b| b["style"] == "CoverEyebrow"));
        assert!(blocks.iter().any(|b| {
            b["style"] == "CoverCredit"
                && b["text"]
                    .as_str()
                    .is_some_and(|t| t.contains(&edition.wordcraft_version) && t.contains(&edition.credit))
        }));
        assert!(blocks.iter().any(|b| b["style"] == "FrontHeading"));
        assert!(blocks.iter().any(|b| b["style"] == "CatalogBox"));
        assert!(blocks.iter().any(|b| b["style"] == "BackEyebrow"));
        assert!(blocks.iter().any(|b| b["style"] == "BackTitle"));
        assert!(blocks.iter().any(|b| {
            b["style"] == "BackMeta"
                && b["text"]
                    .as_str()
                    .is_some_and(|t| t.contains(&edition.publication.authors) && t.contains(&edition.credit))
        }));

        let flat_xml = dist.join("fixture.xml");
        wordcraft.run(&["convert", &docx.to_string_lossy(), &flat_xml.to_string_lossy()]).unwrap();
        let xml = fs::read_to_string(&flat_xml).unwrap();
        let styles_xml = xml
            .split("pkg:name=\"/word/styles.xml\"")
            .nth(1)
            .and_then(|rest| rest.split("</pkg:part>").next())
            .unwrap();
        let style_block = |style_id: &str| {
            styles_xml
                .split(&format!("w:styleId=\"{style_id}\""))
                .nth(1)
                .and_then(|rest| rest.split("</w:style>").next())
                .unwrap_or_else(|| panic!("missing style {style_id}"))
        };
        for style_id in ["Normal", "Title", "Heading1", "Heading2", "Heading3"] {
            let block = style_block(style_id);
            assert!(block.contains("w:ascii=\"Inter\""), "{style_id} must pin Inter: {block}");
        }
        assert!(style_block("Normal").contains("<w:widowControl/>"), "Normal must enable widowControl");
        for style_id in ["Heading1", "Heading2", "Heading3", "FrontHeading", "FrontSubheading"] {
            let block = style_block(style_id);
            assert!(block.contains("<w:keepNext/>"), "{style_id} must enable keepNext: {block}");
            assert!(block.contains("<w:keepLines/>"), "{style_id} must enable keepLines: {block}");
        }
        for style_id in ["Quote", "QuoteTip", "QuoteWarning", "FrontBox", "CatalogBox"] {
            let block = style_block(style_id);
            assert!(block.contains("<w:keepLines/>"), "{style_id} must enable keepLines: {block}");
        }
        let settings_xml = xml
            .split("pkg:name=\"/word/settings.xml\"")
            .nth(1)
            .and_then(|rest| rest.split("</pkg:part>").next())
            .unwrap();
        assert!(settings_xml.contains("<w:autoHyphenation/>"), "hyphenation must be enabled");

        assert!(xml.contains("w:styleId=\"WordCraftBookTable\""), "custom table style must be defined");
        assert!(
            xml.contains("w:fill=\"3B5BDB\"") && xml.contains("w:fill=\"EEF2FC\""),
            "table style must use official palette"
        );
        assert!(
            xml.contains("w:styleId=\"Hyperlink\"") && xml.contains("w:color w:val=\"2B47B5\""),
            "Hyperlink must use #2B47B5"
        );
        let list_entry_style = styles_xml
            .split("w:styleId=\"ListEntry\"")
            .nth(1)
            .and_then(|rest| rest.split("</w:style>").next())
            .unwrap();
        let right_dxa = list_entry_style
            .split("w:right=\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        assert!(
            right_dxa >= 600,
            "ListEntry must keep >= 30pt right indent for dot leaders on wrapped lines (got {right_dxa} dxa): {list_entry_style}"
        );
        let numbering_xml = xml
            .split("pkg:name=\"/word/numbering.xml\"")
            .nth(1)
            .and_then(|rest| rest.split("</pkg:part>").next())
            .unwrap();
        assert!(
            !numbering_xml.contains("\"Arial\""),
            "bullet lists must use Inter instead of Arial: {numbering_xml}"
        );
        let doc_xml = xml
            .split("pkg:name=\"/word/document.xml\"")
            .nth(1)
            .and_then(|rest| rest.split("</pkg:part>").next())
            .unwrap();
        assert!(
            doc_xml.contains("<w:tblW w:w=\"5000\" w:type=\"pct\"/>"),
            "tables must fill 100% text width"
        );
        assert!(doc_xml.contains("w:color w:val=\"FFFFFF\""), "table header rows must carry white text");
        assert!(doc_xml.contains("<w:tblCellMar>"), "tables must carry explicit cell padding");
        let table_count = with("type", "table");
        let total_rows: usize = blocks
            .iter()
            .filter(|b| b["type"] == "table")
            .map(|b| b["rows"].as_u64().unwrap() as usize)
            .sum();
        assert_eq!(xml.matches("<w:tblHeader").count(), table_count);
        assert_eq!(xml.matches("<w:cantSplit").count(), total_rows);
        let sections = inspected["sections"].as_array().unwrap();
        let expected_sections = 3 + book.chapters.len();
        assert_eq!(sections.len(), expected_sections, "expected cover + front matter + chapters + back cover");
        assert_eq!(sections[0]["props"]["titlePage"], true);
        assert_eq!(sections[1]["props"]["titlePage"], false);
        assert!(!sections[1]["props"]["headers"]["default"].is_null());
        assert!(!sections[1]["props"]["footers"]["default"].is_null());
        assert!(sections[1]["props"]["headers"]["first"].is_null());
        assert!(sections[1]["props"]["footers"]["first"].is_null());
        assert_eq!(sections[1]["props"]["pageNumFormat"], "lowerRoman");
        assert_eq!(sections[1]["props"]["pageNumStart"], 1);
        assert_eq!(sections[2]["props"]["titlePage"], true);
        assert_eq!(sections[2]["props"]["pageNumFormat"], "decimal");
        assert_eq!(sections[2]["props"]["pageNumStart"], 1);
        for sec in &sections[3..] {
            assert_eq!(sec["props"]["titlePage"], true);
            assert!(sec["props"]["headers"]["first"].is_null());
            assert!(sec["props"]["footers"]["first"].is_null());
        }

        // Partly translated: `build` itself checks that the translated and the English text are all there.
        let docx = build(&Edition::translated(&book, "pt-br").unwrap(), &wordcraft, &dist).unwrap();
        let text = wordcraft.run(&["text", &docx.to_string_lossy()]).unwrap();
        for piece in [
            "Autoria e Editoração",
            "Ficha Catalográfica (Modelo)",
            "batistalucasv",
            "https://github.com/storytold/wordcraft",
            "https://craft.wiki/",
            "Como Ler Este Livro",
            "Sumário",
            "Lista de Figuras",
            "Primeiro capítulo",
            "Figura 1",
            "Ilustração a incluir: Um quadrado que falta",
            "Second chapter",
            "O Que Você Vai Aprender",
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

    #[test]
    fn script_accents_chapter_numbers_and_warning_callouts() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let mut edition = Edition::english(&Book::load(&fixture).unwrap()).unwrap();
        edition.chapters[0]
            .text
            .push_str("\n> **Warning:** Keep a copy.\n\n> **Tip:** Press Ctrl+S.\n");
        let (markdown, commands) = script(&edition);
        assert!(markdown.contains("# MARKER-CH-1-END1. First chapter"));
        assert!(markdown.contains("> MARKER-CALLOUT-1-END **Note:** A note"));
        assert!(markdown.contains("> MARKER-CALLOUT-3-END **Warning:** Keep a copy."));
        assert!(markdown.contains("> MARKER-CALLOUT-4-END **Tip:** Press Ctrl+S."));
        let has_cmd = |id: &str, needle: &str| commands.iter().any(|c| c["command"] == id && c.to_string().contains(needle));
        assert!(has_cmd("format.color", "2B47B5"));
        assert!(has_cmd("styles.apply", "QuoteWarning"));
        assert!(has_cmd("styles.apply", "QuoteTip"));
        assert!(has_cmd("table.style", "WordCraftBookTable"));
        assert!(has_cmd("table.cellMargins", "\"top\":4.5"));
        assert!(has_cmd("table.newStyle", "3B5BDB"));
        assert!(has_cmd("table.newStyle", "E1E1E1"));
        assert!(has_cmd("table.properties", "\"headerRow\":true"));
        assert!(has_cmd("table.properties", "\"allowBreak\":false"));
        assert!(!commands.iter().any(|c| c["command"] == "table.repeatHeader"));
        assert!(has_cmd("layout.hyphenation", "true"));
        assert!(has_cmd("styles.modify", "\"font\":\"Inter\""));
        assert!(has_cmd("para.set", "\"align\":\"left\""));
        assert!(has_cmd("insert.header", &edition.title));
    }

    #[test]
    fn script_inserts_cover_artwork_when_present() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let mut edition = Edition::english(&Book::load(&fixture).unwrap()).unwrap();
        edition.cover = Some(fixture.join("cover.png"));
        let (markdown, commands) = script(&edition);
        assert!(markdown.contains("MARKER-COVER"));
        assert!(commands
            .iter()
            .any(|c| c["command"] == "insert.picture" && c.to_string().contains("cover.png")));
        assert!(commands
            .iter()
            .any(|c| c["command"] == "styles.apply" && c["params"]["style"] == "CoverArt"));
    }

    #[test]
    fn cover_layout_anchors_credit_on_page_one_under_long_title_and_subtitle() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture = manifest.join("tests/fixture");
        let book = Book::load(&fixture).unwrap();
        let wordcraft = WordCraft::find(&book.config.wordcraft.version).unwrap();
        let cover_asset = manifest.join("../assets/cover.png");
        let mut base = Edition::english(&book).unwrap();
        base.cover = cover_asset.exists().then_some(cover_asset.clone());
        let base_layout = cover_layout(&base, &base.cover_footer());

        let mut stress = Edition::english(&book).unwrap();
        stress.cover = cover_asset.exists().then_some(cover_asset);
        stress.title = "The Comprehensive WordCraft Reference Manual and Editorial Production Field Guide".into();
        stress.subtitle = "An exhaustive step-by-step walkthrough covering every ribbon tab, typographic token, multi-section layout, mail merge rule, automation CLI script, and collaborative workflow".into();
        let stress_layout = cover_layout(&stress, &stress.cover_footer());
        assert!(
            stress_layout.credit_before < base_layout.credit_before && stress_layout.credit_before >= 12.0,
            "long title/subtitle must shrink CoverCredit spacing rather than overflow"
        );
        assert!(
            stress_layout.art_width <= base_layout.art_width,
            "cover art width must tighten if needed to keep credit on page 1"
        );

        let dist = env::temp_dir().join(format!("wordcraft-book-cover-stress-{}", std::process::id()));
        build(&stress, &wordcraft, &dist).unwrap();
        let pdf = dist.join(format!("{}.pdf", stress.file_name));
        if let Ok(out) = Command::new("pdftotext").arg(&pdf).arg("-").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let pages: Vec<&str> = text.split('\u{000c}').collect();
                assert!(pages[0].contains(&stress.credit), "cover credit spilled off page 1:\n{}", pages[0]);
                assert!(
                    pages[1].contains(&stress.labels.authorship_heading),
                    "expected Front Matter immediately on page 2, got:\n{}",
                    pages[1]
                );
            }
        }
    }

    #[test]
    fn mark_inline_code_preserves_backticks_and_styles_pills() {
        let mut counter = 0;
        let mut commands = Vec::new();
        let line = "See `*logs/wordcraft.log*` and `` `Ctrl+S` in tools.";
        let marked = mark_inline_code(line, &mut counter, &mut commands);
        assert_eq!(marked, "See MCODE1Z`*logs/wordcraft.log*` and `` MCODE2Z`Ctrl+S` in tools.");
        assert_eq!(counter, 2);
        assert_eq!(commands.len(), 8);
        assert_eq!(commands[0]["params"]["text"], "MCODE1Z*logs/wordcraft.log*");
        assert_eq!(commands[1]["command"], "format.set");
        assert_eq!(commands[1]["params"]["props"]["font"], "JetBrains Mono");
        assert_eq!(commands[1]["params"]["props"]["shading"], "#DDE3F8");
        assert_eq!(commands[2]["params"]["text"], "MCODE1Z");
        assert_eq!(commands[3]["command"], "text.delete");

        let mut mac_cmds = Vec::new();
        mark_inline_code("Press `⇧⌘N` now.", &mut counter, &mut mac_cmds);
        assert_eq!(mac_cmds[1]["params"]["props"]["font"], "Inter");

        let mut flow_cmds = Vec::new();
        let chip_line =
            "Use `-`, `--flag`, `Ctrl+Shift-P`, `Ctrl+Alt+1–3` or `Save As Dialog` instead of `very-long-command-or-menu-path-that-wraps`.";
        let chip_marked = mark_inline_code(chip_line, &mut counter, &mut flow_cmds);
        assert!(chip_marked.contains("`-`"), "{chip_marked}");
        assert!(chip_marked.contains("`--\u{2060}flag`"), "{chip_marked}");
        assert!(chip_marked.contains("`Ctrl+Shift\u{2060}-\u{2060}P`"), "{chip_marked}");
        assert!(chip_marked.contains("`Ctrl+Alt+1\u{2060}–\u{2060}3`"), "{chip_marked}");
        assert!(chip_marked.contains("`Save\u{00A0}As\u{00A0}Dialog`"), "{chip_marked}");
        assert!(chip_marked.contains("`very-long-command-or-menu-path-that-wraps`"), "{chip_marked}");
        assert!(!chip_marked.contains('\u{2011}'), "{chip_marked}");

        let mut hdr_cmds = Vec::new();
        mark_inline_code_styled("Header `Normal.dotx` | B", true, &mut counter, &mut hdr_cmds);
        assert_eq!(hdr_cmds[1]["params"]["props"]["color"], "#FFFFFF");
        assert_eq!(hdr_cmds[1]["params"]["props"]["shading"], "#2B47B5");
    }

    #[test]
    fn bullet_list_ids_tracks_markdown_lists_across_fences_blanks_and_sublists() {
        let md = "1. Ord\n2) Ord2\n\n- B1\n\n- Loose B1\n  1. Ordered sublist\n\n```\n- inside fence\n```\n\nPara breaks list.\n\n+ B2\n1. Ord2\n";
        let summary = markdown_list_summary(md);
        assert_eq!(summary.bullet_ids, vec![2, 3]);
        assert_eq!(summary.total, 4);
        assert_eq!(bullet_list_ids(md), vec![2, 3]);
    }

    #[test]
    fn audit_bullet_numbering_catches_count_drift_arial_and_ordered_override() {
        let valid = json!({
            "numbering": {
                "nums": [
                    {"id": 1, "abstractId": 0},
                    {"id": 2, "abstractId": 1}
                ],
                "abstracts": [
                    {"id": 0, "levels": [{"format": "bullet", "chr": {"font": "Inter"}}]},
                    {"id": 1, "levels": [{"format": "decimal", "chr": {}}]}
                ]
            }
        });
        audit_bullet_numbering("book", &valid, 2).unwrap();
        assert!(audit_bullet_numbering("book", &valid, 3).is_err());

        let missed_arial = json!({
            "numbering": {
                "nums": [{"id": 1, "abstractId": 0}],
                "abstracts": [{"id": 0, "levels": [{"format": "bullet", "chr": {"font": "Arial"}}]}]
            }
        });
        assert!(audit_bullet_numbering("book", &missed_arial, 1).is_err());

        let hit_ordered = json!({
            "numbering": {
                "nums": [{"id": 1, "abstractId": 0}],
                "abstracts": [{"id": 0, "levels": [{"format": "decimal", "chr": {"font": "Inter"}}]}]
            }
        });
        assert!(audit_bullet_numbering("book", &hit_ordered, 1).is_err());
    }

    #[test]
    fn script_skips_code_fences_and_table_rules_for_inline_code() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let mut edition = Edition::english(&Book::load(&fixture).unwrap()).unwrap();
        edition.chapters[0]
            .text
            .push_str("\n```\n`not-inline`\n```\n\n| Key | Action |\n| --- | --- |\n| `Ctrl+S` | Save |\n");
        let (markdown, commands) = script(&edition);
        assert!(markdown.contains("\n```\n`not-inline`\n```\n"));
        assert!(!markdown.contains("not-inline`Z"));
        assert!(markdown.contains("Z`Ctrl+S` | Save |"));
        assert!(commands.iter().any(|c| c["command"] == "format.set"));
    }

    #[test]
    fn image_size_reads_png_and_jpeg_headers_and_clamps_tall_figures() {
        let mut png = Vec::from(*b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0DIHDR");
        png.extend_from_slice(&1000u32.to_be_bytes());
        png.extend_from_slice(&1000u32.to_be_bytes());
        assert_eq!(image_size(&png), Some((1000, 1000)));

        let jpeg = [
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, 0xFF, 0xC0, 0x00, 0x07, 8, 0x03, 0xE8, 0x05, 0x00,
        ];
        assert_eq!(image_size(&jpeg), Some((1280, 1000)));

        let tmp = env::temp_dir().join(format!("wc-book-img-{}.png", std::process::id()));
        fs::write(&tmp, &png).unwrap();
        assert!((figure_width(&tmp) - 225.0).abs() < 0.01);
        let _ = fs::remove_file(&tmp);

        let mut ribbon = Vec::from(*b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0DIHDR");
        ribbon.extend_from_slice(&1440u32.to_be_bytes());
        ribbon.extend_from_slice(&120u32.to_be_bytes());
        let ribbon_tmp = env::temp_dir().join(format!("wc-book-ribbon-{}.png", std::process::id()));
        fs::write(&ribbon_tmp, &ribbon).unwrap();
        assert!((figure_width(&ribbon_tmp) - 463.0).abs() < 0.01);
        let _ = fs::remove_file(&ribbon_tmp);
    }

    #[test]
    fn script_keeps_lists_left_and_figures_with_captions() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let edition = Edition::english(&Book::load(&fixture).unwrap()).unwrap();
        let (_, commands) = script(&edition);
        assert!(commands
            .iter()
            .any(|c| c["command"] == "styles.modify" && c["params"]["style"] == "ListParagraph" && c["params"]["para"]["keepLines"] == true));
        assert!(commands
            .iter()
            .any(|c| c["command"] == "para.set" && c["params"]["props"]["keepNext"] == true));
    }

    #[test]
    fn short_start_tables_flags_only_multipage_tables_with_at_most_two_rows_on_first_page() {
        let pdf = br#"%PDF-1.7
1 0 obj
<</Type/Pages/Count 4/Kids[10 0 R 11 0 R 12 0 R 13 0 R]>>
endobj
10 0 obj
<</Type/Page>>
endobj
11 0 obj
<</Type/Page>>
endobj
12 0 obj
<</Type/Page>>
endobj
13 0 obj
<</Type/Page>>
endobj
2 0 obj
<</Type/StructTreeRoot/K[20 0 R 21 0 R 22 0 R 23 0 R 24 0 R]>>
endobj
20 0 obj
<</Type/StructElem/S/Table/K[30 0 R 31 0 R 32 0 R]>>
endobj
21 0 obj
<</Type/StructElem/S/Table/K[33 0 R 34 0 R]>>
endobj
22 0 obj
<</Type/StructElem/S/Table/K[35 0 R 36 0 R 37 0 R 38 0 R]>>
endobj
23 0 obj
<</Type/StructElem/S/Table/K[39 0 R 40 0 R 41 0 R 42 0 R]>>
endobj
24 0 obj
<</Type/StructElem/S/Table/K[43 0 R 44 0 R 45 0 R]>>
endobj
30 0 obj
<</Type/StructElem/S/TR/K[50 0 R]>>
endobj
31 0 obj
<</Type/StructElem/S/TR/K[50 0 R]>>
endobj
32 0 obj
<</Type/StructElem/S/TR/K[50 0 R]>>
endobj
33 0 obj
<</Type/StructElem/S/TR/K[50 0 R]>>
endobj
34 0 obj
<</Type/StructElem/S/TR/K[50 0 R]>>
endobj
35 0 obj
<</Type/StructElem/S/TR/K[50 0 R]>>
endobj
36 0 obj
<</Type/StructElem/S/TR/K[50 0 R]>>
endobj
37 0 obj
<</Type/StructElem/S/TR/K[51 0 R]>>
endobj
38 0 obj
<</Type/StructElem/S/TR/K[51 0 R]>>
endobj
39 0 obj
<</Type/StructElem/S/TR/K[51 0 R]>>
endobj
40 0 obj
<</Type/StructElem/S/TR/K[51 0 R]>>
endobj
41 0 obj
<</Type/StructElem/S/TR/K[51 0 R]>>
endobj
42 0 obj
<</Type/StructElem/S/TR/K[52 0 R]>>
endobj
43 0 obj
<</Type/StructElem/S/TR/K[52 0 R]>>
endobj
44 0 obj
<</Type/StructElem/S/TR/K[53 0 R]>>
endobj
45 0 obj
<</Type/StructElem/S/TR/K[53 0 R]>>
endobj
50 0 obj
<</Type/StructElem/S/P/Pg 10 0 R/K[0]>>
endobj
51 0 obj
<</Type/StructElem/S/P/Pg 11 0 R/K[0]>>
endobj
52 0 obj
<</Type/StructElem/S/P/Pg 12 0 R/K[0]>>
endobj
53 0 obj
<</Type/StructElem/S/P/Pg 13 0 R/K[0]>>
endobj
"#;
        assert_eq!(audit_pdf_tables(pdf).unwrap().short_starts, vec![3, 5]);
    }

    #[test]
    fn audit_pdf_tables_errors_on_missing_roots_and_objstm() {
        let no_struct = br#"%PDF-1.7
1 0 obj
<</Type/Pages/Count 1/Kids[10 0 R]>>
endobj
10 0 obj
<</Type/Page>>
endobj
"#;
        assert!(audit_pdf_tables(no_struct).unwrap_err().contains("/StructTreeRoot"));

        let with_objstm = br#"%PDF-1.7
99 0 obj
<</Type/ObjStm/Length 4>>
stream
abcd
endstream
endobj
"#;
        assert!(audit_pdf_tables(with_objstm).unwrap_err().contains("/ObjStm"));
    }

    #[test]
    fn parse_pdf_objects_handles_streams_containing_endobj() {
        let payload = b"binary\nendobj\npayload";
        let mut pdf = format!("%PDF-1.7\n1 0 obj\n<</Length {}>>\nstream\n", payload.len()).into_bytes();
        pdf.extend_from_slice(payload);
        pdf.extend_from_slice(b"\nendstream\nendobj\n2 0 obj\n<</Type/StructTreeRoot/K[]>>\nendobj\n");
        let objs = parse_pdf_objects(&pdf);
        assert!(objs.contains_key(&1));
        assert!(objs.get(&2).is_some_and(|d| d.contains("/StructTreeRoot")));
    }

    #[test]
    fn next_deferral_step_errors_on_count_mismatch_and_stalled_tables() {
        let mut deferred_tables = BTreeSet::new();
        let mut deferred_headings = BTreeSet::new();
        let mismatch = PdfTableAudit {
            table_count: 3,
            heading_count: 1,
            short_starts: vec![],
            short_headings: vec![],
        };
        assert!(next_deferral_step("book", 2, 1, &mismatch, &mut deferred_tables, &mut deferred_headings)
            .unwrap_err()
            .contains("expected 2"));

        let first_hit = PdfTableAudit {
            table_count: 2,
            heading_count: 1,
            short_starts: vec![2],
            short_headings: vec![],
        };
        assert!(!next_deferral_step("book", 2, 1, &first_hit, &mut deferred_tables, &mut deferred_headings).unwrap());
        assert_eq!(deferred_tables, BTreeSet::from([2]));
        assert!(next_deferral_step("book", 2, 1, &first_hit, &mut deferred_tables, &mut deferred_headings)
            .unwrap_err()
            .contains("stalled"));
    }

    #[test]
    fn chapter_table_break_targets_clears_heading_after_references_entries() {
        let md = "\
## References

[1] Example source.

| H | V |
| --- | --- |
| 1 | 2 |
";
        let deferred = BTreeSet::from([1]);
        let flow = chapter_flow_directives(md, "References", 0, 0, &deferred, &BTreeSet::new());
        assert!(flow.break_lines.is_empty());
        assert_eq!(flow.break_table_row0, HashSet::from([1]));
    }

    #[test]
    fn chapter_table_break_targets_keeps_heading_and_lead_in_with_deferred_table() {
        let md = "\
# Chapter
Intro paragraph.

### Section A

Lead-in A:

| H | V |
| --- | --- |
| 1 | 2 |

### Section B

| H | V |
| --- | --- |
| 1 | 2 |

Paragraph one.

Lead-in C:

| H | V |
| --- | --- |
| 1 | 2 |

- List item

| H | V |
| --- | --- |
| 1 | 2 |
";
        let deferred = BTreeSet::from([1, 2, 3, 4]);
        let flow = chapter_flow_directives(md, "References", 0, 0, &deferred, &BTreeSet::new());
        assert_eq!(flow.break_lines, HashSet::from([3, 11, 19]));
        assert_eq!(flow.break_table_row0, HashSet::from([4]));
    }

    #[test]
    fn script_with_deferred_adds_page_break_before_and_strips_markers() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let mut edition = Edition::english(&Book::load(&fixture).unwrap()).unwrap();
        edition.chapters[0]
            .text
            .push_str("\n### Table heading\n\nLead-in line:\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n");
        let deferred = BTreeSet::from([2]);
        let (markdown, commands, table_count, _) = script_with_deferred(&edition, &deferred, &BTreeSet::new());
        assert_eq!(table_count, 3);
        assert!(markdown.contains("### MARKER-PB-1-"));
        assert!(commands
            .iter()
            .any(|c| c["command"] == "para.set" && c["params"]["props"]["pageBreakBefore"] == true));
        let wordcraft = WordCraft::find(&Book::load(&fixture).unwrap().config.wordcraft.version).unwrap();
        let dist = env::temp_dir().join(format!("wordcraft-book-defer-{}", std::process::id()));
        let work = dist.join(".work");
        fs::create_dir_all(&work).unwrap();
        let source = work.join("defer.md");
        let docx = dist.join("defer.docx");
        fs::write(&source, markdown).unwrap();
        let mut steps = vec![json!({"command": "layout.size", "params": {"name": "A4"}})];
        steps.extend(commands);
        let job = work.join("defer.json");
        fs::write(&job, json!({"file": source, "commands": steps, "save": [docx]}).to_string()).unwrap();
        wordcraft.run(&["run", "--script", &job.to_string_lossy()]).unwrap();
        nothing_lost(&edition, &wordcraft.run(&["text", &docx.to_string_lossy()]).unwrap()).unwrap();
        let inspected: Value = serde_json::from_str(&wordcraft.run(&["inspect", &docx.to_string_lossy()]).unwrap()).unwrap();
        let blocks = inspected["blocks"].as_array().unwrap();
        let heading = blocks.iter().find(|b| b["text"] == "Table heading").unwrap();
        assert_eq!(
            heading["props"]["pageBreakBefore"], true,
            "expected pageBreakBefore on heading: {heading}"
        );
        let lead_in = blocks.iter().find(|b| b["text"] == "Lead-in line:").unwrap();
        assert_ne!(lead_in["props"]["pageBreakBefore"], true, "lead-in should not also break: {lead_in}");
        let _ = fs::remove_dir_all(&dist);
    }

    #[test]
    fn page_number_audit_catches_stale_contents_and_list_of_figures_entries() {
        let doc = json!({
            "body": [
                {
                    "kind": "para",
                    "text": "1. Intro\t\u{fffc}",
                    "props": {"style": "TOC1", "tabs": [{"align": "right", "leader": "dot", "pos": 462.8}]},
                    "objects": [{"type": "field", "instr": "PAGEREF _Toc1 \\h", "result": "1"}]
                },
                {
                    "kind": "para",
                    "text": "1.1 First \u{fffc} topic\t\u{fffc}",
                    "props": {"style": "TOC2", "tabs": [{"align": "right", "leader": "dot", "pos": 462.8}]},
                    "objects": [
                        {"type": "field", "instr": "REF _Other", "result": "99"},
                        {"type": "field", "instr": "PAGEREF _Toc2 \\h", "result": "2"}
                    ]
                },
                {
                    "kind": "para",
                    "text": "Figure 1: Window\t4",
                    "props": {"style": "ListEntry", "tabs": [{"align": "right", "leader": "dot", "pos": 462.8}]}
                }
            ]
        });
        let listed = parse_doc_listed_entries(&doc).unwrap();
        let pdf_headings = vec![(1, 10), (2, 11)];
        let pdf_captions = vec![13];
        compare_listed_vs_pdf_pages("en", &listed, &pdf_headings, &pdf_captions).unwrap();

        let shifted_lof = compare_listed_vs_pdf_pages("en", &listed, &pdf_headings, &[15]).unwrap_err();
        assert!(
            shifted_lof.contains("List of Figures mismatch") && shifted_lof.contains("listed p. 4, rendered PDF p. 6"),
            "{shifted_lof}"
        );

        let shifted_toc = compare_listed_vs_pdf_pages("en", &listed, &[(1, 10), (2, 12)], &pdf_captions).unwrap_err();
        assert!(
            shifted_toc.contains("Contents mismatch") && shifted_toc.contains("listed p. 2, rendered PDF p. 3"),
            "{shifted_toc}"
        );
    }

    #[test]
    fn page_number_audit_requires_right_dot_leader_tabs() {
        let missing_dots = json!({
            "body": [
                {
                    "kind": "para",
                    "text": "Figure 2: Long wrapped caption\t13",
                    "props": {"style": "ListEntry", "tabs": []}
                }
            ]
        });
        let err = parse_doc_listed_entries(&missing_dots).unwrap_err();
        assert!(err.contains("missing a right-aligned dot-leader tab stop"), "{err}");
    }

    #[test]
    fn pdf_outline_walker_skips_cover_figure_and_maps_chapter_captions() {
        let pdf = concat!(
            "1 0 obj\n<< /Type /Pages /Kids [10 0 R 11 0 R 12 0 R] /Count 3 >>\nendobj\n",
            "10 0 obj\n<< /Type /Page /Parent 1 0 R >>\nendobj\n",
            "11 0 obj\n<< /Type /Page /Parent 1 0 R >>\nendobj\n",
            "12 0 obj\n<< /Type /Page /Parent 1 0 R >>\nendobj\n",
            "2 0 obj\n<< /Type /StructTreeRoot /K [20 0 R 21 0 R 22 0 R 23 0 R 24 0 R] >>\nendobj\n",
            // Cover figure on page 1 (before H1 on page 2) must be ignored.
            "20 0 obj\n<< /S /Figure /Pg 10 0 R >>\nendobj\n",
            "21 0 obj\n<< /S /H1 /Pg 11 0 R >>\nendobj\n",
            "22 0 obj\n<< /S /H2 /Pg 11 0 R >>\nendobj\n",
            // Chapter figure starts on page 2, caption P lands on page 3.
            "23 0 obj\n<< /S /Figure /Pg 11 0 R >>\nendobj\n",
            "24 0 obj\n<< /S /P /Pg 12 0 R >>\nendobj\n",
        );
        let tree = PdfStructTree::parse(pdf.as_bytes()).unwrap();
        let outline = extract_pdf_outline(&tree).unwrap();
        assert_eq!(outline.headings, vec![(1, 2), (2, 2)]);
        assert_eq!(outline.caption_pages, vec![3]);
    }

    #[test]
    fn callout_parts_recognizes_quoted_and_unquoted_bilingual_callouts() {
        assert_eq!(callout_parts("> **Tip:** Save."), Some(("QuoteTip", "**Tip:** Save.".into())));
        assert_eq!(
            callout_parts("> **Aviso:** Atenção."),
            Some(("QuoteWarning", "**Aviso:** Atenção.".into()))
        );
        assert_eq!(callout_parts("> Just a quote."), Some(("Quote", "Just a quote.".into())));
        assert_eq!(callout_parts("Tip: Use styles."), Some(("QuoteTip", "**Tip:** Use styles.".into())));
        assert_eq!(callout_parts("Dica: Use estilos."), Some(("QuoteTip", "**Dica:** Use estilos.".into())));
        assert_eq!(
            callout_parts("Note: Read carefully."),
            Some(("Quote", "**Note:** Read carefully.".into()))
        );
        assert_eq!(
            callout_parts("Nota: Leia com atenção."),
            Some(("Quote", "**Nota:** Leia com atenção.".into()))
        );
        assert_eq!(
            callout_parts("Warning: Irreversible."),
            Some(("QuoteWarning", "**Warning:** Irreversible.".into()))
        );
        assert_eq!(
            callout_parts("Aviso: Irreversível."),
            Some(("QuoteWarning", "**Aviso:** Irreversível.".into()))
        );
        assert_eq!(callout_parts("Normal paragraph."), None);
    }

    #[test]
    fn chapter_flow_directives_protects_intros_lead_ins_and_lists() {
        let md = "\
# Chapter
## Section
Short intro line.

- First item
- Second item that ends with colon:
- Third item

Lead-in before figure:

![Fig](figures/fig.png \"Figure alt\")

Plain body line before table:

| A | B |
| - | - |
| 1 | 2 |

## Next
Short table intro.

| C | D |
| - | - |
| 3 | 4 |
";
        let deferred_tables = BTreeSet::from([1, 2]);
        let flow = chapter_flow_directives(md, "References", 0, 0, &deferred_tables, &BTreeSet::new());
        assert!(flow.keep_lines_lines.contains(&2));
        assert!(flow.keep_next_lines.contains(&2));
        assert!(flow.keep_next_lines.contains(&4));
        assert!(flow.keep_next_lines.contains(&5));
        assert!(flow.keep_next_lines.contains(&8));
        assert!(flow.keep_next_lines.contains(&12));
        assert!(flow.break_lines.contains(&12));
        // Table 2 retreats pageBreakBefore to `## Next` (line 18) rather than breaking on its intro (line 19).
        assert!(flow.break_lines.contains(&18));
        assert!(!flow.break_lines.contains(&19));
    }

    #[test]
    fn script_adds_post_table_space_before() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let book = Book::load(&fixture).unwrap();
        let mut edition = Edition::english(&book).unwrap();
        edition.chapters[0].text.push_str(
            "\nOrdinary body line.\n\n| A | B |\n| - | - |\n| 1 | 2 |\n\nPost-table body line.\n\n| C | D |\n| - | - |\n| 3 | 4 |\n\n- Post-table list item.\n",
        );
        let (markdown, commands) = script(&edition);
        let wordcraft = WordCraft::find(&book.config.wordcraft.version).unwrap();
        let dist = env::temp_dir().join(format!("wordcraft-book-post-table-{}", std::process::id()));
        let work = dist.join(".work");
        fs::create_dir_all(&work).unwrap();
        let source = work.join("post.md");
        let docx = dist.join("post.docx");
        fs::write(&source, markdown).unwrap();
        let mut steps = vec![json!({"command": "layout.size", "params": {"name": "A4"}})];
        steps.extend(commands);
        let job = work.join("post.json");
        fs::write(&job, json!({"file": source, "commands": steps, "save": [docx]}).to_string()).unwrap();
        wordcraft.run(&["run", "--script", &job.to_string_lossy()]).unwrap();
        let inspected: Value = serde_json::from_str(&wordcraft.run(&["inspect", &docx.to_string_lossy()]).unwrap()).unwrap();
        let blocks = inspected["blocks"].as_array().unwrap();
        let ordinary = blocks.iter().find(|b| b["text"] == "Ordinary body line.").unwrap();
        assert_ne!(ordinary["props"]["spaceBefore"], 8.0, "ordinary paragraph got table gap: {ordinary}");
        let post_para = blocks.iter().find(|b| b["text"] == "Post-table body line.").unwrap();
        assert_eq!(post_para["props"]["spaceBefore"], 8.0, "missing post-table paragraph gap: {post_para}");
        let post_list = blocks.iter().find(|b| b["text"] == "Post-table list item.").unwrap();
        assert_eq!(post_list["props"]["spaceBefore"], 8.0, "missing post-table list item gap: {post_list}");
        let _ = fs::remove_dir_all(&dist);
    }
}
