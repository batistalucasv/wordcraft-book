# The WordCraft Book

A book that explains [WordCraft](https://github.com/storytold/wordcraft), feature by feature, to the people who use it. It is written in English, made to be translated, and WordCraft itself will build it as a `.docx`.

Private and in progress. This is not an official ArtCraft publication.

## How it grows

One step at a time. Each step is an issue and a pull request: first the rules, then the tool and its tests, then one chapter after another. The open issues are the plan.

## Layout

| Path | What |
|---|---|
| `AGENTS.md` | The rules: ArtCraft's shared ones, then this book's |
| `book.toml` | Title, chapter order and the pinned WordCraft version |
| `xtask/` | The tool that checks the book |
| `chapters/<chapter>/` | One folder per chapter, like a crate; each arrives with its own pull request |

## Check

You need Rust. `cargo xtask check` looks for defects in the sources, and `cargo xtask ci` runs everything CI runs.

## Licence

Text and figures: [CC BY-SA 4.0](LICENSE). Tools: [MIT](LICENSE-MIT-tools). ArtCraft and WordCraft names, logos and icons are trademarks of ArtCraft and are not covered.
