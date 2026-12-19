# References in your document

The **References** tab holds the tools that help readers find their way through a long document and check where its facts come from. You use it to build a table of contents, add footnotes and endnotes, cite sources and list a bibliography, caption pictures and tables, and create an index or a table of authorities.

The tab has seven groups, from left to right: **Table of Contents**, **Footnotes**, **Research**, **Citations & Bibliography**, **Captions**, **Index** and **Table of Authorities**. Most of them create **fields**: live blocks that read headings, captions, entries or page numbers from the document and can be refreshed when the text moves.

> **Note:** In the shortcuts of this chapter, `Ctrl` is the Command key on macOS.

![The References tab of the ribbon with its groups from left to right](missing/references-tab.png "The WordCraft 0.21.0 window in the light theme with the References tab open: Table of Contents, Footnotes, Research, Citations & Bibliography, Captions, Index and Table of Authorities")

## Table of contents

A table of contents lists the headings of your document with their page numbers. Instead of typing page numbers by hand and fixing them every time you edit, you let WordCraft read the heading styles and build the list for you.

![A table of contents at the top of a document with the Table of Contents menu open](missing/table-of-contents.png "A document page showing a generated table of contents with dot leaders and page numbers, and the Table of Contents menu open under References > Table of Contents")

### Insert a table of contents

*Table of Contents* inserts the list at the caret. By default, it collects every paragraph that uses **Heading 1**, **Heading 2** and **Heading 3** (see chapter 4 for heading styles).

1. Apply heading styles (**Heading 1**, **Heading 2** and so on) to the titles and subheadings of your document.
1. Click on an empty line where the table of contents must go, usually near the start of the document.
1. Click **References** > **Table of Contents** > **Table of Contents**.

WordCraft inserts the heading (by default **Contents** or **Table of Contents**, depending on your choice) followed by each heading and its page number.

For more control, open the custom table of contents options:

- **Title:** sets the heading above the list (up to 1024 characters).
- **Levels:** sets how many heading levels to include, from 1 to 9.
- **Show page numbers** and **Right align page numbers:** choose whether page numbers appear and whether they line up at the right margin.
- **Tab leader:** picks the line between the heading and the page number: dots, hyphens, underscores or none.
- **Use hyperlinks:** makes each entry clickable so readers can jump straight to that heading.
- **Build from:** chooses whether entries come from **Heading styles**, **Outline levels**, **TC fields** or custom style mappings.

> **Tip:** Put a page break right after the table of contents (`Ctrl+Enter`) so the first chapter starts on a clean page.

### Include or exclude a paragraph

*Add Text* marks a paragraph to appear in the table of contents without changing its style on the page. It also lets you exclude a heading from the table of contents.

1. Click in the paragraph you want to include or hide.
1. Click **References** > **Table of Contents** > **Add Text**.
1. Choose **Do Not Show in Table of Contents**, or pick **Level 1** through **Level 9**.

After you change which paragraphs are included, update the table of contents so the new entry appears.

### Update or remove the table

A table of contents does not update by itself on every keystroke. When you add headings or move text across pages, refresh it.

- **Update Table** (**References** > **Table of Contents** > **Update Table**) refreshes the entries and their page numbers.
- **Update Field** (`F9`) refreshes the field at the caret. When the caret is inside the table of contents, it updates the table.
- **Remove Table of Contents** (**References** > **Table of Contents** > **Remove Table of Contents**) deletes the table of contents from the document.

## Footnotes and endnotes

Notes let you add comments, side remarks or source details without breaking the flow of the main paragraph. **Footnotes** sit at the bottom of the page where they are cited. **Endnotes** sit together at the end of the section or at the end of the document.

![A page with a footnote at the bottom and the Footnotes group on the ribbon](missing/footnotes.png "A document page showing a superscript 1 in the body text, a separator rule and the matching footnote at the bottom of the page, with References > Footnotes visible")

### Insert a footnote or an endnote

*Insert Footnote* and *Insert Endnote* place a superscript mark at the caret and move the caret to the note area so you can type the note.

1. Click right after the word or sentence where the note mark must go, usually after the punctuation.
1. Click **References** > **Footnotes** > **Insert Footnote**, or press `Ctrl+Alt+F`. For an endnote, click **Insert Endnote** or press `Ctrl+Alt+D`.
1. Type the text of the note.
1. Click back in the document body, or double-click the note mark, to continue writing.

You can also enter a **custom mark** instead of automatic numbering when you want a symbol such as a dagger (`†`).

When you insert or delete a note before earlier notes, WordCraft renumbers the automatic marks for you. To delete a note, select its superscript mark in the body text and press `Backspace` or `Delete`.

> **Tip:** Put footnote marks outside periods and commas so the punctuation stays clear and the mark does not split the last word from its period.

### Move between notes

Two buttons in **References** > **Footnotes** help you check notes across a long document:

- **Next Footnote** jumps to the next footnote in the text. The shortcuts are `Alt+Shift+>` and `Alt+Shift+.`.
- **Show Notes** moves the view between the note mark in the body text and the note itself at the bottom of the page or the end of the document.

