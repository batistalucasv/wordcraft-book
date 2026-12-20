//! The book's tool. `cargo xtask` lists what it does.

mod book;
mod check;
mod docx;
mod edition;
mod i18n;
mod missing;
mod regression;
mod site;
mod text;

use book::Book;
use edition::Edition;
use std::{
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const USAGE: &str = "cargo xtask <command>

  check [--preview]
          look for defects in the sources (forbids \"Illustration to come\" unless --preview)
  build [--preview]
          make the docx, the PDF and the website in dist/, in every language
  i18n [--update]
          show translation progress, or bring the catalogs up to date with the English text
  figures [--update]
          count each chapter's illustrations, or rewrite its list of missing ones
  regression [--update]
          build, then compare with each chapter's regression.json, or write it
  ci      format, lints, tests, check, build and regression: what CI runs";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("the xtask folder has no parent")?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["check"] => check(root, false),
        ["check", "--preview"] => check(root, true),
        ["build"] => build(root, false).map(|_| ()),
        ["build", "--preview"] => build(root, true).map(|_| ()),
        ["i18n"] => i18n_progress(root),
        ["i18n", "--update"] => {
            i18n::update(&Book::load(root)?)?;
            i18n_progress(root)
        }
        ["figures"] => figures(root),
        ["figures", "--update"] => {
            missing::update(&Book::load(root)?)?;
            figures(root)
        }
        ["regression"] => regression(root, false),
        ["regression", "--update"] => regression(root, true),
        ["ci"] => {
            cargo(&["fmt", "--all", "--check"])?;
            cargo(&["clippy", "--locked", "--all-targets", "--", "-D", "warnings"])?;
            cargo(&["test", "--locked", "--quiet"])?;
            check(root, false)?;
            i18n_progress(root)?;
            regression(root, false)
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn cargo(args: &[&str]) -> Result<(), String> {
    let status = Command::new(env!("CARGO")).args(args).status().map_err(|e| format!("cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("failed: cargo {}", args.join(" ")))
    }
}

fn check(root: &Path, preview: bool) -> Result<(), String> {
    let book = Book::load(root)?;
    let mut problems = check::book(&book)?;
    if !preview {
        problems.extend(missing::release_problems(&book));
    }
    if problems.is_empty() {
        println!("check: {} chapter(s), no defects", book.chapters.len());
        Ok(())
    } else {
        Err(format!("{}\ncheck: {} defect(s)", problems.join("\n"), problems.len()))
    }
}

/// What a build made, for the checks that read it.
struct Built {
    book: Book,
    wordcraft: docx::WordCraft,
    docx: PathBuf,
}

fn build(root: &Path, preview: bool) -> Result<Option<Built>, String> {
    let book = Book::load(root)?;
    if !preview {
        let missing_errors = missing::release_problems(&book);
        if !missing_errors.is_empty() {
            return Err(missing_errors.join("\n"));
        }
    }
    let wordcraft = docx::WordCraft::find(&book.config.wordcraft.version)?;
    let dist = root.join("dist");
    let editions = Edition::all(&book)?;
    let mut built = Vec::new();
    if book.chapters.is_empty() {
        println!("build: the book has no chapters yet, so there is no docx");
    } else {
        for edition in &editions {
            let docx = docx::build(edition, &wordcraft, &dist)?;
            if !preview {
                docx::forbid_missing_notices(edition, &wordcraft, &docx)?;
            }
            built.push(docx);
        }
    }
    site::build(&editions, &dist)?;
    for path in built.iter().chain([&dist.join("site/index.html")]) {
        println!("build: {}", path.display());
    }
    // Regression reads the English book: a translation has the same shape.
    let Some(docx) = built.into_iter().next() else { return Ok(None) };
    Ok(Some(Built { book, wordcraft, docx }))
}

fn regression(root: &Path, update: bool) -> Result<(), String> {
    let Some(Built { book, wordcraft, docx }) = build(root, false)? else {
        return Ok(());
    };
    let measured = regression::measure(&book.chapters, &wordcraft, &docx)?;
    if update {
        regression::update(&book.chapters, &measured)?;
        println!("regression: wrote {} chapter(s)", measured.len());
        return Ok(());
    }
    let changes = regression::compare(&book.chapters, &measured)?;
    if changes.is_empty() {
        println!("regression: {} chapter(s) as recorded", measured.len());
        Ok(())
    } else {
        Err(format!(
            "{}\nregression: if this is intended, run `cargo xtask regression --update` and explain it in the pull request",
            changes.join("\n")
        ))
    }
}

fn i18n_progress(root: &Path) -> Result<(), String> {
    for line in i18n::progress(&Book::load(root)?)? {
        println!("{line}");
    }
    Ok(())
}

fn figures(root: &Path) -> Result<(), String> {
    for line in missing::progress(&Book::load(root)?) {
        println!("{line}");
    }
    Ok(())
}
