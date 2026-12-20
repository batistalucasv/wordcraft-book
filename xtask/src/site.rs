//! The website: the same editions as the docx, as plain HTML pages with no scripts.

use crate::{
    edition::{Edition, EditionChapter},
    text,
};
use pulldown_cmark::{html, Event, Options, Parser, Tag, TagEnd};
use std::{fs, path::Path};

const STYLE: &str = "\
:root{color-scheme:light dark;--ink:#242424;--soft:#4d4d4d;--paper:#fff;--surface:#f9f9f9;--line:#e1e1e1;--brand:#3b5bdb;--link:#2b47b5;--accent:#2b47b5;--warn:#c2591b;--tip:#1e7e48;--note:#eef2fc;--code-bg:#dde3f8;--warn-bg:#fdf3ec;--tip-bg:#edf7f1;--th-bg:#3b5bdb;--th-ink:#fff;--btn-bg:#3b5bdb;--btn-bg-hover:#2b47b5;--btn-ink:#fff}
@media(prefers-color-scheme:dark){:root{--ink:#eee;--soft:#d2d2d2;--paper:#292929;--surface:#1f1f1f;--line:#3a3a3a;--brand:#7a93f0;--link:#9cb0f5;--accent:#9cb0f5;--warn:#e07a3f;--tip:#5bc269;--note:#2e3a66;--code-bg:#2e3a66;--warn-bg:#291d16;--tip-bg:#152418;--th-bg:#2e3a66;--th-ink:#eee;--btn-bg:#7a93f0;--btn-bg-hover:#9cb0f5;--btn-ink:#11162e}}
*{box-sizing:border-box}
body{margin:0 auto;max-width:46rem;padding:1.75rem 1.5rem 3rem;font:1.0625rem/1.75 'Inter',system-ui,-apple-system,sans-serif;color:var(--ink);background:var(--paper);overflow-wrap:break-word}
a{color:var(--link);text-underline-offset:2px}a:hover{color:var(--brand)}
h1,h2,h3{line-height:1.22;color:var(--brand);letter-spacing:-.015em}
h1{font-size:2.05rem;padding-bottom:.55rem;margin-bottom:1.25rem;border-bottom:2px solid var(--brand);position:relative}
h2{color:var(--link);font-size:1.4rem;margin-top:2.75rem;padding-bottom:.3rem;border-bottom:1px solid var(--line)}
h3{font-size:1.12rem;margin-top:1.9rem}
p{text-align:justify;hyphens:auto;text-wrap:pretty}
.book-hero{padding:1.6rem 1.75rem;margin:1.5rem 0 2rem;background:var(--surface);border:1px solid var(--line);border-top:5px solid var(--brand);border-radius:6px;box-shadow:0 6px 20px rgba(36,36,36,.06)}
.hero-cover{display:block;width:100%;height:auto;margin:0 0 1.25rem;border-radius:4px;border:1px solid var(--line)}
.book-eyebrow{margin:0 0 .45rem;font-size:.75rem;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:var(--accent);text-align:left}
.book-hero h1{margin:0 0 .45rem;padding:0;border:none;font-size:2.15rem}
.book-sub{margin:0 0 1.25rem;color:var(--soft);font-size:1.1rem;text-align:left}
.book-actions{display:flex;flex-wrap:wrap;gap:.6rem;align-items:center}
.btn-primary{display:inline-block;padding:.5rem 1.05rem;background:var(--btn-bg);color:var(--btn-ink);text-decoration:none;border-radius:999px;font-weight:600;font-size:.95rem}
.btn-primary:hover{background:var(--btn-bg-hover);color:var(--btn-ink)}
.dl-group{display:inline-flex;flex-wrap:wrap;gap:.45rem;align-items:center;color:var(--soft);font-size:.92rem;margin-left:.25rem}
.dl-pill{display:inline-block;padding:.35rem .75rem;border:1px solid var(--line);background:var(--paper);border-radius:999px;text-decoration:none;font-weight:600;font-size:.82rem;text-transform:uppercase;letter-spacing:.04em}
.dl-pill:hover{border-color:var(--link)}
nav,footer{display:flex;flex-wrap:wrap;gap:.5rem 1.25rem;color:var(--soft);font-size:.92rem}
nav{border-bottom:1px solid var(--line);padding-bottom:.75rem;margin-bottom:1.5rem}
footer{border-top:1px solid var(--line);margin-top:3rem;padding-top:.85rem}
blockquote{margin:1.25rem 0;padding:.65rem 1.1rem;border-left:4px solid var(--brand);background:var(--note);border-radius:0 6px 6px 0}
blockquote.callout-tip{border-left-color:var(--tip);background:var(--tip-bg)}
blockquote.callout-warn{border-left-color:var(--warn);background:var(--warn-bg)}
blockquote p{text-align:left;margin:.35rem 0}
code{font:.88em/1.3 'JetBrains Mono',ui-monospace,SFMono-Regular,Consolas,monospace;color:var(--link);background:var(--code-bg);border:1px solid var(--line);border-radius:4px;padding:.08em .35em}
pre{background:var(--surface);border:1px solid var(--line);border-radius:6px;padding:.75rem 1rem;overflow-x:auto}
pre code{background:none;border:none;padding:0;font-size:.9em}
.wide{overflow-x:auto;margin:1.25rem 0}
table{width:100%;border-collapse:collapse;font-size:.95rem}
th,td{border:1px solid var(--line);padding:.5rem .75rem;text-align:left;vertical-align:top}
thead th{background:var(--th-bg);color:var(--th-ink);border-color:var(--th-bg);font-weight:600}
tbody tr:nth-child(even){background:var(--surface)}
figure{margin:1.6rem 0;padding:.75rem;background:var(--surface);border:1px solid var(--line);border-radius:6px;text-align:center}
img{max-width:100%;height:auto;border-radius:3px}
figcaption{color:var(--soft);font-size:.9rem;font-style:italic;margin-top:.55rem}
.toc,.toc ul{list-style:none;padding-left:0}
.toc > li{margin:.85rem 0;padding:.75rem 1rem;background:var(--surface);border:1px solid var(--line);border-left:3px solid var(--link);border-radius:4px}
.toc > li > a{font-weight:700;font-size:1.05rem;color:var(--brand);text-decoration:none}
.toc > li > a:hover{text-decoration:underline}
.toc ul{margin-top:.45rem;padding-left:1.1rem;display:grid;gap:.2rem}
.toc ul a{text-decoration:none;font-size:.94rem;color:var(--ink)}
.toc ul a:hover{color:var(--link);text-decoration:underline}
.editorial-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(17rem,1fr));gap:1rem;margin:2rem 0 1.5rem}
.book-card,.book-back{padding:1.25rem 1.4rem;background:var(--surface);border:1px solid var(--line);border-radius:6px}
.book-card h3,.book-card h4,.book-back h2,.book-back h3{margin-top:0;text-align:left}
.book-card h3{font-size:1.12rem;margin-bottom:.6rem;color:var(--brand)}
.book-card h4{font-size:.98rem;margin:1rem 0 .4rem;color:var(--link)}
.book-card p,.book-back p{text-align:left;margin:.45rem 0;font-size:.95rem}
.book-back{margin:1.75rem 0 0;border-top:5px solid var(--link)}
.book-back h2{border-bottom:none;padding-bottom:0;margin-bottom:.35rem;font-size:1.45rem;color:var(--brand)}
.book-back h3{font-size:1.05rem;margin:1.1rem 0 .45rem;color:var(--link)}
.book-back ul{margin:.4rem 0 0;padding-left:1.2rem;display:grid;gap:.35rem;font-size:.95rem}
.meta-list{margin:.5rem 0 .85rem;display:grid;gap:.35rem;font-size:.93rem}
.meta-list div{display:flex;flex-wrap:wrap;gap:.35rem}
.meta-list dt{font-weight:700;color:var(--brand)}
.meta-list dd{margin:0;color:var(--ink)}
.catalog-box{margin:.85rem 0;padding:.85rem 1rem;background:var(--paper);border:1px solid var(--link);border-radius:5px;font-size:.88rem;line-height:1.55}
.catalog-title{margin:0 0 .45rem;font-size:.76rem;font-weight:700;letter-spacing:.08em;text-transform:uppercase;color:var(--link)}
.catalog-box p{margin:.35rem 0;text-align:left}
.link-list{margin:.4rem 0 .85rem;padding-left:1.15rem;display:grid;gap:.25rem;font-size:.92rem}";

