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
body{margin:0 auto;max-width:44rem;padding:1.5rem;font:1.0625rem/1.7 system-ui,sans-serif;color:var(--ink);background:var(--paper);overflow-wrap:break-word}
a{color:var(--link)}h1,h2,h3{line-height:1.25}h2{margin-top:2.75rem}h3{margin-top:1.9rem}p{text-align:justify;hyphens:auto;text-wrap:pretty}
nav,footer{display:flex;flex-wrap:wrap;gap:.5rem 1.25rem;color:var(--soft)}nav{border-bottom:1px solid var(--line);padding-bottom:.75rem}
footer{border-top:1px solid var(--line);margin-top:3rem;padding-top:.75rem}
blockquote{margin:1rem 0;padding:.1rem 1rem;border-left:4px solid var(--link);background:var(--note)}
.wide{overflow-x:auto}table{border-collapse:collapse}th,td{border:1px solid var(--line);padding:.4rem .6rem;text-align:left;vertical-align:top}
figure{margin:1.5rem 0}img{max-width:100%;height:auto}figcaption{color:var(--soft)}\n.toc,.toc ul{list-style:none;padding-left:0}.toc ul{padding-left:1.5rem}";

const READ_STYLE: &str = "\
:root{color-scheme:light dark;--ink:#1c2430;--soft:#56606e;--paper:#fff;--desk:#e9ecf1;--line:#d5dae1;--link:#1f5fbf;--note:#f1f5fb}
@media(prefers-color-scheme:dark){:root{--ink:#e6e9ee;--soft:#a8b1bd;--paper:#14181e;--desk:#0c0f14;--line:#39424e;--link:#8ab4f8;--note:#1d242d}}
*{box-sizing:border-box}
body{margin:0;height:100dvh;overflow:hidden;font:1.0625rem/1.75 Georgia,'Times New Roman',serif;color:var(--ink);background:var(--desk)}
a{color:var(--link)}
.read-bar{position:fixed;top:.6rem;left:1rem;right:1rem;z-index:10;display:flex;flex-wrap:wrap;gap:.5rem 1rem;font:0.875rem/1.2 system-ui,sans-serif;pointer-events:none}
.read-bar a{pointer-events:auto;color:var(--soft);text-decoration:none;background:var(--paper);border:1px solid var(--line);border-radius:999px;padding:.25rem .7rem;opacity:.85}
.read-bar a:hover{opacity:1;color:var(--link)}
.book-stage{display:flex;overflow-x:auto;overflow-y:hidden;scroll-snap-type:x mandatory;scroll-behavior:smooth;height:100dvh;width:100vw;scrollbar-width:none}
.book-stage:focus-visible{outline:2px solid var(--link);outline-offset:-2px}
@media(prefers-reduced-motion:reduce){.book-stage{scroll-behavior:auto}}
.book-stage::-webkit-scrollbar{display:none}
.book-page{flex:0 0 100vw;width:100vw;height:100dvh;scroll-snap-align:start;scroll-snap-stop:always;display:grid;grid-template-columns:minmax(2.5rem,1fr) minmax(0,42rem) minmax(2.5rem,1fr);align-items:center;justify-items:center;padding:2.4rem .5rem 1rem}
.turn{display:flex;align-items:center;justify-content:center;width:2.5rem;height:4.5rem;font:2rem/1 system-ui,sans-serif;color:var(--soft);text-decoration:none;border-radius:6px;user-select:none}
a.turn:hover{color:var(--link);background:var(--paper)}
.sheet{width:100%;height:min(86dvh,54rem);overflow-y:auto;padding:2.5rem 3rem;background:var(--paper);border:1px solid var(--line);border-radius:4px;box-shadow:0 12px 32px rgba(0,0,0,.1);display:flex;flex-direction:column;justify-content:space-between;overflow-wrap:break-word}
.sheet-body h1,.sheet-body h2,.sheet-body h3{line-height:1.25;margin-top:0}
.sheet-body h2{margin-top:2.3rem}
.sheet-body h3{margin-top:1.65rem}
.sheet-body > :first-child{margin-top:0}
.sheet-body:not(.cover) p{text-align:justify;hyphens:auto;text-wrap:pretty}
.sheet-body blockquote{margin:1rem 0;padding:.1rem 1rem;border-left:4px solid var(--link);background:var(--note)}
.wide{overflow-x:auto}table{border-collapse:collapse}th,td{border:1px solid var(--line);padding:.4rem .6rem;text-align:left;vertical-align:top}
figure{margin:1.2rem 0}img{max-width:100%;height:auto}figcaption{color:var(--soft);font-size:.92rem}
.cover{justify-content:center;text-align:center;gap:.75rem}
.cover h1{font-size:2rem;margin:0}
.cover-sub{color:var(--soft);font-size:1.15rem;margin:0}
.cover-credit{color:var(--soft);font-size:.9rem;margin-top:1.5rem}
.sheet-foot{display:flex;justify-content:space-between;gap:1rem;padding-top:1rem;margin-top:1.5rem;border-top:1px solid var(--line);color:var(--soft);font:0.8rem/1.2 system-ui,sans-serif}
@media(max-width:640px){.book-page{grid-template-columns:2rem 1fr 2rem;padding:2.4rem .25rem .75rem}.turn{width:1.8rem;font-size:1.5rem}.sheet{padding:1.5rem 1.25rem}}";

/// Writes every edition to `<dist>/site`: the first at its root, the others in a folder named after their locale.
pub fn build(editions: &[Edition], dist: &Path) -> Result<(), String> {
    let site = dist.join("site");
    if site.exists() {
        fs::remove_dir_all(&site).map_err(|e| format!("{}: {e}", site.display()))?;
    }
    for edition in editions {
        let root = site.join(folder(edition));
        write(&root.join("index.html"), &contents(edition, editions))?;
        if !edition.chapters.is_empty() {
            write(&root.join("read/index.html"), &reading_mode(edition, editions))?;
        }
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
            "<p><a href=\"read/index.html\">{}</a></p>\n<p>{}: {}, {}</p>\n<h2>{}</h2>\n<ul class=\"toc\">\n",
            escape(&edition.labels.read_mode),
            escape(&edition.labels.download),
            file("docx"),
            file("pdf"),
            escape(&edition.labels.contents)
        ));
        for (chapter_idx, chapter) in edition.chapters.iter().enumerate() {
            let chapter_num = chapter_idx + 1;
            let address = format!("{}/index.html", chapter.name);
            let topics: String = topics(chapter)
                .enumerate()
                .map(|(i, t)| format!("<li><a href=\"{address}#t{}\">{chapter_num}.{} {}</a></li>", i + 1, i + 1, escape(&t)))
                .collect();
            body.push_str(&format!(
                "<li><a href=\"{address}\">{chapter_num}. {}</a>\n<ul>{topics}</ul></li>\n",
                escape(&title(chapter))
            ));
        }
        body.push_str("</ul>\n");
    }
    let up = if edition.locale.is_some() { "../" } else { "" };
    page(edition, &edition.title, &languages(edition, editions, up, ""), &body)
}