### Change note format, position and numbering

The *Footnote and Endnote* options let you control how notes look and where they restart. Open them from the dialog launcher at the corner of **References** > **Footnotes**.

- **Location:** footnotes can sit at **Bottom of page** (the default) or **Below text**. Endnotes can sit at **End of document** (the default) or **End of section**.
- **Number format:** choose Arabic numbers (`1, 2, 3`, the default for footnotes), lowercase Roman numerals (`i, ii, iii`, the default for endnotes), uppercase Roman numerals (`I, II, III`), lowercase letters (`a, b, c`) or uppercase letters (`A, B, C`).
- **Start at:** sets the starting number, from `1` to `32767`.
- **Numbering:** **Continuous** counts across the whole document, **Restart each section** starts over in each section and **Restart each page** (footnotes only) starts at the starting number on every page.
- **Apply changes to:** **Whole document** or **This section**.

### Convert footnotes and endnotes

If you decide halfway through a document that all footnotes should be endnotes, or the reverse, you do not have to copy them one by one.

1. Open **References** > **Footnotes** > **Convert Notes** (or click **Convert…** inside the Footnote and Endnote options).
1. Choose **Convert all footnotes to endnotes**, **Convert all endnotes to footnotes** or **Swap footnotes and endnotes**.
1. Confirm the change.

WordCraft moves every note of that kind and renumbers the whole list.

## Citations and bibliography

When you write a paper or a report, **Citations & Bibliography** keeps your sources in one list, formats in-text citations in a chosen style, and generates the bibliography at the end of the document.

![A document with an in-text citation and a bibliography list](missing/citations-bibliography.png "A document page showing an in-text citation such as (Doe 2025) in a paragraph and a formatted Bibliography section below it, with References > Citations & Bibliography open")

### Manage your sources

*Manage Sources* stores the bibliographic details of each book, article, report or web page you cite.

1. Click **References** > **Citations & Bibliography** > **Manage Sources**.
1. Add a new source and choose its **kind** (such as `book` or `article`), then fill in fields such as **Tag**, **Author**, **Title**, **Year**, **Publisher**, **Journal**, **Volume**, **Issue**, **Pages**, **DOI** or **URL**.
1. To reuse sources from an existing Word bibliography file (`Sources.xml`), import that file into the document's list.

Each source has a short **tag**, such as `Doe2025`, so you can cite the same source several times without retyping its details. If you edit a source's details later and update fields, every citation and the bibliography entry update together.

### Insert a citation and choose a style

*Insert Citation* inserts an in-text citation at the caret. *Style* picks the formatting standard used for every citation and for the bibliography.

1. Click where the citation belongs, usually at the end of a clause or sentence.
1. Click **References** > **Citations & Bibliography** > **Style** and pick a style. WordCraft supports twelve built-in styles: `APA`, `Chicago`, `GB/T 7714`, `GOST (name sort)`, `GOST (title sort)`, `Harvard (Anglia)`, `IEEE`, `ISO 690 (author-date)`, `ISO 690 (numerical)`, `MLA`, `SIST02` and `Turabian`.
1. Click **Insert Citation**, choose a saved source (or create a new one on the spot) and optionally add specific **Pages** such as `12` or `45-48`.

For example, the same source can appear as `(Doe 2025)` in author-date styles or as `[1]` in IEEE.

> **Note:** If you already use Zotero, WordCraft also has a separate **Citations** tab for connecting directly to a running Zotero library. A later chapter covers that tab.

### Insert a bibliography

*Bibliography* gathers your saved sources into a formatted reference list at the caret.

1. Click at the end of the document, often on a new page.
1. Click **References** > **Citations & Bibliography** > **Bibliography**.
1. Choose a built-in heading such as **Bibliography**, **References** or **Works Cited**, or set a title of your own.

When you add or edit citations later, click the bibliography and press `F9` (**Update Field**) so the list stays in sync.

### What is not available: Researcher

The **Research** group has a button called **Researcher**. In WordCraft 0.21.0 this feature is not available: clicking it shows a status message explaining that Researcher needs an online service and WordCraft keeps your documents offline.

## Captions

A **caption** is a numbered label above or below a picture, table or equation, such as `Figure 1: The start screen` or `Table 2: Paper sizes`. Once items have captions, WordCraft can build a list of them automatically.

![A picture with a numbered caption below it and a Table of Figures](missing/captions.png "A document page showing an image with a 'Figure 1: ...' caption beneath it and a Table of Figures listing page numbers, with References > Captions visible")

### Add a caption to a figure, table or equation

*Insert Caption* places a numbered caption beside the selected item.

1. Select the picture, table or equation, or place the caret right after it.
1. Click **References** > **Captions** > **Insert Caption**.
1. Choose a **Label:** (**Figure**, **Table**, **Equation**, or a custom label of your own).
1. Type the caption text in **Caption:**.
1. Choose **Position:** (**Below selected item** or **Above selected item**).
1. Optionally open numbering settings to **Exclude label from caption**, change the **Format** (`1, 2, 3`, `a, b, c`, `A, B, C`, `i, ii, iii` or `I, II, III`), or include the **Chapter number** from a heading style with a separator (`-`, `.`, `:`, `—` or `–`).

