# The Craft Wiki guide

This chapter adapts the WordCraft guides published on Craft Wiki (`storytold/craft-wiki`, under `src/content/docs/apps/wordcraft` at commit `6079ca29046249a9ef6fba90c0df5ff151e5b6cb`) [@wiki-wordcraft]. Craft Wiki's text is licensed under CC BY-SA 4.0 [@cc-by-sa-4] [@wiki-terms]; any figures marked for this chapter are original placeholders rather than copies of wiki screenshots.

Unlike the tab-by-tab chapters earlier in this book, the Craft Wiki guides are organized around practical tasks—getting started, setting up defaults, configuring Zotero citations, recovering unsaved drafts, looking up shortcuts, connecting assistants and fixing common platform issues.

> **Note:** In the shortcuts of this chapter, `Ctrl` is the Command key on macOS (`⌘` on a Mac).

## Overview

WordCraft is a fast, open-source word processor (MIT or Apache-2.0) made by the ArtCraft team. It opens and saves `.docx`, `.odt`, `.rtf`, `.html`, `.md`, `.tex` and `.txt` files, opens older `.doc` files, and exports PDFs with selectable text, links and heading bookmarks [@wiki-wordcraft].

Spelling, grammar checking and editing run offline on Windows (64-bit, ARM and 32-bit), macOS (Apple silicon and Intel), Linux, FreeBSD 15.1+ and modern web browsers. In the alpha release, keep copies of important files and keep in mind that charts imported from Word stay read-only until editing support arrives [@wiki-wordcraft].

## Getting started

The wiki's quick-start path takes a new user from opening the app to exporting a PDF in six steps [@wiki-wordcraft]:

1. **Install WordCraft** through ArtCraft Launcher or a standalone installer.
1. **Open WordCraft** on the **File** start page and pick **Blank document**, a built-in template (**Studio handbook**, **Letter**, **Résumé** or **Report**), or **More templates →** for personal `.dotx`/`.dotm` templates.
1. **Write** using automatic smart quotes, AutoCorrect and quick lists (type an asterisk and a space, or `1. `, at the start of a line, press `Enter` to continue and `Tab` to indent; press `Ctrl+B` inside a word to bold it without selecting first).
1. **Use styles for headings** (**Home** > **Styles** > **Heading 1**) so the **Navigation pane** and tables of contents recognize your document's outline.
1. **Save** with `Ctrl+S` as `.docx` (or pick another format under **File** > **Save As**).
1. **Share as a PDF** via **File** > **Export** to keep selectable text, links and heading bookmarks.

## Install and update

Every build is published on GitHub with `SHA256SUMS.txt`, `.asc` signatures and `release-signing-key.asc` [@wiki-wordcraft].

- **ArtCraft Launcher:** chooses the build for your operating system and processor, verifies its SHA-256 checksum, installs it and notifies you when updates arrive.
- **Windows:** `.msi` installers (x64, ARM64 and x86) install for your account by default without administrator rights, or for **Everyone on this computer** with administrator approval; portable `.zip` archives need no installation.
- **macOS:** `wordcraft-<ver>-macos-universal.dmg` is signed and notarized by Apple and runs on both Apple silicon and Intel Macs.
- **Linux:** available as AppImage, Flatpak (`flatpak install --user <file>`), `.deb`, `.rpm`, `.pkg.tar.zst` (Arch Linux) and `.tar.gz` across x86_64 and `aarch64`, with RISC-V (`riscv64`) builds for Ubuntu 24.04 and Debian 13+, plus official ArtCraft Linux repositories and community AUR / Gentoo packages.
- **FreeBSD:** requires FreeBSD 15.1 or newer (`freebsd-x86_64` or `freebsd-aarch64` tarball); FreeBSD 14.x is not supported.
- **Web version:** `wordcraft-web-<ver>.zip` can be unpacked onto any web server. It checks English spelling only and cannot connect to Zotero or keep local recovery files.

To check for updates manually, click **Help** > **Check for Updates**. Your settings live outside the application folder, so updating leaves them intact [@wiki-wordcraft].

## Workflows

The wiki's **Workflows** page is a map of everyday tasks across WordCraft's tabs [@wiki-wordcraft]:

- **Format with styles:** apply styles from **Home** > **Styles**, copy formatting with **Format Painter**, repeat the last action with `F4`, or restyle the whole document from **Design**.
- **Tables, pictures, shapes and pages:** insert and style tables, crop and wrap pictures, set margins and columns on **Layout**, and insert headers, footers, drop caps, hyphenation and line numbers.
- **References, review and mailings:** build tables of contents, footnotes and citations on **References** (or Zotero citations on **Citations**), proofread and track changes on **Review**, and run mail merge on **Mailings**.
- **Equations and forms:** press `Alt+=` for equations, and use **Developer** content controls with **Design Mode** to build structured forms.
- **Print and export:** press `Ctrl+P` to configure copies, page ranges, two-sided printing, grayscale, pages per sheet (1 to 16 or booklets), scale to paper size, **Print Markup**, **Print the page color** and **Update fields before printing** (the last two under **File** > **Options** > **Display**).

## Default formatting

Every new blank document starts from the **Normal template** (`Normal.dotx`), which stores your default font, styles, theme and page setup without holding text, headers, footers or pictures. Opening existing `.docx`, `.doc`, `.rtf` or `.odt` files keeps their own formatting untouched [@wiki-wordcraft].

| System | Settings folder containing `Normal.dotx` |
| --- | --- |
| Windows | `%APPDATA%\WordCraft` |
| macOS | `~/Library/Application Support/WordCraft` |
| Linux and BSD | `$XDG_CONFIG_HOME/wordcraft` (usually `~/.config/wordcraft`) |

WordCraft creates `Normal.dotx` the first time you save a default; placing your own document there under that name has no effect. In the web version, defaults live in browser site storage.

To return new documents to WordCraft's built-in formatting:

1. Open **File** > **Options** > **Advanced**.
1. Under **Default formatting**, click **Reset…** and confirm **Reset** (`defaults.reset`). This cannot be undone and does not change already open documents.

Notice that once you save font, paragraph or style defaults, `Normal.dotx` keeps the built-in styles as they were at that save until you reset the template. For automated workflows, commands such as `format.setDefault`, `para.setDefault`, `layout.setDefault`, `styles.setDefault` and `design.setDefault` write defaults into the template from a running app session (not in `--headless` mode) [@wiki-wordcraft].

## Default new document

Craft Wiki outlines two ways to customize how new documents begin [@wiki-wordcraft]:

1. **Default formatting on blank documents:** open the **Font** dialog, pick your font and size, click **Set As Default**, choose **All documents based on the Normal template?** and click **OK**. Right-click **Heading 1**, **Heading 2** and **Title** in **Home** > **Styles**, click **Modify…** and tick **New documents based on this template**. Optionally pick a theme and style set on **Design** and click **Set as Default**.
1. **Personal template with content:** create a document with your letterhead, logo or boilerplate, choose **File** > **Save As** > **Save as Word Template…** to save a `.dotx` file in your **User templates** folder, and open it later from **File** > **New** > **Personal**.

To skip the Start screen on launch and open straight into a blank document, clear **Show the Start screen when WordCraft starts** under **File** > **Options** > **General**. To launch straight from a personal template, create a desktop shortcut or macOS alias to the `.dotx` file (ensure your OS opens `.dotx` files with WordCraft) [@wiki-wordcraft].

![The New page showing a personal letterhead template under Personal](figures/wiki-templates.png "The WordCraft 0.21.0 window in the light theme showing File > New with built-in templates and a personal letterhead template listed under Personal")

## Default file location

To choose which folder **Open** and **Save As** start in, open **File** > **Options** > **Save** and type an existing local folder path under **Default local file location**, then click **Apply** (or **Clear** to restore the system folder) [@wiki-wordcraft].