const READ_STYLE: &str = "\
:root{color-scheme:light dark;--ink:#242424;--soft:#4d4d4d;--paper:#fff;--desk:#e6e6e6;--surface:#f9f9f9;--line:#e1e1e1;--brand:#3b5bdb;--link:#2b47b5;--accent:#2b47b5;--warn:#c2591b;--tip:#1e7e48;--note:#eef2fc;--code-bg:#dde3f8;--warn-bg:#fdf3ec;--tip-bg:#edf7f1;--th-bg:#3b5bdb;--th-ink:#fff}
@media(prefers-color-scheme:dark){:root{--ink:#eee;--soft:#d2d2d2;--paper:#292929;--desk:#141414;--surface:#1f1f1f;--line:#3a3a3a;--brand:#7a93f0;--link:#9cb0f5;--accent:#9cb0f5;--warn:#e07a3f;--tip:#5bc269;--note:#2e3a66;--code-bg:#2e3a66;--warn-bg:#291d16;--tip-bg:#152418;--th-bg:#2e3a66;--th-ink:#eee}}
*{box-sizing:border-box}
body{margin:0;height:100dvh;overflow:hidden;font:1.04rem/1.75 Georgia,'Times New Roman',serif;color:var(--ink);background:var(--desk)}
a{color:var(--link)}
.read-bar{position:fixed;top:.65rem;left:1rem;right:1rem;z-index:10;display:flex;flex-wrap:wrap;gap:.5rem .75rem;font:0.85rem/1.2 'Inter',system-ui,-apple-system,sans-serif;pointer-events:none}
.read-bar a{pointer-events:auto;color:var(--soft);text-decoration:none;background:var(--paper);border:1px solid var(--line);border-radius:999px;padding:.28rem .78rem;opacity:.92;box-shadow:0 2px 6px rgba(36,36,36,.08)}
.read-bar a:hover{opacity:1;color:var(--brand);border-color:var(--link)}
.book-stage{display:flex;overflow-x:auto;overflow-y:hidden;scroll-snap-type:x mandatory;scroll-behavior:smooth;height:100dvh;width:100vw;scrollbar-width:none}
.book-stage:focus-visible{outline:2px solid var(--link);outline-offset:-2px}
@media(prefers-reduced-motion:reduce){.book-stage{scroll-behavior:auto}}
.book-stage::-webkit-scrollbar{display:none}
.book-page{flex:0 0 100vw;width:100vw;height:100dvh;scroll-snap-align:start;scroll-snap-stop:always;display:grid;grid-template-columns:minmax(2.5rem,1fr) minmax(0,43rem) minmax(2.5rem,1fr);align-items:center;justify-items:center;padding:2.4rem .5rem 1rem}
.turn{display:flex;align-items:center;justify-content:center;width:2.5rem;height:4.5rem;font:2rem/1 'Inter',system-ui,-apple-system,sans-serif;color:var(--soft);text-decoration:none;border-radius:6px;user-select:none}
a.turn:hover{color:var(--brand);background:var(--paper)}
.sheet{width:100%;height:min(86dvh,55rem);overflow-y:auto;scrollbar-color:var(--soft) transparent;scrollbar-width:thin;padding:2.6rem 3.1rem;background:var(--paper);border:1px solid var(--line);border-radius:5px;box-shadow:inset 12px 0 22px -18px rgba(36,36,36,.22),0 16px 38px rgba(36,36,36,.12);display:flex;flex-direction:column;justify-content:space-between;overflow-wrap:break-word}
.sheet-body h1,.sheet-body h2,.sheet-body h3{font-family:'Inter',system-ui,-apple-system,sans-serif;line-height:1.22;margin-top:0;color:var(--brand);letter-spacing:-.015em}
.sheet-body h1{font-size:1.85rem;padding-bottom:.45rem;margin-bottom:1.1rem;border-bottom:2px solid var(--brand)}
.sheet-body h2{color:var(--link);font-size:1.3rem;margin-top:2.2rem;padding-bottom:.25rem;border-bottom:1px solid var(--line)}
.sheet-body h3{font-size:1.08rem;margin-top:1.55rem}
.sheet-body > :first-child{margin-top:0}
.sheet-body:not(.cover) p{text-align:justify;hyphens:auto;text-wrap:pretty}
.sheet-body blockquote{margin:1.1rem 0;padding:.55rem 1rem;border-left:4px solid var(--brand);background:var(--note);border-radius:0 5px 5px 0}
.sheet-body blockquote.callout-tip{border-left-color:var(--tip);background:var(--tip-bg)}
.sheet-body blockquote.callout-warn{border-left-color:var(--warn);background:var(--warn-bg)}
.sheet-body blockquote p{text-align:left;margin:.3rem 0}
.sheet-body code{font:.86em/1.3 'JetBrains Mono',ui-monospace,SFMono-Regular,Consolas,monospace;color:var(--link);background:var(--code-bg);border:1px solid var(--line);border-radius:4px;padding:.06em .32em}
.sheet-body pre{background:var(--surface);border:1px solid var(--line);border-radius:5px;padding:.65rem .9rem;overflow-x:auto}
.sheet-body pre code{background:none;border:none;padding:0;font-size:.88em}
.wide{overflow-x:auto;margin:1rem 0}
table{width:100%;border-collapse:collapse;font:0.9rem/1.45 'Inter',system-ui,-apple-system,sans-serif}
th,td{border:1px solid var(--line);padding:.42rem .65rem;text-align:left;vertical-align:top}
thead th{background:var(--th-bg);color:var(--th-ink);border-color:var(--th-bg);font-weight:600}
tbody tr:nth-child(even){background:var(--surface)}
figure{margin:1.2rem 0;padding:.6rem;background:var(--surface);border:1px solid var(--line);border-radius:5px;text-align:center}
img{max-width:100%;height:auto;border-radius:2px}
figcaption{color:var(--soft);font:italic .88rem/1.4 'Inter',system-ui,-apple-system,sans-serif;margin-top:.45rem}
.cover{height:100%;justify-content:center;text-align:center;gap:.7rem;border-top:6px solid var(--link);padding-top:1.25rem}
.cover-eyebrow{margin:0;font:700 .78rem/1.2 'Inter',system-ui,-apple-system,sans-serif;letter-spacing:.18em;text-transform:uppercase;color:var(--accent)}
.cover h1{font-size:2.2rem;margin:.15rem 0 0;padding:0;border:none}
.cover-rule{width:3.5rem;height:3px;background:var(--accent);margin:.25rem auto;border-radius:2px}
.cover-sub{color:var(--soft);font-size:1.12rem;margin:0}
.cover-art{display:block;width:min(100%,26rem);height:auto;margin:.6rem auto .2rem;border-radius:4px;border:1px solid var(--line);box-shadow:0 6px 18px rgba(36,36,36,.12)}
.cover-credit{color:var(--soft);font:0.86rem/1.4 'Inter',system-ui,-apple-system,sans-serif;margin-top:1.1rem;padding-top:.75rem;border-top:1px solid var(--line)}
.front-matter h2{font-size:1.35rem;margin-top:0;margin-bottom:.85rem}
.front-matter h3{font-size:1.05rem;margin-top:1.35rem;margin-bottom:.35rem;color:var(--link)}
.front-matter p{text-align:left}
.front-meta-box{padding:.75rem 1rem;background:var(--note);border-left:3px solid var(--link);border-radius:0 5px 5px 0;font-size:.92rem;color:var(--ink);margin:.85rem 0}
.back-cover{height:100%;justify-content:center;border-top:6px solid var(--link);padding-top:1.2rem}
.back-cover h2{border:none;padding:0;margin:.2rem 0 .25rem;font-size:1.65rem;color:var(--brand)}
.back-cover .cover-sub{font-size:1.02rem;margin-bottom:.75rem}
.back-cover .cover-rule{margin:.35rem 0 .9rem}
.back-cover h3{font-size:1rem;color:var(--link);margin:1rem 0 .45rem}
.back-cover p{text-align:left}
.back-highlights{margin:.25rem 0 1.25rem;padding-left:1.2rem;display:grid;gap:.35rem;font:.94rem/1.5 'Inter',system-ui,-apple-system,sans-serif}
.back-meta{padding:.75rem 1rem;background:var(--note);border-left:3px solid var(--link);border-radius:0 5px 5px 0;font:.84rem/1.45 'Inter',system-ui,-apple-system,sans-serif;color:var(--soft)}
.meta-list{margin:.4rem 0 .75rem;display:grid;gap:.28rem;font:.88rem/1.45 'Inter',system-ui,-apple-system,sans-serif}
.meta-list div{display:flex;flex-wrap:wrap;gap:.3rem}
.meta-list dt{font-weight:700;color:var(--brand)}
.meta-list dd{margin:0}
.catalog-box{margin:.75rem 0;padding:.75rem .95rem;background:var(--surface);border:1px solid var(--link);border-radius:4px;font:.84rem/1.5 'Inter',system-ui,-apple-system,sans-serif}
.catalog-title{margin:0 0 .35rem;font:700 .72rem/1.2 'Inter',system-ui,-apple-system,sans-serif;letter-spacing:.08em;text-transform:uppercase;color:var(--link)}
.catalog-box p{margin:.25rem 0;text-align:left}
.link-list{margin:.35rem 0 .75rem;padding-left:1.15rem;display:grid;gap:.2rem;font:.86rem/1.45 'Inter',system-ui,-apple-system,sans-serif}
.sheet-foot{display:flex;justify-content:space-between;gap:1rem;padding-top:.85rem;margin-top:1.5rem;border-top:1px solid var(--line);color:var(--soft);font:0.78rem/1.2 'Inter',system-ui,-apple-system,sans-serif}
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
        if let Some(cover) = &edition.cover {
            copy(cover, &root.join("cover.png"))?;
        }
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
                copy(
                    &crate::book::figure_path(&chapter.folder, edition.locale.as_deref(), figure.file),
                    &page.join(figure.file),
                )?;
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
    let cover = edition
        .cover
        .as_ref()
        .map_or("", |_| "<img class=\"hero-cover\" src=\"cover.png\" alt=\"\">\n");
    let mut body = format!(
        "<header class=\"book-hero\">\n{cover}<p class=\"book-eyebrow\">WordCraft</p>\n<h1>{}</h1>\n<p class=\"book-sub\">{}</p>\n",
        escape(&edition.title),
        escape(&edition.subtitle)
    );
    if !edition.chapters.is_empty() {
        let file = |extension: &str| format!("<a class=\"dl-pill\" href=\"{0}.{extension}\">{extension}</a>", edition.file_name);
        body.push_str(&format!(
            "<div class=\"book-actions\"><a class=\"btn-primary\" href=\"read/index.html\">{}</a><span class=\"dl-group\">{}: {} {}</span></div>\n</header>\n<h2>{}</h2>\n<ul class=\"toc\">\n",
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
        let figure_groups = list_of_figures_html(edition);
        if !figure_groups.is_empty() {
            body.push_str(&format!(
                "<h2>{}</h2>\n<ul class=\"toc\">\n{figure_groups}</ul>\n",
                escape(&edition.labels.list_of_figures)
            ));
        }
        let highlights = back_highlights_html(edition);
        let links = links_html(edition);
        body.push_str(&format!(
            "<div class=\"editorial-grid\">\n\
             <section class=\"book-card\">\n\
             <h3>{}</h3>\n\
             {}\n\
             {}\n\
             <h4>{}</h4>\n\
             <p>{}</p>\n\
             <p>{}</p>\n\
             <p>{}</p>\n\
             </section>\n\
             <section class=\"book-card\">\n\
             {}\n\
             <h4>{}</h4>\n\
             {}\n\
             </section>\n\
             </div>\n\
             <section class=\"book-back\">\n\
             <p class=\"book-eyebrow\">WordCraft</p>\n\
             <h2>{}</h2>\n\
             <p class=\"book-sub\">{}</p>\n\
             <p>{}</p>\n\
             <h3>{}</h3>\n\
             <ul>{highlights}</ul>\n\
             <h3>{}</h3>\n\
             {links}\n\
             </section>\n",
            escape(&edition.labels.authorship_heading),
            authorship_html(edition),
            catalog_html(edition),
            escape(&edition.labels.colophon),
            escape(&edition.labels.colophon_body),
            escape(&edition.labels.license_notice),
            escape(&edition.labels.trademark_notice),
            how_to_read_html(edition, "h3", "h4"),
            escape(&edition.labels.project_links_heading),
            links,
            escape(&edition.title),
            escape(&edition.subtitle),
            escape(&edition.labels.back_blurb),
            escape(&edition.labels.inside_this_guide),
            escape(&edition.labels.project_links_heading),
        ));
    } else {
        body.push_str("</header>\n");
    }
    let up = if edition.locale.is_some() { "../" } else { "" };
    page(edition, &edition.title, &languages(edition, editions, up, ""), &body)
}

fn how_to_read_html(edition: &Edition, heading_tag: &str, sub_tag: &str) -> String {
    let mut examples = String::new();
    let md = format!(
        "{}\n\n{}\n\n> {}\n\n> {}\n\n> {}\n",
        edition.labels.conventions_examples,
        edition.labels.conventions_callouts,
        edition.labels.callout_note_example,
        edition.labels.callout_tip_example,
        edition.labels.callout_warning_example,
    );
    push_markdown(&mut examples, &md);
    format!(
        "<{heading_tag}>{}</{heading_tag}>\n<p>{}</p>\n<{sub_tag}>{}</{sub_tag}>\n<p>{}</p>\n{examples}",
        escape(&edition.labels.how_to_read),
        escape(&edition.labels.how_to_read_overview),
        escape(&edition.labels.conventions),
        escape(&edition.labels.conventions_shortcuts),
    )
}

fn list_of_figures_html(edition: &Edition) -> String {
    let mut out = String::new();
    let mut fig_num = 0usize;
    for (chapter_idx, chapter) in edition.chapters.iter().enumerate() {
        let chapter_num = chapter_idx + 1;
        let address = format!("{}/index.html", chapter.name);
        let mut items = String::new();
        for fig in chapter.text.lines().filter_map(text::figure) {
            fig_num += 1;
            let label = format!("{} {fig_num}: {}", edition.labels.figure, text::visible(fig.caption));
            items.push_str(&format!("<li><a href=\"{address}#fig-{fig_num}\">{}</a></li>", escape(&label)));
        }
        if !items.is_empty() {
            out.push_str(&format!(
                "<li><a href=\"{address}\">{chapter_num}. {}</a>\n<ul>{items}</ul></li>\n",
                escape(&title(chapter))
            ));
        }
    }
    out
}

fn chapter_page(edition: &Edition, editions: &[Edition], index: usize) -> String {
    let chapter = &edition.chapters[index];
    let chapter_num = index + 1;
    let fig_offset: usize = edition.chapters[..index]
        .iter()
        .map(|c| c.text.lines().filter_map(text::figure).count())
        .sum();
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
    let body = format!("{}<nav>{around}</nav>\n", render_with_offset(&chapter.text, chapter_num, fig_offset));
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
            .replace("</table>", "</table></div>")
            .replace("<blockquote>\n<p><strong>Tip:", "<blockquote class=\"callout-tip\">\n<p><strong>Tip:")
            .replace("<blockquote>\n<p><strong>Dica:", "<blockquote class=\"callout-tip\">\n<p><strong>Dica:")
            .replace(
                "<blockquote>\n<p><strong>Warning:",
                "<blockquote class=\"callout-warn\">\n<p><strong>Warning:",
            )
            .replace(
                "<blockquote>\n<p><strong>Aviso:",
                "<blockquote class=\"callout-warn\">\n<p><strong>Aviso:",
            ),
    );
}

#[cfg(test)]
fn render(markdown: &str, chapter_num: usize) -> String {
    render_with_offset(markdown, chapter_num, 0)
}

/// The chapter as HTML. Topics get the ids `t1`, `t2`…, and figures `fig-1`, `fig-2`…, the same in every language.
fn render_with_offset(markdown: &str, chapter_num: usize, fig_offset: usize) -> String {
    let (mut topic_id, mut chapter_topic, mut figure_id) = (0, 0, fig_offset);
    render_with_figure_prefix(markdown, "", chapter_num, &mut topic_id, &mut chapter_topic, &mut figure_id)
}

fn render_with_figure_prefix(
    markdown: &str,
    figure_prefix: &str,
    chapter_num: usize,
    topic_id: &mut usize,
    chapter_topic: &mut usize,
    figure_id: &mut usize,
) -> String {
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
            *figure_id += 1;
            let file = escape(&format!("{figure_prefix}{}", figure.file));
            let (alt, caption) = (escape(figure.alt), escape(&text::visible(figure.caption)));
            out.push_str(&format!(
                "<figure id=\"fig-{figure_id}\"><img src=\"{file}\" alt=\"{alt}\"><figcaption>{caption}</figcaption></figure>\n"
            ));
        } else if let Some(rest) = line.strip_prefix("# ") {
            source.push_str(&format!("# {chapter_num}. {rest}\n"));
        } else if let Some(rest) = line.strip_prefix("## ") {
            *topic_id += 1;
            *chapter_topic += 1;
            source.push_str(&format!("## {chapter_num}.{chapter_topic} {rest} {{#t{topic_id}}}\n"));
        } else if let Some(callout) = normalize_callout_line(line) {
            source.push_str(&callout);
            source.push('\n');
        } else {
            source.push_str(line);
            source.push('\n');
        }
    }
    push_markdown(&mut out, &source);
    out
}