fn chapter_page(edition: &Edition, editions: &[Edition], index: usize) -> String {
    let chapter = &edition.chapters[index];
    let chapter_num = index + 1;
    let link = |i: usize, label: &str| {
        edition.chapters.get(i).map_or(String::new(), |c| {
            format!(
                "<a href=\"../{}/index.html\">{}: {}. {}</a>",
                c.name,
                escape(label),
                i + 1,
                escape(&title(c))
            )
        })
    };
    let up = if edition.locale.is_some() { "../../" } else { "../" };
    let nav = format!(
        "<a href=\"../index.html\">{}</a><a href=\"../read/index.html\">{}</a>{}",
        escape(&edition.labels.contents),
        escape(&edition.labels.read_mode),
        languages(edition, editions, up, &format!("{}/", chapter.name))
    );
    let around = format!(
        "{}{}",
        index.checked_sub(1).map_or(String::new(), |i| link(i, &edition.labels.previous)),
        link(index + 1, &edition.labels.next)
    );
    let body = format!("{}<nav>{around}</nav>\n", render(&chapter.text, chapter_num));
    page(edition, &format!("{chapter_num}. {} - {}", title(chapter), edition.title), &nav, &body)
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
fn render(markdown: &str, chapter_num: usize) -> String {
    let (mut topic_id, mut chapter_topic) = (0, 0);
    render_with_figure_prefix(markdown, "", chapter_num, &mut topic_id, &mut chapter_topic)
}

fn render_with_figure_prefix(markdown: &str, figure_prefix: &str, chapter_num: usize, topic_id: &mut usize, chapter_topic: &mut usize) -> String {
    let mut source = String::new();
    let mut out = String::new();
    let mut in_fence = false;
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            source.push_str(line);
            source.push('\n');
        } else if in_fence {
            source.push_str(line);
            source.push('\n');
        } else if let Some(figure) = text::figure(line) {
            push_markdown(&mut out, &source);
            source.clear();
            let file = escape(&format!("{figure_prefix}{}", figure.file));
            let (alt, caption) = (escape(figure.alt), escape(&text::visible(figure.caption)));
            out.push_str(&format!(
                "<figure><img src=\"{file}\" alt=\"{alt}\"><figcaption>{caption}</figcaption></figure>\n"
            ));
        } else if let Some(rest) = line.strip_prefix("# ") {
            source.push_str(&format!("# {chapter_num}. {rest}\n"));
        } else if let Some(rest) = line.strip_prefix("## ") {
            *topic_id += 1;
            *chapter_topic += 1;
            source.push_str(&format!("## {chapter_num}.{chapter_topic} {rest} {{#t{topic_id}}}\n"));
        } else {
            source.push_str(line);
            source.push('\n');
        }
    }
    push_markdown(&mut out, &source);
    out
}