The number itself is a field (`SEQ`). If you insert a new figure earlier in the document, press `F9` (**Update Field**) or select all (`Ctrl+A`) and press `F9` so later numbers renumber in order.

> **Tip:** To refer to a numbered caption inside a paragraph—such as "see Figure 1"—use **Insert** > **Links** > **Cross-reference** (chapter 5), not plain typed numbers.

### Insert and update a table of figures

*Insert Table of Figures* builds a list of every caption that shares one label, with page numbers, just like a table of contents.

1. Click where the list of figures or tables must go, usually right after the table of contents.
1. Click **References** > **Captions** > **Insert Table of Figures**.
1. Choose the **Caption label** to list (**Figure**, **Table**, **Equation** or your custom label).
1. Choose whether to **Include label and number**, **Show page numbers**, **Right align page numbers** and which **Tab leader** to use.

When you add, remove or move captioned items, click **References** > **Captions** > **Update Table** (or press `F9` inside the list) to refresh the entries and page numbers.

## Index

An **index** sits at the very end of a book or manual. It lists important terms in alphabetical order, with every page where each term appears. Building an index takes two steps: marking terms in the text, then inserting the index itself.

![An index at the end of a document with letter headings and page numbers](missing/index-toa.png "A two-column Index page showing letter headings (I, T), main entries, indented subentries and page numbers, with References > Index open")

### Mark index entries

*Mark Entry* inserts an invisible index field (`XE`) at the selection. You only see the field while **Show/Hide ¶** (`Ctrl+Shift+8`) is turned on in **Home** > **Paragraph**.

1. Select the word or phrase you want in the index.
1. Click **References** > **Index** > **Mark Entry**, or press `Alt+Shift+X`.
1. Check or edit **Main entry:**, and optionally type a **Subentry:** (so the term is grouped under a broader topic).
1. Optionally set a **Cross-reference:** (such as `See …`) instead of a page number, or point **Page range** to a **Bookmark** when a topic spans several pages.
1. Check **Bold** or **Italic** if the page number should stand out as the main explanation of that term.
1. Choose **Mark** to mark this single place, or **Mark All** to mark the first match of that text in every paragraph of the document.

> **Tip:** Turn off **Show/Hide ¶** before checking how many pages the document really takes. Index entry fields take space on screen while hidden marks are visible, which shifts page breaks until you hide them again.

### Build and update the index

*Insert Index* collects all marked entries, sorts them from A to Z, combines page numbers for the same term, and formats the list.

1. Click at the end of the document where the index must start, usually after a page break.
1. Click **References** > **Index** > **Insert Index**.
1. Choose the layout options and confirm.

The layout options are:

- **Type:** **Indented** puts subentries on new indented lines under the main entry; **Run-in** places subentries on the same line, separated by semicolons.
- **Columns:** from `1` to `4` columns (two columns is common for printed books).
- **Right align page numbers** and **Tab leader:** choose whether page numbers sit at the right edge of each column with dots, hyphens, underscores or no leader.
- **Letter headings:** show or hide the bold alphabet letters (`A`, `B`, `C`…) above each group.

Whenever you mark more entries or edit the document, click **References** > **Index** > **Update Index** (or press `F9`) to rebuild the index.

## Table of authorities

A **table of authorities** is used mainly in legal briefs and formal filings. It lists every case, statute or other legal authority cited in the document, together with the pages where it appears.

### Mark legal citations

*Mark Citation* inserts a hidden field (`TA`) next to a cited authority.

1. Select the citation in the body text, such as `Smith v. Jones, 123 U.S. 456`.
1. Click **References** > **Table of Authorities** > **Mark Citation**, or press `Alt+Shift+I`.
1. Review or edit the entry text that will appear in the table, and confirm.

### Build and update the table of authorities

*Insert Table of Authorities* builds the list at the caret, and *Update Table* refreshes it when citations or page numbers change.

1. Click near the start of the document where the table of authorities belongs (usually right after the table of contents).
1. Click **References** > **Table of Authorities** > **Insert Table of Authorities**.
1. When you add more citations or move pages, click **References** > **Table of Authorities** > **Update Table** (or press `F9`) to refresh the list.

## Summary

The **References** tab turns a long manuscript into a navigable document. **Table of Contents** builds and updates heading lists from your heading styles. **Footnotes** adds notes at the bottom of the page or the end of the document, and converts between them. **Citations & Bibliography** stores sources, formats in-text citations in twelve styles and generates the reference list, while **Researcher** remains unavailable in this alpha. **Captions** numbers figures, tables and equations and lists them in a table of figures. **Index** and **Table of Authorities** let you mark entries and citations and build sorted lists with page numbers—all kept current with `F9` (**Update Field**).

The next chapter covers the **Mailings** tab, for letters, envelopes, labels and mail merge.