fn normalize_callout_line(line: &str) -> Option<String> {
    for (prefix, bold_prefix) in [
        ("Tip: ", "**Tip:** "),
        ("Dica: ", "**Dica:** "),
        ("Note: ", "**Note:** "),
        ("Nota: ", "**Nota:** "),
        ("Warning: ", "**Warning:** "),
        ("Aviso: ", "**Aviso:** "),
    ] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return Some(format!("> {bold_prefix}{rest}"));
        }
    }
    None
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

#[derive(Clone, Copy)]
enum SheetKind {
    Cover,
    Matter,
    Body,
    BackCover,
}

fn authorship_html(edition: &Edition) -> String {
    let rows: String = edition
        .authorship_rows()
        .into_iter()
        .map(|(label, value)| format!("<div><dt>{}:</dt><dd>{}</dd></div>", escape(&label), escape(&value)))
        .collect();
    let disclaimer = if edition.publication.disclaimer.is_empty() {
        String::new()
    } else {
        format!("<div class=\"front-meta-box\">{}</div>", escape(&edition.publication.disclaimer))
    };
    format!("<dl class=\"meta-list\">{rows}</dl>{disclaimer}")
}

fn catalog_html(edition: &Edition) -> String {
    let paragraphs: String = edition.cataloging_card().lines().map(|line| format!("<p>{}</p>", escape(line))).collect();
    format!(
        "<div class=\"catalog-box\"><p class=\"catalog-title\">{}</p>{paragraphs}</div>",
        escape(&edition.labels.cataloging_heading),
    )
}

