# Customization and AI agents

WordCraft adapts to how you write and how you work. You can put your favorite buttons on the Quick Access Toolbar, rearrange ribbon tabs and keyboard shortcuts, tune program options, connect AI agents over the Model Context Protocol, and automate documents from the command line with `wordcraft-cli`.

> **Note:** In the shortcuts of this chapter, `Ctrl` is the Command key on macOS.

## Quick Access Toolbar

The **Quick Access Toolbar** sits in the title bar beside **AutoSave**, keeping your most used commands one click away regardless of which ribbon tab is open.

By default, it holds three buttons: **Save**, **Undo** and **Redo**.

![The Customize Quick Access Toolbar and Ribbon dialog](figures/customize-qat-ribbon.png "The Customize Ribbon dialog in the light theme on the Quick Access Toolbar tab, showing command lists on the left and Save, Undo and Redo on the right")

### Add, remove and reorder buttons

You can change the Quick Access Toolbar in three ways:

1. Right-click any button on the ribbon and choose **Add to Quick Access Toolbar**.
1. Click the **…** menu at the end of the Quick Access Toolbar to toggle common commands on or off, or choose **Hide Quick Access Toolbar** (right-click the ribbon and choose **Show Quick Access Toolbar** to bring it back).
1. Click **More Commands…** in that menu (or open **File** > **Options**) to open **Customize Quick Access Toolbar**, where you can add any command, remove buttons, move them up or down, or reset the toolbar to its defaults.

> **Tip:** Add **Paste: Keep Text Only** or **Update Field** to the Quick Access Toolbar if you paste from web pages or refresh citations often.

## Customize the ribbon and keyboard

When the default ribbon layout or shortcut keys do not match your habits, WordCraft lets you customize both from **File** > **Options** > **Advanced** (the **Customize…** buttons) or by right-clicking the ribbon and choosing **Customize the Ribbon…**.

### Rearrange tabs, create custom groups and reset

In **Customize Ribbon**, you control which tabs and commands appear across the window:

- **Hide or show built-in tabs:** uncheck tabs you rarely use (such as **Draw** or **Developer**) or check them again later. You can also move built-in tabs to change their order.
- **Create custom tabs and groups:** add a new tab (positioned after any existing tab), add custom groups inside a tab, and add commands to those groups.
- **Rename and remove:** rename or delete custom tabs and custom groups. Built-in tabs and groups cannot be renamed or deleted—only hidden or moved.
- **Reset:** reset only the ribbon, only the Quick Access Toolbar, or both back to the factory layout.

### Customize keyboard shortcuts and options

*Customize Keyboard* lets you inspect and change which keys run each command:

1. Open **File** > **Options** > **Advanced** and click **Customize…** next to keyboard shortcuts.
1. Search for a command (or press a key combination) to see what is currently assigned.
1. Click **Assign** to bind a new shortcut, **Remove** to clear a binding, or **Reset All** to restore the built-in keyboard shortcuts.

Under **File** > **Options**, you can also configure **General** (user name, initials, startup screen), **Proofing** (**AutoCorrect Options**, custom dictionaries, spelling and grammar rules), **Save** (**AutoSave** and **Privacy Options** to strip personal names and timestamps on save), **Language** (default proofing language and language packs), **Advanced** (measurement units, region, default file locations, **Reset Default Formatting**, **Overtype** mode and numeral style) and **Agents**.

> **Tip:** If you do not remember where a command lives on a customized ribbon, press `Alt+Q` (**Search**) in the title bar and type part of its name.

## AI agents

Every action in WordCraft's panels goes through registered engine commands. Because of that, an AI assistant or script can edit the same document as a person—inserting headings, running mail merge, updating tables of contents or checking accessibility—either inside the open desktop window or headlessly.

![The Agents pane in File > Options showing agent folder and closed-app settings](figures/options-agents.png "The File > Options > Agents pane in the light theme showing the Control Port field, the read and write agent folder paths and the When WordCraft is closed setting")

### Connect an AI agent to WordCraft

WordCraft exposes its commands as an **MCP** (Model Context Protocol) server over standard input and output (`stdio`) through `wordcraft-cli mcp`.

