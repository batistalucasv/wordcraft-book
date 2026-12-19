//! The website: the same editions as the docx, as plain HTML pages with no scripts.

use crate::{
    edition::{Edition, EditionChapter},
    text,
};
use pulldown_cmark::{html, Event, Options, Parser, Tag, TagEnd};
use std::{fs, path::Path};

const STYLE: &str = "\
:root{color-scheme:light dark;--ink:#1c2430;--soft:#56606e;--paper:#fff;--line:#d5dae1;--link:#1f5fbf;--note:#f1f5fb}
@media(prefers-color-scheme:dark){:root{--ink:#e6e9ee;--soft:#a8b1bd;--paper:#14181e;--line:#39424e;--link:#8ab4f8;--note:#1d242d}}
body{margin:0 auto;max-width:44rem;padding:1.5rem;font:1.0625rem/1.65 system-ui,sans-serif;color:var(--ink);background:var(--paper);overflow-wrap:break-word}
a{color:var(--link)}h1,h2,h3{line-height:1.25}h2{margin-top:2.2rem}
nav,footer{display:flex;flex-wrap:wrap;gap:.5rem 1.25rem;color:var(--soft)}nav{border-bottom:1px solid var(--line);padding-bottom:.75rem}
footer{border-top:1px solid var(--line);margin-top:3rem;padding-top:.75rem}
blockquote{margin:1rem 0;padding:.1rem 1rem;border-left:4px solid var(--link);background:var(--note)}
.wide{overflow-x:auto}table{border-collapse:collapse}th,td{border:1px solid var(--line);padding:.4rem .6rem;text-align:left;vertical-align:top}
figure{margin:1.5rem 0}img{max-width:100%;height:auto}figcaption{color:var(--soft)}";

/// Writes every edition to `<dist>/site`: the first at its root, the others in a folder named after their locale.
pub fn build(editions: &[Edition], dist: &Path) -> Result<(), String> {
    let site = dist.join("site");
    if site.exists() {
        fs::remove_dir_all(&site).map_err(|e| format!("{}: {e}", site.display()))?;
    }
    for edition in editions {
        let root = site.join(folder(edition));
        write(&root.join("index.html"), &contents(edition, editions))?;
        for extension in ["docx", "pdf"] {
            let name = format!("{}.{extension}", edition.file_name);
            if !edition.chapters.is_empty() {
                copy(&dist.join(&name), &root.join(&name))?;
            }
        }
        for (i, chapter) in edition.chapters.iter().enumerate() {
            let page = root.join(&chapter.name);
            write(&page.join("index.html"), &chapter_page(edition, editions, i))?;
            for figure in chapter.text.lines().filter_map(text::figure) {
                copy(&chapter.folder.join(figure.file), &page.join(figure.file))?;
            }
        }
    }
    Ok(())
}

fn folder(edition: &Edition) -> &str {
    edition.locale.as_deref().unwrap_or_default()
}

fn write(path: &Path, content: &str) -> Result<(), String> {
    let parent = path.parent().ok_or("a page needs a folder")?;
    fs::create_dir_all(parent)
        .and_then(|()| fs::write(path, content))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    let parent = to.parent().ok_or("a file needs a folder")?;
    fs::create_dir_all(parent)
        .and_then(|()| fs::copy(from, to))
        .map(|_| ())
        .map_err(|e| format!("{}: {e}", from.display()))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Links to this page in the other languages. `up` leads to the site's root and `page` from a language's root to the page.
fn languages(edition: &Edition, editions: &[Edition], up: &str, page: &str) -> String {
    let others = editions.iter().filter(|e| e.file_name != edition.file_name);
    let link = |e: &Edition| {
        let folder = e.locale.as_ref().map_or(String::new(), |l| format!("{l}/"));
        format!(
            "<a href=\"{up}{folder}{page}index.html\" lang=\"{0}\" hreflang=\"{0}\">{1}</a>",
            escape(&e.language),
            escape(&e.language_name)
        )
    };
    others.map(link).collect()
}

fn page(edition: &Edition, title: &str, nav: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n<nav>{nav}</nav>\n<main>\n{body}</main>\n<footer>{}</footer>\n</body>\n</html>\n",
        escape(&edition.language),
        escape(title),
        escape(&edition.credit)
    )
}

fn title(chapter: &EditionChapter) -> String {
    text::visible(text::split_mark(chapter.text.lines().next().unwrap_or_default()).1)
}

fn topics(chapter: &EditionChapter) -> impl Iterator<Item = String> + '_ {
    chapter.text.lines().filter_map(|l| l.strip_prefix("## ")).map(text::visible)
}

fn contents(edition: &Edition, editions: &[Edition]) -> String {
    let mut body = format!("<h1>{}</h1>\n<p>{}</p>\n", escape(&edition.title), escape(&edition.subtitle));
    if !edition.chapters.is_empty() {
        let file = |extension: &str| format!("<a href=\"{0}.{extension}\">{extension}</a>", edition.file_name);
        body.push_str(&format!(
            "<p>{}: {}, {}</p>\n<h2>{}</h2>\n<ol>\n",
            escape(&edition.labels.download),
            file("docx"),
            file("pdf"),
            escape(&edition.labels.contents)
        ));
        for chapter in &edition.chapters {
            let address = format!("{}/index.html", chapter.name);
            let topics: String = topics(chapter)
                .enumerate()
                .map(|(i, t)| format!("<li><a href=\"{address}#t{}\">{}</a></li>", i + 1, escape(&t)))
                .collect();
            body.push_str(&format!(
                "<li><a href=\"{address}\">{}</a>\n<ul>{topics}</ul></li>\n",
                escape(&title(chapter))
            ));
        }
        body.push_str("</ol>\n");
    }
    let up = if edition.locale.is_some() { "../" } else { "" };
    page(edition, &edition.title, &languages(edition, editions, up, ""), &body)
}

fn chapter_page(edition: &Edition, editions: &[Edition], index: usize) -> String {
    let chapter = &edition.chapters[index];
    let link = |i: usize, label: &str| {
        edition.chapters.get(i).map_or(String::new(), |c| {
            format!("<a href=\"../{}/index.html\">{}: {}</a>", c.name, escape(label), escape(&title(c)))
        })
    };
    let up = if edition.locale.is_some() { "../../" } else { "../" };
    let nav = format!(
        "<a href=\"../index.html\">{}</a>{}",
        escape(&edition.labels.contents),
        languages(edition, editions, up, &format!("{}/", chapter.name))
    );
    let around = format!(
        "{}{}",
        index.checked_sub(1).map_or(String::new(), |i| link(i, &edition.labels.previous)),
        link(index + 1, &edition.labels.next)
    );
    let body = format!("{}<nav>{around}</nav>\n", render(&chapter.text));
    page(edition, &format!("{} - {}", title(chapter), edition.title), &nav, &body)
}

fn is_safe_link(dest: &str) -> bool {
    let before_path = dest.split(['/', '?', '#']).next().unwrap_or(dest);
    !before_path.contains(':') || dest.starts_with("https://")
}

fn push_markdown(out: &mut String, source: &str) {
    if source.is_empty() {
        return;
    }
    let mut unsafe_links = Vec::new();
    let events = Parser::new_ext(source, Options::ENABLE_TABLES | Options::ENABLE_HEADING_ATTRIBUTES).filter(|event| match event {
        Event::Html(_) | Event::InlineHtml(_) => false,
        Event::Start(Tag::Link { dest_url, .. }) => {
            let safe = is_safe_link(dest_url);
            unsafe_links.push(!safe);
            safe
        }
        Event::End(TagEnd::Link) => !unsafe_links.pop().unwrap_or(false),
        _ => true,
    });
    let mut html = String::new();
    html::push_html(&mut html, events);
    out.push_str(
        &html
            .replace("<table>", "<div class=\"wide\"><table>")
            .replace("</table>", "</table></div>"),
    );
}

/// The chapter as HTML. Topics get the ids `t1`, `t2`…, the same in every language.
fn render(markdown: &str) -> String {
    let mut source = String::new();
    let mut out = String::new();
    let mut topic = 0;
    for line in markdown.lines() {
        if let Some(figure) = text::figure(line) {
            push_markdown(&mut out, &source);
            source.clear();
            let (file, alt, caption) = (escape(figure.file), escape(figure.alt), escape(&text::visible(figure.caption)));
            out.push_str(&format!(
                "<figure><img src=\"{file}\" alt=\"{alt}\"><figcaption>{caption}</figcaption></figure>\n"
            ));
        } else if line.starts_with("## ") {
            topic += 1;
            source.push_str(&format!("{line} {{#t{topic}}}\n"));
        } else {
            source.push_str(line);
            source.push('\n');
        }
    }
    push_markdown(&mut out, &source);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::Book;

    /// Every link and picture between the pages must lead to a file, and every `#` to an id on it.
    #[test]
    fn no_link_in_the_site_is_broken() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let editions = Edition::all(&Book::load(&fixture).unwrap()).unwrap();
        let dist = std::env::temp_dir().join(format!("wordcraft-book-site-{}", std::process::id()));
        for edition in &editions {
            for extension in ["docx", "pdf"] {
                write(&dist.join(format!("{}.{extension}", edition.file_name)), "").unwrap();
            }
        }
        build(&editions, &dist).unwrap();

        let site = dist.join("site");
        let pages: Vec<_> = ["", "01-first", "02-second", "pt-br", "pt-br/01-first", "pt-br/02-second"]
            .iter()
            .map(|p| site.join(p))
            .collect();
        let mut checked = 0;
        for folder in &pages {
            let html = fs::read_to_string(folder.join("index.html")).unwrap();
            for address in html
                .split("href=\"")
                .skip(1)
                .chain(html.split("src=\"").skip(1))
                .map(|t| t.split('"').next().unwrap())
            {
                if address.starts_with("https://") {
                    continue;
                }
                let (file, id) = address.split_once('#').unwrap_or((address, ""));
                let target = folder.join(file);
                assert!(target.is_file(), "{}: {address}", folder.display());
                assert!(
                    id.is_empty() || fs::read_to_string(target).unwrap().contains(&format!("id=\"{id}\"")),
                    "{address}"
                );
                checked += 1;
            }
        }
        assert!(checked > pages.len(), "the pages link to each other");
        let portuguese = fs::read_to_string(site.join("pt-br/01-first/index.html")).unwrap();
        for piece in [
            "lang=\"pt-BR\"",
            "Primeiro capítulo",
            "<table>",
            "alt=\"A blue square\"",
            "Ilustração a incluir",
        ] {
            assert!(portuguese.contains(piece), "{piece}");
        }
    }

    #[test]
    fn raw_html_and_unsafe_links_are_stripped() {
        let html = render("# T\n\n<script>alert(1)</script>\n\nSee [bad](javascript:alert(1)) and [good](https://example.org).\n");
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("javascript:"), "{html}");
        assert!(html.contains("bad") && html.contains("href=\"https://example.org\""), "{html}");
    }
}
