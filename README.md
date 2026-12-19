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
| `xtask/` | The tool that checks and builds the book |
| `chapters/<chapter>/` | One folder per chapter, like a crate; each arrives with its own pull request |

## Build

You need Rust and `wordcraft-cli` at the version in `book.toml`, on `PATH` or named by `WORDCRAFT_CLI`.

```sh
cargo xtask check    # look for defects in the sources
cargo xtask build    # make the docx and the PDF in dist/
cargo xtask regression            # compare with each chapter's regression.json
cargo xtask regression --update   # accept the change
cargo xtask ci       # everything CI runs
```

CI attaches the docx and the PDF to each run.

## Licence

Text and figures: [CC BY-SA 4.0](LICENSE). Tools: [MIT](LICENSE-MIT-tools). ArtCraft and WordCraft names, logos and icons are trademarks of ArtCraft and are not covered.