1. Open **ArtCraft Launcher** > **Settings** > **AI agents** and turn AI agent integration on.
1. In WordCraft, open **File** > **Options** > **Agents** and set the **agent folder**. While AI agents are on, tool calls go to the open WordCraft window and may only access files inside that folder.
1. On the same page, choose what happens when an agent connects while WordCraft is closed: open the WordCraft window (`launch`), run without a window (`headless`), or refuse and ask to open it (`error`).
1. Point your MCP client to `wordcraft-cli mcp` (optionally passing `--when-closed launch|headless|error` or `--author NAME` to stamp tracked changes and comments).

You can browse the full list of available commands from **Help** > **Agents** > **Commands** inside WordCraft.

### Headless sandboxing and safety boundaries

When running `wordcraft-cli mcp` without a live desktop window (either with AI agents off in the launcher or with `--headless`), you must pass both `--automation-read-root DIR` and `--automation-write-root DIR` (the same directory may be passed for both).

WordCraft refuses to read files (such as opening documents, inserting pictures or loading mail-merge data) outside the read root, and refuses to write files (saving, exporting or writing merge results) outside the write root, resolving symbolic links first.

> **Note:** Keep `--automation-read-root` and `--automation-write-root` scoped to the working folder of your project rather than your entire home directory.

## Command line

`wordcraft-cli` is WordCraft's command-line tool. It uses the same engine as the desktop app, so scripts, build pipelines and automated checks produce the exact same layout and files without opening a window.

### Inspect, validate and convert files

Several subcommands read or convert documents directly:

- `wordcraft-cli info <file>`: outputs JSON with page count, word count, paragraph count, sections, comment count, track-changes state and document properties.
- `wordcraft-cli text <file>`: prints the plain text of the document.
- `wordcraft-cli inspect <file>`: outputs the full document structure (blocks, styles, runs, tables, images and fields) as JSON.
- `wordcraft-cli validate <file> [--json]`: checks structural integrity across package, XML, relationships, styles, bookmarks, comments, notes and media (exiting `0` on pass, `1` on fail, `2` if incomplete, `3` on usage/IO error).
- `wordcraft-cli convert <in> <out>`: converts between `.docx`, `.doc` (read only), `.pdf`, `.odt`, `.rtf`, `.html`, `.md`, `.tex`, `.txt`, `.json`, `.png` and `.xml`. Pass `--markup` to include comments and tracked changes, `--update-fields` to refresh unlocked fields before saving, `--strict` (for PDF or PNG) to fail if any glyph cannot be drawn or an image is missing, or `--format wordml2003|flatopc` when writing XML.
- `wordcraft-cli render <file> <out.png>`: renders a single page (`--page N`, `--scale S`, `--strict`) to PNG.

### Run scripted edits and check parity

Two subcommands automate editing and inspect WordCraft's capabilities:

- `wordcraft-cli run`: executes one or more commands headlessly (`--cmd 'id={json}'`) or a JSON script (`--script FILE`) on a file or template, optionally printing command results (`--print`), setting `--author NAME`, and saving one or more outputs (`--save OUT`, including `.docx`, `.pdf` or `.png`).
- `wordcraft-cli commands [--json]`: lists every registered command ID, label, ribbon location, shortcut and parameter schema.
- `wordcraft-cli parity [--markdown]`: reports feature-catalog parity and which commands require a window or OS service.
- `wordcraft-cli zotero <command> <file>`: runs Zotero citation commands (`addEditCitation`, `addEditBibliography`, `addNote`, `refresh`, `removeCodes`, `setDocPrefs`) against a running Zotero instance.

To open a password-protected document from the command line without exposing the password to other local processes, pass `--password-file PATH` or set the `WORDCRAFT_PASSWORD` environment variable instead of `--password`. To keep paper size consistent across machines when creating documents or converting Markdown and HTML, set `WORDCRAFT_REGION` (for example `en-US`).

> **Tip:** This book itself is built by `wordcraft-cli run`, checked by `wordcraft-cli validate`, converted to PDF with `convert --strict`, and verified by `wordcraft-cli inspect` and `wordcraft-cli text`.

## Summary

WordCraft can be tailored from the toolbar all the way to automated pipelines. You can pin buttons to the **Quick Access Toolbar**, hide or reorder ribbon tabs, build custom tabs and groups, and reassign keyboard shortcuts in **File** > **Options**. **Options** > **Agents** and `wordcraft-cli mcp` expose every registered engine command to AI agents inside strict folder boundaries, while `wordcraft-cli` converts, validates, renders, inspects and scripts documents reliably from the terminal.

The next chapter explains the Craft Wiki guide and how the project's documentation fits together.
