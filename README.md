# The WordCraft Book

A book that explains [WordCraft](https://github.com/storytold/wordcraft), feature by feature, to the people who use it. It is written in English, made to be translated, and WordCraft itself builds it as a `.docx`.

Private and in progress. This is not an official ArtCraft publication.

## How it grows

One step at a time. Each step is an issue and a pull request: first the rules, then the tool and its tests, then one chapter after another. The open issues are the plan.

## Layout

| Path | What |
|---|---|
| `AGENTS.md` | The rules: ArtCraft's shared ones, then this book's |
| `book.toml` | Title, chapter order and the pinned WordCraft version |
| `i18n/` | Translations of the book's own words |
| `xtask/` | The tool that checks and builds the book |
| `chapters/<chapter>/` | One folder per chapter, like a crate; each arrives with its own pull request |

## Build

You need Rust and `wordcraft-cli` at the version in `book.toml`, on `PATH` or named by `WORDCRAFT_CLI`.

```sh
cargo xtask check    # look for defects in the sources
cargo xtask build    # make the docx, the PDF and the website in dist/
cargo xtask regression            # compare with each chapter's regression.json
cargo xtask regression --update   # accept the change
cargo xtask ci       # everything CI runs
```

CI attaches the docx and the PDF to each run. After each merge to `main`, the website is published at <https://batistalucasv.github.io/wordcraft-book/>.

## Translate

English is the source. Each chapter has one catalog per language, `chapters/<chapter>/i18n/<locale>.tsv`, in the format of ArtCraft's craft-i18n: `context<TAB>English<TAB>translation`, with one paragraph, heading, list item, table cell, caption or alt text per row. `i18n/<locale>.tsv` holds the book's own words, such as the title.

- A row that starts with `#` is not translated yet. Delete the `#` and type the translation after the last tab.
- Anything missing shows in English, so a partial translation still builds.
- When the English changes, `cargo xtask i18n --update` adds the new text as untranslated and keeps the old row as `#~`, to copy from.
- Keep links and citations such as `[@osi-osd]`. CI checks them.
- `cargo xtask i18n` shows how much is done.
- To add a language, add its locale to `translations` in `book.toml`, copy `i18n/pt-br.tsv` to `i18n/<locale>.tsv` and translate it, then run `cargo xtask i18n --update`.

## Illustrations

A figure is a line of its own: `![caption](figures/file.png "alt text")`. While drafting a chapter, one that does not exist yet may be marked `![caption](missing/file.png "what it must show")`. In draft preview mode (`cargo xtask check --preview` / `cargo xtask build --preview`), the book shows "Illustration to come" in that place, and the chapter's `missing-figures.md` lists the file, the heading it goes under and what to capture. `cargo xtask figures` counts them for the whole book, and `--update` rewrites the lists.

Release builds and CI (`cargo xtask check`, `cargo xtask build`, `cargo xtask regression`, `cargo xtask ci`) forbid `missing/` placeholders and `"Illustration to come"` notices: every figure must be captured in `figures/` or removed if unsupported in the pinned WordCraft version.

## Licence

Text and figures: [CC BY-SA 4.0](LICENSE). Tools: [MIT](LICENSE-MIT-tools). ArtCraft and WordCraft names, logos and icons are trademarks of ArtCraft and are not covered.