- **Open** and **Save As** (for unsaved documents), **Export**, and **Browse** in **Compare**/**Combine** start in this default folder.
- **Save As** for an already saved document still opens in that document's own folder.
- Once you browse to another folder during a session, dialogs reuse that folder for the rest of the session.

In automation, this setting corresponds to the `defaultFileLocation` parameter of `file.options` (`"auto"` clears it) [@wiki-wordcraft].

## Languages

English proofing works out of the box. For other languages, WordCraft provides **Language packs** covering 75 languages, each bundling a spelling dictionary and hyphenation rules verified by checksum before use [@wiki-wordcraft].

- **Install a pack:** click **Install** on the ribbon notice when a document uses an uninstalled language, or open **File** > **Options** > **Language** and click **Install** or **Add a language…**.
- **Remove or set default:** under **Your languages**, click **Remove** to uninstall a pack or **Set as default** (`review.language.preferred`) to make it the language for new blank documents.
- **Mark text:** select a passage and choose **Review** > **Language**; the status bar shows the language at the caret, or `(no dictionary)` / `(dictionary unreadable)` if there is a problem.
- **Custom Hunspell dictionaries:** drop any `.aff` and `.dic` pair (for example from LibreOffice) into the **Dictionaries folder** listed under **File** > **Options** > **Language** and restart WordCraft—custom dictionaries take priority over installed packs.
- **Interface language:** choose any of WordCraft's 27 interface languages under **File** > **Options** > **Language**.

In the web version, only English proofing is available and language packs cannot be installed [@wiki-wordcraft].

## Citations

Alongside the built-in **References** > **Citations & Bibliography** tools, WordCraft has a dedicated **Citations** tab that connects directly to a running [Zotero](https://www.zotero.org) desktop library (called **Zotero** in versions before 0.20.0) [@wiki-wordcraft].

1. Keep the Zotero desktop app open on your computer.
1. In WordCraft, place the caret where a citation belongs and click **Citations** > **Add/Edit Citation**.
1. Pick the source in Zotero's dialog and press `Enter` (the first citation prompts you for a document style).
1. Place the caret at the end of the document and click **Add/Edit Bibliography** to insert the updating reference list.

The **Citations** tab also provides **Add Note**, **Refresh**, **Document Preferences** (style, language, or switching between in-text citations and footnotes), **Unlink Citations** (converts fields to plain text for final copies) and **Move Past Citation** (`caret.pastCitation`). Citations use the same field format as Word's Zotero plugin, so documents stay compatible across both apps.

Limits noted on the wiki: keep the default field type in **Document Preferences** (the **Bookmarks** option is not supported), the web version cannot connect to Zotero, and on shared computers only Linux verifies that the running Zotero instance belongs to your user account [@wiki-wordcraft].

![The Citations tab connected to a reference library](figures/wiki-citations-tab.png "The WordCraft 0.21.0 window in the light theme with the Citations tab open showing Provider, Add/Edit Citation, Add/Edit Bibliography, Refresh and Document Preferences")

## Recovery

While you edit, WordCraft saves background recovery copies of every document with unsaved changes (at most once every 10 seconds when modified) [@wiki-wordcraft].

1. After an unexpected exit, reopen WordCraft (or open **File** > **Recover** at any time).
1. Click **Restore** to open the copy as a new unsaved document (your original file is untouched until you use **File** > **Save As**), **Discard** to delete the copy, or **Continue without restoring** to decide later.

Important limits: saving or closing without saving deletes the recovery copy; copies are stored locally on your computer (no cloud backup); and **password-protected documents and the web version do not keep recovery copies**, so save those often [@wiki-wordcraft].

## Keyboard shortcuts

WordCraft follows familiar word-processor bindings, using `⌘` on macOS where Windows and Linux use `Ctrl`. You can inspect shortcuts in **Search commands and help** (`Alt+Q`), display ribbon KeyTips with `Alt` or `F10` (`F10` on a Mac), or customize bindings in **File** > **Options** > **Advanced** > **Customize…** (`tools.customizeKeyboard`) [@wiki-wordcraft].

| Action | Windows and Linux | Mac |
| --- | --- | --- |
| New / Open / Save | `Ctrl+N` / `Ctrl+O` / `Ctrl+S` | `⌘N` / `⌘O` / `⌘S` |
| Save As / Print / Close | `F12` / `Ctrl+P` / `Ctrl+W` | `⇧⌘S` / `⌘P` / `⌘W` |
| Undo / Redo / Repeat | `Ctrl+Z` / `Ctrl+Y` / `F4` | `⌘Z` / `⌘Y` / `F4` |
| Find / Replace / Go To | `Ctrl+F` / `Ctrl+H` / `Ctrl+Alt+G` | `⌘F` / `⌃H` / `⌥⌘G` |
| Bold / Italic / Underline | `Ctrl+B` / `Ctrl+I` / `Ctrl+U` | `⌘B` / `⌘I` / `⌘U` |
| Normal / Heading 1–3 | `Ctrl+Shift+N` / `Ctrl+Alt+1`–`3` | `⇧⌘N` / `⌥⌘1`–`3` |
| Spelling / Thesaurus / Word count | `F7` / `Shift+F7` / `Ctrl+Shift+G` | `F7` / `⇧F7` / — |
| Comment / Track changes / Read Aloud | `Ctrl+Alt+M` / `Ctrl+Shift+E` / `Ctrl+Alt+Space` | `⌥⌘A` / `⇧⌘E` / `⌥⌘Space` |
| Update field / Toggle field codes | `F9` / `Alt+F9` (one: `Shift+F9`) | `F9` / `⌥F9` (one: `⇧F9`) |

If a shortcut stops working, check **Customize Keyboard** to see if it was reassigned, check whether your operating system reserves those keys, or use the ribbon in the web version where browsers intercept tab/window shortcuts [@wiki-wordcraft].

## AI agents

The wiki documents connecting MCP clients—such as **Claude Code**, **Claude Desktop**, **OpenAI Codex / ChatGPT desktop**, **Cursor** and **VS Code with GitHub Copilot**—to WordCraft via `wordcraft-cli mcp` over `stdio` [@wiki-wordcraft].

- **Find `wordcraft-cli`:** bundled beside `wordcraft.exe` on Windows, inside `wordcraft-cli-<ver>-macos-universal.zip` on macOS, installed with Linux `.deb`/`.rpm`/tarball and FreeBSD builds, or run via `flatpak run --command=wordcraft-cli ai.storyteller.wordcraft`.
- **Sandboxed background work:** pass `--automation-read-root` and `--automation-write-root` (using full paths in JSON configs because `~` is not expanded) to restrict where `wordcraft-cli mcp` can read and write, and pass `--author` to mark tracked changes and comments made by the assistant.
- **Language packs with agents:** an assistant can install a language pack only after you enable downloading yourself in **File** > **Options** > **Language**.
- **Web version API:** in the browser version, scripts and browser-extension assistants use `window.wordcraft` (`commands()`, `execute()`, `screenshot()`, `docInspect()`, `uiInspect()`), keeping the WordCraft tab visible so calls do not time out after 30 seconds.

## Troubleshooting

Craft Wiki collects fixes for the most common platform and alpha issues [@wiki-wordcraft]:

- **Windows launch or "Parent device is lost" / slow rendering:** launch from PowerShell with `$env:WGPU_BACKEND = "vulkan"` (or `"dx12"`, or `"gl"` for older Intel/software-rendered PCs), then run `Remove-Item Env:WGPU_BACKEND` once WordCraft opens.
- **Linux blurry text on Wayland or drag-and-drop:** switch between **X11 (XWayland)** (supports drag-and-drop) and **Wayland** (sharper fractional scaling) in **File** > **Options** > **Advanced** > **Linux display server**, then restart WordCraft.
- **Linux silent Read Aloud or missing file dialog:** install `espeak-ng` for AppImage/tarball speech (Flatpak cannot speak yet), and install `xdg-desktop-portal-gtk` or `xdg-desktop-portal-kde` for native file dialogs (or use **File** > **Open** > **Browse in WordCraft…**).
- **Missing fonts or printing problems:** click **1 font not installed** on the status bar to see which fonts to install; press **Refresh printers** on **File** > **Print** or export a PDF if a printer stalls.
- **Logs for bug reports:** attach `wordcraft.log` (and `wordcraft.1.log` after a crash) from `%APPDATA%\WordCraft\logs\` on Windows, `~/Library/Application Support/WordCraft/logs/` on macOS, or `~/.config/wordcraft/logs/` on Linux—logs never contain your document's text.

## Summary

This chapter brought together the task-oriented guides from **Craft Wiki** (`storytold/craft-wiki`, commit `6079ca2`): getting started and installing across platforms, configuring `Normal.dotx` defaults and default folders, managing 75 language packs and custom Hunspell dictionaries, connecting **Citations** to Zotero, recovering unsaved drafts, using keyboard shortcuts, automating via `wordcraft-cli` and MCP agents, and troubleshooting common alpha issues [@wiki-wordcraft].

The final chapter provides appendices with reference tables and a quick lookup of WordCraft's formats and shortcuts.
