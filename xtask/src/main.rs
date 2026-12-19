//! The book's tool. `cargo xtask` lists what it does.

mod book;
mod check;
mod docx;
mod edition;
mod text;

use book::Book;
use edition::Edition;
use std::{
    path::Path,
    process::{Command, ExitCode},
};

const USAGE: &str = "cargo xtask <command>

  check   look for defects in the sources
  build   make the docx and the PDF in dist/ with WordCraft
  ci      format, lints, tests, check and build: what CI runs";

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
        ["build"] => build(root),
        ["ci"] => {
            cargo(&["fmt", "--all", "--check"])?;
            cargo(&["clippy", "--locked", "--all-targets", "--", "-D", "warnings"])?;
            cargo(&["test", "--locked", "--quiet"])?;
            check(root)?;
            build(root)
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

fn build(root: &Path) -> Result<(), String> {
    let book = Book::load(root)?;
    let wordcraft = docx::WordCraft::find(&book.config.wordcraft.version)?;
    if book.chapters.is_empty() {
        println!("build: the book has no chapters yet, so nothing was built");
        return Ok(());
    }
    let docx = docx::build(&Edition::english(&book)?, &wordcraft, &root.join("dist"))?;
    println!("build: {}", docx.display());
    Ok(())
}
