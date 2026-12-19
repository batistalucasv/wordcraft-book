# First steps

This chapter takes you from nothing to a saved document. You install WordCraft, look at the first screen it shows, learn the names of the parts of the window, and write a short document that you save as a .docx file and as a PDF. The chapter names each part and says what it is for. The details of each ribbon tab come in later chapters.

> **Note:** Keyboard shortcuts in this book use the Windows and Linux keys. On macOS, use the Command key where a shortcut says `Ctrl`, unless the text says otherwise. For example, `Ctrl+S` is Command+S.

## Install and update

WordCraft runs on Windows, macOS, Linux and FreeBSD. A web version also exists. This section shows where to get each build, how to install it, and how to keep it current.

WordCraft is in alpha. Keep a copy of every document that matters to you.

### Choose where to download

Every build is on the WordCraft releases page on GitHub: [github.com/storytold/wordcraft/releases](https://github.com/storytold/wordcraft/releases). The newest version is at [github.com/storytold/wordcraft/releases/latest](https://github.com/storytold/wordcraft/releases/latest). The older versions and their notes are on the same page.

The file names on that page contain the version number. This book writes it as `<ver>`, so that the names stay correct when a new version comes out. Look at the releases page for the number to use. The same page lists a file called `SHA256SUMS.txt`, which has a checksum for every download. You can compare a checksum with your file to check that the download is complete.

The table shows which file to take for each system.

| System | File | Notes |
| --- | --- | --- |
| Windows, most PCs (64-bit Intel or AMD) | `wordcraft-<ver>-windows-x64.msi` | The portable `.zip` needs no installation |
| Windows, ARM PCs | `wordcraft-<ver>-windows-arm64.msi` | Also a portable `.zip` |
| Windows, 32-bit | `wordcraft-<ver>-windows-x86.msi` | Also a portable `.zip` |
| macOS, Apple silicon and Intel | `wordcraft-<ver>-macos-universal.dmg` | One file for both kinds of Mac |
| Linux, 64-bit Intel or AMD | `wordcraft-<ver>-linux-x86_64.AppImage` | Also `.flatpak`, `.deb`, `.rpm` and `.tar.gz` |
| Linux, ARM | `wordcraft-<ver>-linux-aarch64.AppImage` | The same formats as above |
| FreeBSD 15.1 or newer | `wordcraft-<ver>-freebsd-x86_64.tar.gz` | Also an `aarch64` build |
| A web server | `wordcraft-web-<ver>.zip` | The web version |

### Install with ArtCraft Launcher

The easiest way is ArtCraft Launcher. It installs, updates and opens the apps of the Craft App Suite, WordCraft included. It chooses the right build for your system and processor, checks it against the release's checksums before it installs it, and tells you when an update is out [@wiki-install].

1. Download ArtCraft Launcher from [github.com/storytold/craft-launcher/releases/latest](https://github.com/storytold/craft-launcher/releases/latest) and install it.
2. Open it and find the WordCraft card.
3. Choose **Install**.

### Install on Windows

Windows has two kinds of download. The `.msi` file is an installer. The portable `.zip` file holds the program in a folder, and you can run it from there.

1. Download the `.msi` file that fits your PC.
2. Open it and follow the pages of the installer.
3. On the first page, keep the default to install WordCraft for your account only. This needs no administrator rights. To install it for everyone who uses the computer, choose **Everyone on this computer**. Windows then asks for an administrator.

You can have only one copy installed. To change from one choice to the other, uninstall WordCraft first. The installers and the programs are code-signed.

If the window flashes and closes, or never appears, the cause can be the graphics driver. The project's notes describe a fix. The variable `WGPU_BACKEND` chooses the graphics system, for example `vulkan` or `dx12`. In PowerShell, run these lines from the folder that holds `wordcraft.exe`:

1. Type `$env:WGPU_BACKEND = "vulkan"` and press `Enter`.
2. Type `& .\wordcraft.exe` and press `Enter`.
3. After WordCraft opens, type `Remove-Item Env:WGPU_BACKEND` and press `Enter`. This removes the setting, so that later starts use the default.

### Install on macOS

1. Download `wordcraft-<ver>-macos-universal.dmg`.
2. Open the file.
3. Drag **WordCraft** to the Applications folder.

The file is signed and notarized by Apple [@wiki-install].

### Install on Linux

Linux has the most choices. Take the format that your system uses.

| Format | How to use it |
| --- | --- |
| AppImage | Runs on most distributions. It is one file, and it needs no installation. |
| Flatpak | A sandboxed package. Install it with `flatpak install --user <file>`. |
| `.deb` | For Debian and Ubuntu. |
| `.rpm` | For Fedora, RHEL and openSUSE. |
| `.tar.gz` | Unpack it in any folder and run the program from there. |

Every format also has an ARM64 build, where `aarch64` replaces `x86_64` in the file name. A RISC-V (`riscv64`) tarball also exists, for Ubuntu 24.04, Debian 13 and newer.

On Arch Linux, community members maintain packages in the AUR. The quickest is `wordcraft-bin`, for example `yay -S wordcraft-bin`. The WordCraft team does not maintain these packages.

On a Wayland desktop, WordCraft runs through XWayland when it is available. You can switch to the native Wayland backend in **File** > **Options** > **Advanced** > **Linux display server**. The change applies the next time WordCraft starts.

### Start WordCraft

Open WordCraft from the Start menu, the Applications folder or your application launcher, as with any other program. The first screen is the start screen. The next section describes it.

### Update WordCraft

WordCraft checks for a new version each time it starts, and it tells you when one is out [@wiki-install]. To check at any time, open the **Help** tab and choose **Check for Updates…**. A window shows the result. If a newer version exists, the window offers to install it. An update starts only while no document has unsaved changes, so save your work first.

How you update depends on how you installed.

| You installed with | To update |
| --- | --- |
| ArtCraft Launcher | The Launcher tells you and updates WordCraft for you |
| The `.msi` installer, the `.dmg`, a `.deb` or an `.rpm` | Install the new version over the old one |
| An AppImage | Use AppImageUpdate on the file, or download the new AppImage |
| A Flatpak, a tarball or a portable `.zip` | Download the new version and replace the old one |

Your settings are kept outside the folder of the program, so an update does not remove them [@wiki-install].

## The start screen

When WordCraft opens without a document to show, it opens on the start screen. It is the **Home** page of the **File** tab. No document is open yet. You choose how to begin.

![The start screen, with a greeting, four template cards and the list of recent documents](missing/start-screen.png "The WordCraft window right after it starts: the File pages on the left, the greeting at the top, the Blank document card and the three template cards, the More templates link and the Recent list")

### Read the start screen

The page begins with a greeting. It says Good morning, Good afternoon or Good evening, by the time on your computer. Below it is a row of cards, one for each template. Then comes the list of your recent documents.

A column of page names runs down the left side. It is the same column that every File page has. The next feature describes it.

### Start a new document

A template is a document that is already set up. When you choose one, WordCraft opens a new document made from it. Your copy is new. The template does not change.

The built-in templates are these.

| Card | What you get |
| --- | --- |
| **Blank document** | An empty page. Use this to follow the exercise at the end of this chapter. |
| **Studio handbook** | A sample document of two pages with a title, headings, a list and more. It is good for looking around before you write. |
| **Letter** | A letter with places for the sender, the date, the recipient and the body. |
| **Résumé** | A one-page résumé with sections for experience, education and skills. |
| **Report** | A report with a title, a subtitle and sections called Summary, Background and Findings. |

The start screen shows the first four cards (**Blank document**, **Studio handbook**, **Letter** and **Résumé**). The link **More templates →** opens **File** > **New**, which lists all five, including **Report**. **New** also has a **Search for templates** box. If you save your own templates in your templates folder, they appear there under **Personal**. A later chapter explains how to make and save a template.

After you choose a template, the start screen closes and the new document opens with the caret ready to type.

### Open a recent document

The **Recent** list shows the documents you opened lately. Choose one to open it. If the file has moved or was deleted, WordCraft stays on the page and tells you why it could not open the file.

To see more or fewer names, change **Recent documents to show** in **File** > **Options** > **Advanced** > **Display**.

### Open a file from your computer

To open a document that is not in the list, choose **Open** in the left column. Then choose **Browse…**. A file window opens, and you pick the file. The shortcut is `Ctrl+O`.

On Linux and FreeBSD, if the system file window does not appear, choose **Browse in WordCraft…**. It opens WordCraft's own file browser.

### Move around the File tab

The left column of the File tab lists its pages. The table says what each one is for.

| Page | What it is for |
| --- | --- |
| **Home** | The start screen. |
| **New** | All templates, with a search box. |
| **Open** | **Browse…** and the list of recent documents. |
| **Info** | The properties of the document, its password protection and its statistics. |
| **Recover** | Unsaved copies that WordCraft kept, if it closed without saving. |
| **Save** | Saves the document. For a document with no file yet, it goes to **Save As**. |
| **Save As** | Saves the document under a name and a place that you choose. |
| **Print** | Prints the document, or saves its pages as a PDF. |
| **Export** | Saves a copy in another format, such as PDF or plain text. |
| **Close** | Closes the document. WordCraft asks first if there are unsaved changes. |
| **Options** | The settings of WordCraft. |

Below these pages are **Discord community** and **About**. **About** shows the version of WordCraft.

The arrow at the top of the column, or the `Esc` key, closes the File tab and returns you to the document. While no document is open, only **Home**, **New**, **Open** and **Options** work. The other pages are dimmed.

For keyboard users, press `Alt` and then `F` to see a letter on each page. Press the letter to open that page.

### Leave the start screen without a document

If you press `Esc` or the arrow on the start screen, WordCraft shows an empty window. No document is open, and the ribbon is dimmed. To begin, open the File tab again.

### Turn the start screen off

Some people prefer to start on an empty page. To do this, go to **File** > **Options** > **General**. Under **Start-up**, clear **Show the Start screen when WordCraft starts**. From then on, WordCraft opens a blank document.

## A tour of the window

Once a document is open, the WordCraft window has the same parts from top to bottom. This section names them. Later chapters use these names.

![The WordCraft window with its parts marked](missing/window-parts.png "A WordCraft window with a document open, with labels on the title bar, the Quick Access Toolbar, the Search box, the tab strip with Comments, Editing and Share, the ribbon, the page, the ruler, the Navigation pane, and the status bar")

### The title bar

The title bar is the strip at the top. From left to right it holds these items.

- **AutoSave**: a switch. When it is on, WordCraft saves every change to the file. It needs a document that is already saved, so a new document must be saved once first.
- The **Quick Access Toolbar**, described next.
- The name of the document, followed by its state. The state is **Edited** when there are unsaved changes, **Saved** when there are none, and **Not saved** for a new document that has no file yet. For example, a new document reads "Document1 — Not saved". Click the name to rename the document.
- The **Search** box. The section on search below explains it.
- A **Discord** button that opens the ArtCraft community. You can hide it with **Show the community button in the title bar** in **File** > **Options** > **General**.
- A round badge with your initials. Click it to open the options where you set your user name.

In a narrow window, some of these items shrink to an icon, so that the title keeps its room.

### The Quick Access Toolbar

The Quick Access Toolbar holds a few buttons that stay in view whatever tab is open. By default it has **Save**, **Undo** and **Redo**. The small arrow next to **Undo** opens a list of your last actions, so that you can undo several at once.

The **…** button at the end of the toolbar opens a menu. In the menu, you can switch common buttons on and off, open **More Commands…**, or choose **Hide Quick Access Toolbar**.

To add a button from the ribbon, right-click it and choose **Add to Quick Access Toolbar**. The right-click menu on the ribbon also brings back a hidden toolbar with **Show Quick Access Toolbar**.

### The tab strip

Below the title bar is a row of tab names: **File**, **Home**, **Insert** and so on. Click a name to change the ribbon below. **File** is different. It does not change the ribbon. It opens the File pages.

At the far right end of the strip are three buttons.

- **Comments** opens the Comments pane, where the comments of the document are listed.
- **Editing** shows how your changes are recorded. Click it to choose **Editing**, where you edit the document directly, or **Reviewing**, where your edits become suggestions. While you review, the button reads **Reviewing**. A later chapter explains tracked changes.
- **Share** opens the **Export** page of the File tab.

### The ribbon

The ribbon is the band below the tab names. It holds the buttons. The next section explains it in full.

### The page

Below the ribbon is the page area. It shows the pages of your document as they will print. The caret, the thin line that blinks, shows where the next letter will go. Type to add text. Scroll bars run along the edge, and the wheel of your mouse scrolls the pages.

A ruler is on by default. To hide it, clear **Ruler** in **View** > **Show**. The same group has **Gridlines**, **Navigation Pane** and **Hide White Space**.

When you select text, a small formatting bar can appear next to it. It is called the mini toolbar. You can turn it off with **Show the mini toolbar when text is selected** in **File** > **Options** > **General**.

### The side panes

A pane is a column that opens beside the page. It stays open while you work. Several panes exist, and each belongs to a task.

- The **Navigation Pane** has three tabs. **Headings** lists the headings of your document, and a click on one jumps to it. **Pages** lists the pages. **Results** lists what a search found. Open it with **View** > **Show** > **Navigation Pane**.
- The **Comments** pane lists comments. Open it with the **Comments** button at the end of the tab strip.
- Other panes, such as **Styles** and **Clipboard**, open from the small corner arrow of their group on the **Home** tab.

### The status bar

The status bar runs along the bottom. It has no buttons you need at first, but it shows useful facts. From left to right:

- **Page 1 of 2**: the page that you are looking at, and the total. Click it to open **Go To**.
- The word count, for example **20 words**. Click it to open the **Word Count** window. Right-click it to count characters instead. When text is selected, it shows how many of the words are selected.
- The language of the text at the caret. Click it to choose another language for spelling.
- **Track Changes: On**, when change tracking is on.
- A notice such as **1 font not installed**, when the document uses a font that your computer does not have. Click it for details.

At the right end are the view and zoom controls.

- **Focus** hides most of the window, so that you see mostly the page.
- Three icon buttons switch the view: **Read Mode**, **Print Layout** and **Web Layout**. Print Layout is the usual view.
- **Zoom Out** and **Zoom In** change the size of the page on the screen. The slider and the percentage do the same. Click the percentage to type a value.

Zoom changes only what you see. It does not change the size of the text in the document.

### Other ways to see the page

The **View** tab holds the views and the display options. Two of them are good to know now.

**Read Mode** replaces the ribbon with a reading bar. The bar offers **Column width**, **Text size**, **Line spacing** and **Page color**, and a **Navigation Pane** button. The **Edit Document** button returns you to Print Layout.

**Focus** hides the title bar, the ribbon, the status bar, the panes and the ruler. A slim bar remains. Its first button, **Show the ribbon**, drops the ribbon down over the page. Its **Exit Focus** button, or the `Esc` key, leaves the mode. The **Full Screen View** button in **View** > **Immersive** also shows the pages alone, with a slim bar that holds the Search box.

For the colors of the program itself, go to **File** > **Options** > **General** > **Interface**. There you can choose the **Interface theme** and the **Interface size**. `Ctrl+Shift+0` returns the interface size to automatic.

## The ribbon

The ribbon holds nearly all the commands of WordCraft. Its buttons are arranged in **groups**, and the groups are arranged in **tabs**. You open a tab by clicking its name. Each tab has one theme, so that you can guess where a button is.

![The Home tab of the ribbon](missing/ribbon-home.png "The Home tab open, with the groups Clipboard, Font, Paragraph, Styles, Editing, Voice and Editor, and a group launcher arrow visible in the corner of Font")

### How a ribbon is built

Look at the Home tab. The buttons are grouped under names at the bottom edge: Clipboard, Font, Paragraph and others. Large buttons have an icon over a label. Small buttons are stacked in rows beside them.

A button with a small triangle opens a menu of related choices. A group that has a small arrow in its lower corner has a launcher. The launcher opens the full dialog or pane for that group. On the Home tab, for example, the arrow of **Font** opens the Font dialog, and the arrow of **Styles** opens the Styles pane.

If the window is too narrow to show every tab name, an overflow menu lists the others.

### The tabs

The table lists every tab that is shown in a new installation, in order, with its groups. Chapters that follow explain them.

| Tab | What it is for | Groups |
| --- | --- | --- |
| **File** | Opens the File pages: open, save, print, export, options. | (the pages described above) |
| **Home** | The everyday tools: copy and paste, fonts, paragraphs, styles, find and replace. | Clipboard, Font, Paragraph, Styles, Editing, Voice, Editor |
| **Insert** | Adds things to the page: tables, pictures, links, headers, symbols. | Pages, Tables, Illustrations, Links, Comments, Header & Footer, Text, Symbols |
| **Draw** | Drawing with a pen. | Drawing Tools, Convert, Insert, Replay |
| **Design** | The look of the whole document. | Themes, Document Formatting, Page Background |
| **Layout** | The page: margins, size, breaks, arrangement of objects. | Page Setup, Paragraph, Arrange |
| **References** | Contents, notes, captions, citations, index. | Table of Contents, Footnotes, Research, Citations & Bibliography, Captions, Index, Table of Authorities |
| **Mailings** | Mail merge, envelopes and labels. | Create, Start Mail Merge, Write & Insert Fields, Preview Results, Finish |
| **Review** | Checking and teamwork: spelling, comments, tracked changes, protection. | Proofing, Speech, Accessibility, Language, Comments, Tracking, Changes, Compare, Protect, Ink |
| **View** | How you see the document: views, zoom, windows, panes. | Views, Immersive, Page Movement, Show, Zoom, Dark Mode, Window, Macros, Templates |
| **Developer** | Content controls, such as check boxes and drop-down lists. | Controls |
| **Citations** | Citations and a bibliography from a citation provider. Zotero is the one provider for now. | Provider, Citations, Bibliography, Document |
| **Help** | About WordCraft, updates and the community. | Help, Agents |

The **Help** group has **Help**, which opens the About window, **Check for Updates…** and **Community Discord**. The **Agents** group has a **Commands** button. It is meant for people who connect programs to WordCraft, and you do not need it to write.

### Tabs that appear by themselves

Some tabs show only when you need them. They appear at the end of the strip, and they leave when you move away.

- **Table Design** and **Table Layout** appear when the caret is in a table.
- **Picture Format** appears when you select a picture.
- **Shape Format** appears when you select a shape or a text box.
- **Chart Design** appears when you select a chart.
- **Equation** appears while you edit an equation.
- **Outlining** appears next to **File** while you are in Outline view.

If you select an object and a new tab comes up, that is the reason. Click away from the object and the tab goes.

### Hide the ribbon to get more room

Press `Ctrl+F1` to collapse the ribbon, so that the page has more room. Press it again to bring the ribbon back. On macOS, the keys are Command+Option+R.

### Use the keyboard on the ribbon

Press `Alt` or `F10` to show small letter badges over the tabs, the Quick Access Toolbar and the Search box. Press the letter of a tab to open it. Badges then appear over the buttons of that tab, and a second letter presses a button. This lets you use the whole ribbon without the mouse.

KeyTips are on by default. You can turn them off with **Show KeyTips (Alt or F10)** in **File** > **Options** > **Advanced** > **Display**.

### Change the ribbon

Right-click the ribbon to open a menu. It has **Customize the Ribbon…** and **Customize Quick Access Toolbar…**. With these you can hide tabs, change their order, and make your own tabs and groups from any commands. This book describes the default ribbon. If you change yours, the places in the book will differ.

## Search for a command

WordCraft has hundreds of commands. You do not need to remember where each one is. The **Search** box in the title bar finds a command by its name. When you do not know the place of a button, search for it.

![The Search box with results for the word count](missing/search-results.png "The Search box in the title bar with the word count typed in, and the list of results under it, each with its place on the ribbon and its shortcut")

### Find a command by name

1. Click the **Search** box in the title bar, or press `Alt+Q`. (On macOS, `Alt+Q` does not exist. Click the box.)
2. Type a part of the name, for example `word count` or `bold`.
3. A list opens under the box. Each row has the name of the command, its place on the ribbon and its shortcut, if it has one.
4. Choose a row to run the command.

Before you type, the list shows three common commands: **Spelling & Grammar**, **Word Count** and **Print**. A search matches what you type against the names of the commands. If your interface is in another language, the English names are found too.

The place that each row shows, such as **Review** > **Proofing**, is a good way to learn the ribbon. The next time you can go to the button yourself.

For example, a search for `bold` finds **Bold** in **Home** > **Font**, with the shortcut `Ctrl+B`. A search for `pdf` finds **Export PDF** in **File** > **Export** and **Print to PDF** in **File** > **Print**.

### Search the text of the document

At the end of the results, the Search box offers **Find “…” in the document**, with the words you typed. Choose it to open the Navigation pane on the **Results** tab, with every match listed.

### When the box is hidden

The **Focus** view hides the title bar, so the Search box is hidden as well. The command search then opens as a window of its own.

## Create and save a first document

This exercise takes you through one short document, from a blank page to a saved .docx file and a PDF. It uses a few tools that later chapters explain in full. The steps give the place of each button.

The finished document is a short garden note with a heading, a sentence, a list of three items and a closing line. It has three kinds of content, so that you see how a heading, ordinary text and a list differ.

![The finished document](missing/first-document.png "The WordCraft window with the finished garden note on the page: the heading Garden notes, one sentence, a bulleted list of Tomatoes, Basil and Mint, and the closing line")

### Start a blank document

1. Start WordCraft. The start screen opens.
2. Choose the **Blank document** card.

The start screen closes. You see an empty page and a blinking caret. The title bar reads "Document1 — Not saved". The status bar reads **Page 1 of 1**.

If WordCraft is already open with a document, press `Ctrl+N` instead. A new document opens in the same way.

### Write a heading

1. Type `Garden notes`.
2. On the **Home** tab, in the **Styles** group, choose **Heading 1**. You can also press `Ctrl+Alt+1`.

A style is a saved set of formatting. The line is now a heading: it is larger and bolder. The **Navigation Pane** (**View** > **Show**) lists it under **Headings**. Later chapters explain styles. For now, use **Heading 1** for the title.

### Write a paragraph

1. Press `Enter` at the end of the heading. The caret moves to a new line, and the new line has the **Normal** style again.
2. Type `This spring I plan to grow three things on the balcony.`
3. Press `Enter`.

If a line keeps the heading style when you do not want it, choose **Normal** in the **Styles** group, or press `Ctrl+Shift+N`.

### Make a list

1. Type `Tomatoes`.
2. In the **Paragraph** group of the **Home** tab, choose **Bullets**. The shortcut is `Ctrl+Shift+L`. A bullet appears before the word.
3. Press `Enter`. A new bullet appears. Type `Basil`.
4. Press `Enter` and type `Mint`.
5. Press `Enter` once more, with the new bullet still empty. The empty bullet goes, and the list ends.
6. Type `Water them every morning.`

The result is a heading, a paragraph, three bullets and a last line. At the bottom of the window, the status bar shows **Page 1 of 1** and **20 words**.

You can also begin a list by typing an asterisk and a space at the start of a line. WordCraft turns it into a bullet.

### Change your mind

If you make a mistake, press `Ctrl+Z` to undo it, or choose **Undo** in the Quick Access Toolbar. `Ctrl+Y` redoes what you undid. The arrow next to **Undo** lets you go back several steps at once.

To try it, select the word `Basil` by double-clicking it, and press `Ctrl+B` to make it bold. Press `Ctrl+B` again to make it plain. This is the normal way to apply a format: select, then choose.

### Save the document as .docx

1. Press `Ctrl+S`. For a document with no file, **Save** asks where to put it.
2. A file window opens. The name is already filled in as `Garden notes.docx`. WordCraft takes the name from the first words of the document, up to the first full stop or similar mark.
3. Choose a folder, for example Documents.
4. Check that the file type is .docx. A new document is saved as .docx by default. The list of types offers the other formats.
5. Choose **Save**.

The title bar now reads "Garden notes — Saved". If you make another change, it reads "Garden notes — Edited", and `Ctrl+S` saves again, now without a question. A .docx file opens in most word processors, so you can send it to other people.

You can also reach the same window through **File** > **Save As** > **Browse…**. Use **Save As** whenever you want to keep the document under a new name or in another format. The shortcut is `F12`.

### Save a PDF copy

A PDF is a fixed copy that looks the same on every computer. It is the usual way to share a document that people only need to read.

1. Choose **File** > **Export**.
2. In the list of formats, choose **PDF document**.
3. A file window opens with the name `Garden notes.pdf`. Choose a folder and choose **Save**.

The PDF is a copy. Your document stays open under its own name, `Garden notes.docx`, and the title bar does not change. The list on the **Export** page also has other formats, such as plain text and Markdown. The **Share** button at the end of the tab strip opens the same page.

### Check the result

Open the two files with your computer's file manager. You should see `Garden notes.docx` and `Garden notes.pdf` in the folder that you chose. Open the PDF in any PDF viewer. It has one page with the heading, the sentence, the three bullets and the last line.

## Summary

You can now install WordCraft and keep it up to date. The start screen gives you a blank document, a template or a recent file. The window has a title bar with AutoSave, the Quick Access Toolbar and Search, a tab strip, the ribbon, the page, panes on the side and a status bar. The ribbon has tabs, and the tabs have groups. When you cannot find a button, press `Alt+Q` and search for it by name. A document is saved with `Ctrl+S`, and **File** > **Export** makes a PDF copy.

The next chapter covers the File pages in detail. After it, the chapters follow the ribbon, tab by tab.
