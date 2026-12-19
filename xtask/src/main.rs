//! The book's tool. `cargo xtask` lists what it does.

mod book;
mod check;
mod docx;
mod edition;
mod regression;
mod text;

use book::Book;
use edition::Edition;
use std::{
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const USAGE: &str = "cargo xtask <command>

  check   look for defects in the sources
  build   make the docx and the PDF in dist/ with WordCraft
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
        ["check"] => check(root),
        ["build"] => build(root).map(|_| ()),
        ["regression"] => regression(root, false),
        ["regression", "--update"] => regression(root, true),
        ["ci"] => {
            cargo(&["fmt", "--all", "--check"])?;
            cargo(&["clippy", "--locked", "--all-targets", "--", "-D", "warnings"])?;
            cargo(&["test", "--locked", "--quiet"])?;
            check(root)?;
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

fn check(root: &Path) -> Result<(), String> {
    let book = Book::load(root)?;
    let problems = check::book(&book)?;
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

fn build(root: &Path) -> Result<Option<Built>, String> {
    let book = Book::load(root)?;
    let wordcraft = docx::WordCraft::find(&book.config.wordcraft.version)?;
    if book.chapters.is_empty() {
        println!("build: the book has no chapters yet, so nothing was built");
        return Ok(None);
    }
    let docx = docx::build(&Edition::english(&book)?, &wordcraft, &root.join("dist"))?;
    println!("build: {}", docx.display());
    Ok(Some(Built { book, wordcraft, docx }))
}

fn regression(root: &Path, update: bool) -> Result<(), String> {
    let Some(Built { book, wordcraft, docx }) = build(root)? else {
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