fn markdown_blocks(markdown: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current = String::new();
    for line in markdown.lines() {
        if line.is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            if !current.is_empty() {
                current.push('\n');
            }
            current.push_str(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks
}

fn paginate(blocks: &[String], limit: usize) -> Vec<String> {
    let mut pages = Vec::new();
    let mut page = String::new();
    let mut prev_is_heading = false;
    for (i, block) in blocks.iter().enumerate() {
        let is_heading = block.starts_with("# ") || block.starts_with("## ");
        let next_len = blocks.get(i + 1).map_or(0, String::len);
        let projected = page.len() + block.len() + usize::from(is_heading) * next_len;
        if !page.is_empty() && !prev_is_heading && projected > limit {
            pages.push(std::mem::take(&mut page));
        }
        if !page.is_empty() {
            page.push_str("\n\n");
        }
        page.push_str(block);
        prev_is_heading = is_heading;
    }
    if !page.is_empty() {
        pages.push(page);
    }
    pages
}

fn reading_mode(edition: &Edition, editions: &[Edition]) -> String {
    let mut pages: Vec<(String, String, bool)> = vec![(
        edition.title.clone(),
        format!(
            "<h1>{}</h1>\n<p class=\"cover-sub\">{}</p>\n<p class=\"cover-credit\">{}</p>\n",
            escape(&edition.title),
            escape(&edition.subtitle),
            escape(&edition.credit)
        ),
        true,
    )];
    let mut topic_id = 0;
    for (chapter_idx, chapter) in edition.chapters.iter().enumerate() {
        let chapter_num = chapter_idx + 1;
        let mut chapter_topic = 0;
        let chapter_title = format!("{chapter_num}. {}", title(chapter));
        let prefix = format!("../{}/", chapter.name);
        for chunk in paginate(&markdown_blocks(&chapter.text), 1400) {
            pages.push((
                chapter_title.clone(),
                render_with_figure_prefix(&chunk, &prefix, chapter_num, &mut topic_id, &mut chapter_topic),
                false,
            ));
        }
    }
    let total = pages.len();
    let mut stage = String::new();
    for (idx, (running_title, body, is_cover)) in pages.into_iter().enumerate() {
        let n = idx + 1;
        let prev = if idx > 0 {
            format!(
                "<a class=\"turn\" href=\"index.html#p{}\" aria-label=\"{}\">&#8249;</a>",
                idx,
                escape(&edition.labels.previous)
            )
        } else {
            "<span class=\"turn\"></span>".to_owned()
        };
        let next = if n < total {
            format!(
                "<a class=\"turn\" href=\"index.html#p{}\" aria-label=\"{}\">&#8250;</a>",
                n + 1,
                escape(&edition.labels.next)
            )
        } else {
            "<span class=\"turn\"></span>".to_owned()
        };
        let body_class = if is_cover { "sheet-body cover" } else { "sheet-body" };
        let foot = if is_cover {
            String::new()
        } else {
            format!(
                "\n<footer class=\"sheet-foot\"><span>{}</span><span>{n} / {total}</span></footer>",
                escape(&running_title)
            )
        };
        stage.push_str(&format!(
            "<section class=\"book-page\" id=\"p{n}\">\n{prev}\n<article class=\"sheet\">\n<div class=\"{body_class}\">\n{body}</div>{foot}\n</article>\n{next}\n</section>\n"
        ));
    }
    let up = if edition.locale.is_some() { "../../" } else { "../" };
    let bar = format!(
        "<nav class=\"read-bar\"><a href=\"../index.html\">{}</a>{}</nav>",
        escape(&edition.labels.contents),
        languages(edition, editions, up, "read/")
    );
    format!(
        "<!doctype html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{} — {}</title>\n<style>{READ_STYLE}</style>\n</head>\n<body>\n{bar}\n<main class=\"book-stage\" tabindex=\"0\">\n{stage}</main>\n</body>\n</html>\n",
        escape(&edition.language),
        escape(&edition.labels.read_mode),
        escape(&edition.title)
    )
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
        let pages: Vec<_> = [
            "",
            "01-first",
            "02-second",
            "read",
            "pt-br",
            "pt-br/01-first",
            "pt-br/02-second",
            "pt-br/read",
        ]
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
        let book_mode = fs::read_to_string(site.join("pt-br/read/index.html")).unwrap();
        for piece in [
            "Ler como livro",
            "id=\"p1\"",
            "id=\"p2\"",
            "href=\"index.html#p2\"",
            "<span>2 / ",
            "1. Primeiro capítulo",
        ] {
            assert!(book_mode.contains(piece), "{piece}");
        }
        assert!(!book_mode.contains("<span>1 / "), "cover page must not show 1 / N footer");
        let toc = fs::read_to_string(site.join("index.html")).unwrap();
        assert!(toc.contains("1. First chapter") && toc.contains("2. Second chapter"), "{toc}");
        let ch1 = fs::read_to_string(site.join("01-first/index.html")).unwrap();
        assert!(ch1.contains("<h1>1. First chapter</h1>"), "{ch1}");
    }

    #[test]
    fn reading_mode_keeps_topic_ids_unique_across_pages() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let mut editions = Edition::all(&Book::load(&fixture).unwrap()).unwrap();
        let long_para = "word ".repeat(300);
        editions[0].chapters[0].text = format!("# One\n\n## First\n\n{long_para}\n\n## Second\n\n{long_para}\n\n## Third\n\nShort.\n");
        let html = reading_mode(&editions[0], &editions);
        let ids: Vec<_> = html.split("id=\"").skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let unique: std::collections::BTreeSet<_> = ids.iter().copied().collect();
        assert_eq!(ids.len(), unique.len(), "duplicate ids: {ids:?}");
        assert!(unique.contains("t1") && unique.contains("t2") && unique.contains("t3"), "{unique:?}");
    }

    #[test]
    fn raw_html_and_unsafe_links_are_stripped() {
        let html = render(
            "# T\n\n<script>alert(1)</script>\n\nSee [bad](javascript:alert(1)) and [good](https://example.org).\n",
            1,
        );
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("javascript:"), "{html}");
        assert!(html.contains("bad") && html.contains("href=\"https://example.org\""), "{html}");
    }
}