fn links_html(edition: &Edition) -> String {
    let items: String = edition
        .link_entries()
        .into_iter()
        .filter(|(_, url)| is_safe_link(url))
        .map(|(label, url)| format!("<li>{}: <a href=\"{1}\">{1}</a></li>", escape(label), escape(url)))
        .collect();
    format!("<ul class=\"link-list\">{items}</ul>")
}

fn back_highlights_html(edition: &Edition) -> String {
    edition
        .labels
        .back_highlights()
        .into_iter()
        .map(|item| format!("<li>{}</li>", escape(item.trim_start_matches("• "))))
        .collect()
}

fn reading_mode(edition: &Edition, editions: &[Edition]) -> String {
    let cover_art = edition
        .cover
        .as_ref()
        .map_or("", |_| "<img class=\"cover-art\" src=\"../cover.png\" alt=\"\">\n");
    let about_page = format!(
        "<h2>{}</h2>\n<h3>{} — {}</h3>\n{}\n{}\n<h3>{}</h3>\n{}\n<h3>{}</h3>\n<p>{}</p>\n<div class=\"front-meta-box\">{}<br>{}</div>\n",
        escape(&edition.labels.authorship_heading),
        escape(&edition.title),
        escape(&edition.subtitle),
        authorship_html(edition),
        catalog_html(edition),
        escape(&edition.labels.project_links_heading),
        links_html(edition),
        escape(&edition.labels.colophon),
        escape(&edition.labels.colophon_body),
        escape(&edition.labels.license_notice),
        escape(&edition.labels.trademark_notice),
    );
    let guide_page = how_to_read_html(edition, "h2", "h3");
    let highlights = back_highlights_html(edition);
    let back_links: String = edition
        .link_entries()
        .into_iter()
        .filter(|(_, url)| is_safe_link(url))
        .map(|(label, url)| format!("{}: <a href=\"{1}\">{1}</a>", escape(label), escape(url)))
        .collect::<Vec<_>>()
        .join("<br>");
    let organizer = if edition.publication.organizer.is_empty() {
        String::new()
    } else {
        format!(
            "{}: {}<br>",
            escape(&edition.labels.organizer_label),
            escape(&edition.publication.organizer)
        )
    };
    let back_page = format!(
        "<p class=\"cover-eyebrow\">WordCraft</p>\n<h2>{}</h2>\n<p class=\"cover-sub\">{}</p>\n<div class=\"cover-rule\"></div>\n<p>{}</p>\n<h3>{}</h3>\n<ul class=\"back-highlights\">{highlights}</ul>\n<div class=\"back-meta\">{organizer}{}<br>{back_links}<br>{}</div>\n",
        escape(&edition.title),
        escape(&edition.subtitle),
        escape(&edition.labels.back_blurb),
        escape(&edition.labels.inside_this_guide),
        escape(&edition.edition_line()),
        escape(&edition.credit),
    );
    let mut pages: Vec<(String, String, SheetKind)> = vec![
        (
            edition.title.clone(),
            format!(
                "<p class=\"cover-eyebrow\">WordCraft</p>\n<h1>{}</h1>\n<div class=\"cover-rule\"></div>\n<p class=\"cover-sub\">{}</p>\n{cover_art}<p class=\"cover-credit\">{}</p>\n",
                escape(&edition.title),
                escape(&edition.subtitle),
                escape(&edition.credit)
            ),
            SheetKind::Cover,
        ),
        (edition.labels.about_edition.clone(), about_page, SheetKind::Matter),
        (edition.labels.how_to_read.clone(), guide_page, SheetKind::Matter),
    ];
    let (mut topic_id, mut figure_id) = (0, 0);
    for (chapter_idx, chapter) in edition.chapters.iter().enumerate() {
        let chapter_num = chapter_idx + 1;
        let mut chapter_topic = 0;
        let chapter_title = format!("{chapter_num}. {}", title(chapter));
        let prefix = format!("../{}/", chapter.name);
        for chunk in paginate(&markdown_blocks(&chapter.text), 1400) {
            pages.push((
                chapter_title.clone(),
                render_with_figure_prefix(&chunk, &prefix, chapter_num, &mut topic_id, &mut chapter_topic, &mut figure_id),
                SheetKind::Body,
            ));
        }
    }
    pages.push((edition.title.clone(), back_page, SheetKind::BackCover));
    let total = pages.len();
    let mut stage = String::new();
    for (idx, (running_title, body, kind)) in pages.into_iter().enumerate() {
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
        let body_class = match kind {
            SheetKind::Cover => "sheet-body cover",
            SheetKind::Matter => "sheet-body front-matter",
            SheetKind::Body => "sheet-body",
            SheetKind::BackCover => "sheet-body back-cover",
        };
        let foot = match kind {
            SheetKind::Cover | SheetKind::BackCover => String::new(),
            SheetKind::Matter | SheetKind::Body => format!(
                "\n<footer class=\"sheet-foot\"><span>{}</span><span>{n} / {total}</span></footer>",
                escape(&running_title)
            ),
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
            "Autoria e Editoração",
            "Ficha Catalográfica (Modelo)",
            "Links do Projeto e Ecossistema",
            "Como Ler Este Livro",
            "O Que Você Vai Aprender",
            "sheet-body back-cover",
            "id=\"p1\"",
            "id=\"p2\"",
            "href=\"index.html#p2\"",
            "<span>2 / ",
            "1. Primeiro capítulo",
        ] {
            assert!(book_mode.contains(piece), "{piece}");
        }
        assert!(!book_mode.contains("<span>1 / "), "cover page must not show 1 / N footer");
        let last_sheet = book_mode.rsplit("<section class=\"book-page\"").next().unwrap();
        assert!(
            last_sheet.contains("sheet-body back-cover") && !last_sheet.contains("sheet-foot"),
            "back cover must not show a footer"
        );
        let toc = fs::read_to_string(site.join("index.html")).unwrap();
        assert!(
            toc.contains("1. First chapter")
                && toc.contains("2. Second chapter")
                && toc.contains("List of Figures")
                && toc.contains("01-first/index.html#fig-1")
                && toc.contains("Authorship and Publishing")
                && toc.contains("Cataloging-in-Publication (Template)")
                && toc.contains("https://github.com/storytold/wordcraft")
                && toc.contains("https://craft.wiki/")
                && toc.contains("batistalucasv")
                && toc.contains("How to Read This Book")
                && toc.contains("Inside This Guide"),
            "{toc}"
        );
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

    #[test]
    fn callouts_get_tip_and_warning_classes_and_dark_surfaces_have_contrast() {
        let html = render("> **Tip:** Save often.\n\n> **Aviso:** Guarde uma cópia.\n\n> **Note:** Plain note.\n", 1);
        assert!(html.contains("<blockquote class=\"callout-tip\">"), "{html}");
        assert!(html.contains("<blockquote class=\"callout-warn\">"), "{html}");
        assert!(html.contains("<blockquote>\n<p><strong>Note:</strong>"), "{html}");
        assert!(STYLE.contains("--th-bg:#2e3a66;--th-ink:#eee;--btn-bg:#7a93f0;--btn-bg-hover:#9cb0f5;--btn-ink:#11162e"));
        assert!(READ_STYLE.contains("--th-bg:#2e3a66;--th-ink:#eee"));
        assert!(STYLE.contains("--code-bg:#dde3f8") && STYLE.contains("code{font:"));
        assert!(READ_STYLE.contains("--code-bg:#2e3a66") && READ_STYLE.contains(".sheet-body code{font:"));
        assert!(READ_STYLE.contains("scrollbar-color:var(--soft) transparent"));

        let unquoted = render(
            "Tip: Inline tip.\n\nDica: Dica direta.\n\nNote: Inline note.\n\nAviso: Aviso direto.\n",
            1,
        );
        assert!(
            unquoted.contains("<blockquote class=\"callout-tip\">\n<p><strong>Tip:</strong> Inline tip.</p>"),
            "{unquoted}"
        );
        assert!(
            unquoted.contains("<blockquote class=\"callout-tip\">\n<p><strong>Dica:</strong> Dica direta.</p>"),
            "{unquoted}"
        );
        assert!(
            unquoted.contains("<blockquote>\n<p><strong>Note:</strong> Inline note.</p>"),
            "{unquoted}"
        );
        assert!(
            unquoted.contains("<blockquote class=\"callout-warn\">\n<p><strong>Aviso:</strong> Aviso direto.</p>"),
            "{unquoted}"
        );
    }

    #[test]
    fn site_copies_and_renders_cover_artwork_when_present() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture");
        let mut editions = Edition::all(&Book::load(&fixture).unwrap()).unwrap();
        let cover_src = fixture.join("chapters/01-first/figures/square.png");
        for e in &mut editions {
            e.cover = Some(cover_src.clone());
        }
        let dist = std::env::temp_dir().join(format!("wordcraft-book-cover-site-{}", std::process::id()));
        for edition in &editions {
            for extension in ["docx", "pdf"] {
                write(&dist.join(format!("{}.{extension}", edition.file_name)), "").unwrap();
            }
        }
        build(&editions, &dist).unwrap();
        let site = dist.join("site");
        assert!(site.join("cover.png").is_file());
        assert!(fs::read_to_string(site.join("index.html")).unwrap().contains("src=\"cover.png\""));
        assert!(fs::read_to_string(site.join("read/index.html")).unwrap().contains("src=\"../cover.png\""));
    }
}
