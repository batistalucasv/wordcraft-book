# File

The **File** tab is the first tab of the ribbon. It does not show tools for your text. It opens a full-window page with everything that concerns the document as a whole: starting a new one, opening and saving files, protecting them, printing, and the settings of the program itself.

This chapter goes through those pages one by one. It does not repeat the first steps of the previous chapter. It spends more time on the places where work can be lost: saving in a format that drops content, a password you cannot recover, and closing without saving.

On macOS, read **Command** wherever the text says **Ctrl**. The shortcuts are the same otherwise.

## The File page

Click **File** to open the File page. The side menu at the left lists the pages: **Home**, **New**, **Open**, **Info**, **Recover**, **Save**, **Save As**, **Print**, **Export**, **Close** and **Options**. **About** is at the foot of the menu. A community link is above it, unless you turned it off in the options.

**Save** and **Close** are not pages. They act at once. **Save** saves the document, or sends you to **Save As** if the document has no file yet. **Close** closes the document.

To leave the File page and go back to your text, press **Esc** or click the arrow at the top of the side menu.

From the keyboard, press **Alt**, then **F**, then the letter on the page's badge. **Options** is **T**.

If no document is open, for example after you close the last one, only **Home**, **New**, **Open** and **Options** work. The other entries are grayed out.

![The File page with the side menu at the left](figures/file-page.png "The WordCraft File page in the light theme, with the blue side menu listing Home, New, Open, Info, Recover, Save, Save As, Print, Export, Close and Options, and Info selected")

## New documents and templates

### Start a new document

Use *New* to start a document without leaving the one you are working on. WordCraft opens the new document beside the others, so nothing you have open is closed or replaced, and it does not ask about unsaved changes.

1. Press **Ctrl+N**. Or open **File** and choose **New**.
2. Click **Blank document**, or click another template. A new document opens at once.

A new document has no file yet. Its title is a name such as *Document2*. The first **Save** asks where to put it.

A blank document starts on the paper size of your region (see **Region** in the Options section below). It is written in the proofing language you saved as the default in **File** > **Options** > **Language**.

### Choose a built-in template

The **New** page shows a gallery of templates with a small picture of each first page. A search box named **Search for templates** is above them. It looks in the template names. If nothing matches, the page says so. The **Home** page shows the first four templates and a **More templates →** link that opens **New**.

| Template | What you get |
| --- | --- |
| Blank document | An empty page. |
| Studio handbook | A two-page sample document with a title, headings and several paragraphs. |
| Letter | A one-page letter with a sender block, a date, a recipient block and a short body. |
| Résumé | A one-page résumé with sections for experience, education and skills. |
| Report | A one-page report with a title, a subtitle line and sections for summary, background, findings and recommendations. |

The templates contain sample text. Replace it with your own. In the **Letter**, the date is plain text for the day you created the document. It does not update later.

### Keep your own templates

A personal template is a normal Word template file (.dotx or .dotm) that you keep in a folder of your own. Use it for anything you start again and again: a letterhead, a report cover, meeting notes. The idea follows the Craft Wiki guide to the default new document [@wiki-new-document].

To make one:

1. Make a document with everything that every copy needs: header, footer, logo, margins and placeholder text. Leave out what changes each time.
2. Open **File** > **Save As**.
3. Click **Save as Word Template…**. The file dialog starts in your templates folder.
4. Give the template a name and save it.

The folder is made for you the first time. Its name is shown in the tooltip of **Refresh** on the **New** page, and you can change it in **File** > **Options** > **Advanced**, under **File locations**, in the **User templates** row. WordCraft does not accept a network folder for templates.

To start a document from your template:

1. Open **File** > **New**.
2. Find the **Personal** section under the built-in templates. If your new template is not there, click **Refresh**.
3. Click the template.

WordCraft opens a new, untitled copy. The first **Save** asks for a name, so the template stays as it was. If a template cannot be read, the page shows the reason.

There are two limits to know.

- After you click **Save as Word Template…** and save, the document in your window is the template itself. Anything you type and save from then on changes the template. Close it, or use **Save As** to give your work a normal name, before you carry on.
- **File** > **Open** on a .dotx file edits the template itself. That is how you change a template later. Only the **New** page starts a new document from it.

### Change what a blank document starts with

A blank document uses the built-in formatting unless you saved your own. You save new defaults from the font dialog and from the style dialogs, which later chapters explain. If you want to go back to the built-in formatting, open **File** > **Options** > **Advanced**. In the **Default formatting** group, click **Reset…**. This deletes the saved formatting for new documents and cannot be undone. Documents that are open do not change [@wiki-new-document].

![The New page with the template gallery and a Personal section](figures/file-new.png "The File page with New selected: search box, five built-in templates from Blank document to Report, and a Personal section showing Refresh and two templates")

## Open and recent files

### Open a file

Use *Open* to work on a file that is already on your computer.

1. Press **Ctrl+O**. Or open **File** > **Open**.
2. Click **Browse…**. The system file dialog opens.
3. Choose a file and confirm.

On Linux and the BSD systems, the page has a second button, **Browse in WordCraft…**. It opens WordCraft's own file browser. Use it when the system dialog does not appear.

The shortcuts for **Open** are **Ctrl+O**, **Ctrl+F12** and **Ctrl+Alt+F2**.

What happens next depends on the file.

- **The file is already open.** WordCraft shows that document. It does not open a second copy.
- **The current document is an untouched blank one.** The new file takes its place.
- **Any other case.** The file opens beside your open documents.
- **The file is empty.** It opens as a new blank document. When you save, the text goes to that file.
- **The file is a text file with an unusual name.** A file with no extension or a different one opens as plain text when its content is text. A binary file that WordCraft does not know is refused with a message.

The file dialog offers three types: **Documents**, **Word document** and **All files**. WordCraft opens these kinds of file: Word documents and templates (.docx, .docm, .dotx, .dotm), older Word files (.doc, .dot), OpenDocument text files (.odt, .ott, .fodt), Rich Text Format (.rtf), plain text (.txt), Markdown (.md), web pages (.html, .htm, .mht, .mhtml), LaTeX (.tex), Word XML (.xml) and WordCraft's own .json.

WordCraft cannot open a PDF. The error says that the format is not a document or text file. A PDF is only an output format here.

> **Note:** Older Word files (.doc and .dot) are import-only. You can read and edit them, but WordCraft cannot write that format. When you press **Save**, WordCraft opens **Save As** and suggests .docx instead. The original file stays unchanged.

### Open a file that has a password

If a file is protected with a password, WordCraft asks for it before it opens the file. If you type the wrong one, the prompt comes back with a message that the password is not right and that passwords are case-sensitive. Cancel to stop.

WordCraft opens password-protected Word and OpenDocument files. This support has not been checked against files made by Word, so try your own files before you depend on it.

A document opened with a password is saved with the same password again. Read the section on passwords under **Info and protection** below for what this means.

### Open a recent file

The **Home** page and the **Open** page both list the documents you opened lately, the newest first. Click a name to open it. If WordCraft cannot open it, because the file was moved or deleted or you may not read it, the page shows an error line that says why, and the File page stays open.

When you have no recent documents, the **Open** page says: *Documents you open will show up here.*

To change how many documents the list shows, open **File** > **Options** > **Advanced** and change **Recent documents to show**. The default is 12. The highest value is 50. A value of 0 shows none.

![The Open page with the Browse button and the recent list](figures/file-open.png "The File page with Open selected: Browse and Browse in WordCraft buttons above a Recent list of five documents")

## Save and Save As

### Save

Use *Save* to write your changes to the file the document already has.

1. Press **Ctrl+S**. Or open **File** > **Save**.

The shortcuts for **Save** are **Ctrl+S**, **Shift+F12** and **Alt+Shift+F2**.

If the document has no file yet, **Save** takes you to **Save As**. If the document came from a legacy .doc file, it also takes you to **Save As** with .docx suggested.

WordCraft writes the file carefully. It first prepares the whole new file in a temporary file next to the original. Only when that succeeds does it replace the original. If something fails, for example because the disk is full or you may not write in the folder, the original bytes stay as they were and WordCraft tells you. There is no lock on the file, however. If two programs save the same file, the last one to finish wins.

### Save under a new name or format

Use *Save As* to choose a new name, a new folder or a new format.

1. Press **F12**. Or open **File** > **Save As**.
2. Click **Browse…**. On Linux and the BSD systems you can click **Browse in WordCraft…** instead.
3. Type a name and choose a type from the type list. Confirm.

On macOS, **Command+Shift+S** also works. Elsewhere the alternative is **Alt+F2**.

The type list names every format WordCraft can save, with the format of your document first. WordCraft decides the format from the end of the file name. If you type a name without an ending, WordCraft adds the one of the selected type. If the save fails, the **Save As** page shows the reason.

If the folder dialog starts in a place you do not want, look at **Default local file location** under **Options**.

The types are Word Document, Word Macro-Enabled Document, Word Template, Word Macro-Enabled Template, PDF, Plain Text, Markdown, Web Page, Rich Text Format, OpenDocument Text, OpenDocument Text Template, Flat OpenDocument Text, LaTeX, PNG Image, JSON and XML.

### Formats that keep your document and formats that do not

This is the most important thing in this chapter. Not every format in the list can hold everything you wrote. WordCraft treats the formats in two groups.

**These formats are your document's own file:** .docx, .docm, .dotx, .dotm, .odt, .ott, .fodt, .rtf, .json and .xml. After **Save As** in one of them, the title bar shows the new name, the document counts as saved, and **Save** writes to the new file from then on.

**These formats are copies:** .pdf, .txt, .md, .html, .tex and .png. When you choose one of them in **Save As**, WordCraft writes the file but does not move your document to it. The document still has its old name and still counts as unsaved. The next **Save** goes to the original file, not to the copy. WordCraft does this because those formats cannot be read back without losing parts of your document. The one exception is a file you opened in that format. A .txt file that you opened and edited is saved as .txt again.

This has a practical result. If you use **Save As** to make a .txt or a .pdf and then close the document, WordCraft asks about unsaved changes, because the document itself has not been saved in a format that keeps everything. Answer **Save** to write it to the original file.

What a copy loses depends on the format. The table below shows what WordCraft does with the common kinds of content.

| Content | .docx, .odt | .rtf | .html | .md | .txt |
| --- | --- | --- | --- | --- | --- |
| Text and paragraphs | Kept | Kept | Kept | Kept | Kept |
| Heading and title styles | Kept | Kept | Kept as headings | Title becomes a heading | Lost |
| Text color | Kept | Kept | Kept | Lost | Lost |
| Bold and italic | Kept | Kept | Kept | Kept | Lost |
| Tables | Kept | Kept | Kept | Kept | Become lines separated by tabs |
| Headers and footers | Kept | Lost | Lost | Lost | Lost |
| Comments | Kept | Kept | Lost | Lost | Lost |

The comments of a document can be written at the end of an HTML, Markdown or text copy if you turn on **Print Markup** (see the Print topic). Even then, only the comment text and its author are written.

Other limits apply to rarer content. A Word 2003 XML copy drops shapes, text boxes, groups, charts, equations, ink, macros and theme colors, and makes floating pictures inline. PDF and PNG files are pictures of the pages, so you cannot edit them again in WordCraft.

> **Warning:** Before you save a document in a format that is not .docx or .odt, keep a copy of the original. Then open the new file again and check that it holds what you need. The .docx output has not been tested against a large set of real-world Word files, so look at an important .docx file in another program too.

### AutoSave

*AutoSave* writes your changes to the file a moment after you stop typing. The switch is at the left of the title bar, labeled **AutoSave**.

AutoSave does not start by itself for every file. It covers a document when all of these are true:

- The document has a file. A new document that was never saved has none. Its tooltip says: *Save the document to turn on AutoSave*.
- The file is in a format that keeps everything. A .txt, .md or .html file cannot be covered, and the tooltip says so.
- You saved the document in WordCraft in this session. A file that you only opened is not rewritten until you save it once, or until you turn the switch on yourself.

When you click the switch while it is blocked, WordCraft offers **Save As** where that helps. The same setting is in **File** > **Options** > **Save**, in the row **AutoSave documents you have saved in WordCraft**. It is not available in the browser version, which cannot write to your files.

When AutoSave works, it saves while you work, at most once every two and a half seconds and only after the caret has been still for a moment. It writes over the file. It does not keep an earlier version. If you want to keep the version you had before a session of editing, use **Save As** to make a copy under another name first.

AutoSave never writes over a file that another program changed after you opened or saved it. It would lose that program's changes. Instead, AutoSave stops and the status bar says that it failed. AutoSave also stops after any other write error. In both cases, the message tells you to save the document to turn AutoSave back on.

### Rename a document

Click the document name in the title bar. WordCraft asks for a new name. The rename works in the folder where the file is. It keeps the file's ending, so you can type the name with or without it. A name cannot contain path separators or other characters that file names cannot hold. For a document that has no file yet, the name is only the name that **Save As** suggests.

The rename changes the file on disk at once. You do not need to save.

### Close a document

Use *Close* to finish with a document and keep the window.

1. Press **Ctrl+W**, or **Ctrl+F4**. Or open **File** > **Close**.

If the document has unsaved changes, WordCraft asks. The prompt has three choices:

- **Save** writes the document and then closes it. If the save fails, nothing closes, the prompt comes back and the message says that nothing was lost. If you save a new document in a format that cannot keep everything, such as .txt, the document stays open and the status bar tells you to save it as a Word document.
- **Don't Save** closes the document and throws away the changes. It also deletes the recovery copy of that document, so there is no way back.
- **Cancel** leaves the document as it is.

Closing the last document does not close the window. The window stays, with no page, and **New** or **Open** goes on from there. When you close the window itself or quit the program, WordCraft asks the same question about each document with unsaved changes, one after the other.

![The Save As page](figures/file-save-as.png "The File page with Save As selected, showing the Browse, Browse in WordCraft and Save as Word Template buttons")

## Recovery

WordCraft keeps a copy of every document with unsaved changes while you work, new drafts included. If the program or the computer stops without warning, you can get the work back. The Craft Wiki has a page on this [@wiki-recovery].

Recovery is not a backup. It protects you from a crash, not from a wrong decision. It does not help if you chose **Don't Save**, and it keeps no history of earlier versions.

### Get your work back

*Recover Unsaved Documents* is the page **File** > **Recover**.

When you start WordCraft after a crash, it opens the **Recover documents** page by itself if it finds copies. If you start WordCraft by opening a file or by choosing **New**, that document stays in front and the page does not open. The copies are still there. Open **File** > **Recover** at any time to see them.

1. Open **File** > **Recover**.
2. Find the document in the list. Each row shows a name and the time of the copy.
3. Click **Restore**.

WordCraft opens the copy as a new, unsaved document beside your open ones. It has no file. If you had an untouched blank document open, the copy takes its place. Use **Save As** to keep it. Restoring never changes your original file, and the restored document is not allowed to write over an earlier file by AutoSave.

The page has more buttons:

- **Discard…** deletes a copy, after it asks you: *Discard the recovery copy of …?* The question adds that this cannot be undone and that your original file stays unchanged.
- **Continue without restoring** closes the page and leaves the copies where they are for later.
- **Refresh** reads the list again.

If you had several documents open, each one has its own copy, and the page lists all of them. The page shows only copies from earlier runs. The copies of the documents you have open now are not listed. They are safe.

### When copies are made and deleted

WordCraft makes a copy of a document at most once every 10 seconds, and only when the document changed since the last copy. The last seconds of typing before a crash can therefore be lost.

What happens to a copy depends on what you do with the document:

| What you do | What happens to the copy |
| --- | --- |
| Save the document | The copy is deleted. |
| Close it and choose **Don't Save** | The copy is deleted. |
| Choose **Don't Save** when you quit | The copy is deleted before WordCraft exits. |
| The program or computer crashes | The copy is kept. |

Copies stay until you save the document or discard the copy. They are not deleted after some time. The copies live in a private folder of your user profile, on your computer only. There is no cloud copy and no version history.

Recovery keeps the document as WordCraft holds it in memory. It cannot bring back content that was already lost when a file was opened, and it cannot make a later save more faithful than the format allows.

### Documents with a password

WordCraft does not keep recovery copies of a document that has a password. A copy would not be protected. When you apply a password, WordCraft deletes the copies it already had for that document. If it cannot delete them, the password is refused. A document that you opened with a password keeps recovery off for that session. On the **Recover** page, a note says: *Recovery is disabled while this document has a password.* If you remove the password, recovery works again from then on. Save password-protected documents often [@wiki-recovery].

![The Recover page with two copies](figures/file-recover.png "The File page with Recover selected: heading Recover documents, two unsaved draft rows with Restore and Discard buttons, Continue without restoring, and Refresh")

## Info and protection

### Properties and statistics

The **Info** page shows the properties of the document and some counts. It works only while a document is open.

The left column has **Properties**: **Title**, **Subject**, **Author**, **Keywords** and **Category**. These are the properties saved inside the file. Other programs show them in a file's details. Each change goes into the document as you type, and the keystrokes of one visit to a field count as one undo step.

Below the fields, **Advanced Properties…** opens a dialog for custom properties. Each one has a name and a text value. You can add, change and delete them there. Only text values are available.

The right column has **Statistics**: the numbers of **Pages**, **Words**, **Paragraphs**, **Sections** and **Comments**, and the **Location** of the file. A document with no file shows *Not saved yet*.

### Protect with a password

*Encrypt with Password* locks the file so that it cannot be opened without the password. The page group is **Protect Document**.

1. Open **File** > **Info**.
2. In **Protect Document**, click **Encrypt with Password…**. The button reads **Change Password…** when a password is already set.
3. Type the password in the prompt and confirm.
4. Save the document.

The status bar says: *The document will be saved with a password. Save it to protect it.* Setting the password marks the document as changed, and nothing is encrypted until the next save. If you close without saving, the file on disk keeps its old state.

To remove the password, click **Remove Password**, or open the prompt and confirm an empty password. The status bar says: *The password is removed. Save the document to keep the change.* Save again to write the file without it.

The **Protect Document** text tells you the state: *Anyone can open this document. Encrypt it with a password to keep it private.* or *A password is required to open this document.*

Read these limits before you use a password.

- **You cannot get the file back without the password.** A .docx file is encrypted with AES-256. WordCraft has no password reset and no password recovery. Keep the password in a safe place, and keep an unprotected copy if the content matters.
- **Only some formats keep the password.** These are .docx, .docm, .dotx, .dotm, .odt and .ott. If the document has a password and you choose another type in **Save As**, WordCraft refuses and writes nothing. The message says that the format cannot keep the password, and tells you to remove the password or export a copy.
- **Exported copies are not protected, except in the formats above.** **File** > **Export** writes copies, and a copy as a PDF, text, Markdown, web page, RTF or image is written without a password, even if the document has one. A copy as .docx or .odt keeps the password. Check the format before you send an exported file to someone.
- **There is no recovery copy** while the document has a password, as the previous topic says.
- **Not checked against Word.** Password-protected files were tested with files made by WordCraft, not with files made by Word.
- **A password only guards the file.** It does not stop someone who knows it from editing the document, and the editing restrictions below do not encrypt anything.

### Limit editing

Limits on what readers can change, such as read-only or comments only, are set with **Restrict Editing** on the **Review** tab, in the **Protect** group. They are not on the **Info** page. A restriction is not encryption. A restriction can have its own password, and someone who can open the file can still read it.

### Remove your name and dates when you save

Documents carry names and dates: the author in the properties, the authors of comments and tracked changes, and the time of each. Before you send a file outside your team, you may want to remove them.

1. Open **File** > **Options** > **Save**.
2. In the group **Privacy for this document**, tick **Remove my name from comments, changes and file properties when saving**. This writes the comment and change authors as *Author* and leaves out the creator and the last-modified-by name.
3. Tick **Leave out the date and time of comments and tracked changes when saving** if you also want to drop the dates.

These settings are saved with the document. They apply only to the saved file. The document you are editing keeps its real names and dates. The date and time that the file was last saved remain in its properties.

![The Info page](figures/file-info.png "The Info pane showing Properties fields on the left, Protect Document buttons below them, and Statistics on the right")

## Print

### The Print page

Use *Print* to send the document to a printer, or to make a PDF of the pages you choose.

1. Press **Ctrl+P**. Or open **File** > **Print**.
2. Choose the settings. The preview at the right shows the pages as they will print.
3. Click **Print**, or press **Enter** while nothing on the page has the keyboard focus.

The shortcuts for **Print** are **Ctrl+P**, **Ctrl+Shift+F12**, **Ctrl+F2** and **Ctrl+Alt+I**.

The settings are:

| Setting | What it does |
| --- | --- |
| **Copies** | How many copies to print, from 1 to 999. With more than one copy, **Collate copies** keeps each copy's pages together. It is on by default. |
| **Pages** | **All pages**, **Current page**, **Selected pages** (the pages that your selection touches) or **Custom range**. A custom range takes text such as `1-3, 5`. |
| **Pages in the range** | **All pages in the range**, **Odd pages only** or **Even pages only**. This is useful for printing on both sides by hand. |
| **Orientation** | **Auto orientation**, **Portrait** or **Landscape**. It is fixed at **Landscape** when you print 2 pages per sheet or a booklet. |
| **Pages per sheet** | 1, 2, 4, 6, 9 or 16 pages on one sheet, or **Booklet (left binding)** or **Booklet (right binding)**. |
| **Scale to paper size** | **No Scaling** keeps each page's own size. A paper name scales every page onto that paper, centered. Only the printout changes. The document keeps its size. |
| **Print Markup** | A check box at the top of the page. See below. |

A line under the choices tells you how many pages will print, for example *3 of 5 pages will print*. A range that does not exist shows an error there. For a booklet, the note says: *Booklets: duplex on the short edge. Blank pages are added at the end.* The settings belong to the Print page only. They are not saved with the document.

### Print to a PDF file

Click **Save these pages as PDF…** to write the chosen pages to a PDF file. This uses the same settings: the range, odd or even pages, pages per sheet, scaling and copies. It is also the way to print on a system without a printer: save the PDF and print it from any viewer.

### Print Markup

*Print Markup* decides whether comments and tracked changes are in the output. When it is on, a PDF or an image shows tracked changes marked and each page scaled down beside a column with the comments in balloons. An HTML, Markdown or text copy gets a list of the comments at the end. When it is off, those outputs show the text without comments. The check box is off by default. It applies to prints, PDFs, page images and copies.

![The Print page with settings and preview](figures/file-print.png "The File page with Print selected: Print button, settings column with Copies, Pages and Pages per sheet, and the document preview on the right")

## Export

### Save a copy in another format

*Export* writes a copy of the document in another format and leaves your document as it is. The document keeps its own file, its name and any unsaved changes. The next **Save** still goes to the original.

1. Open **File** > **Export**.
2. Click the format you want.
3. Choose a name and a folder in the file dialog, and confirm.

The page says: *Save a copy in another format. Printing goes through a PDF you can print from any viewer.* A refused or failed export shows its reason on the page. When it works, the status bar says *Exported* and the path. The same list of formats is at the foot of the Print page.

The formats are:

| Button | File ending |
| --- | --- |
| PDF document | .pdf |
| Word document | .docx |
| Word XML Document | .xml |
| Word 2003 XML Document | .xml |
| OpenDocument Text | .odt |
| OpenDocument Text Template | .ott |
| Flat OpenDocument Text | .fodt |
| Rich Text Format | .rtf |
| Web page | .html |
| Markdown | .md |
| LaTeX | .tex |
| Plain text | .txt |
| Page image | .png |

WordCraft gives the file the ending of the format you chose. If you type `notes.docx` while exporting plain text, the file is `notes.txt`. For the two XML formats, if WordCraft has to change the ending and a file with the new name already exists, it refuses and asks you to choose another name.

On Linux and the BSD systems, **Browse in WordCraft…** asks for the place in WordCraft's own browser.

### What each export keeps

Everything said earlier about formats that lose content applies to export. Use a **Word document**, **OpenDocument Text** or **Rich Text Format** copy when someone must edit the file. Use **PDF document** when the look of the pages matters more than editing. Use **Plain text** or **Markdown** only when you need the words.

**PDF document** has selectable text, links and an outline from your headings. It has no PDF/A option. A PDF cannot be opened again in WordCraft, so keep the editable file. **Page image** saves the first page only.

![The Export page with the list of formats](figures/file-export.png "The File page with Export selected, showing the list of export format buttons from PDF document to Page image")

## Options

*Options* holds the settings of the program. Open it with **File** > **Options**, or press **Alt**, **F**, **T**. It is open even when no document is open.

The page has a list of panes. Click a name to see its settings. WordCraft remembers the pane you used last. Most settings take effect at once and are saved for your user account, not in the document. The exceptions are in **Save**, where the privacy settings belong to the open document.

| Pane | What it holds |
| --- | --- |
| **General** | The look of the interface, the start screen, your name and initials. |
| **Display** | Formatting marks, rulers, numerals, the status bar count and printing. |
| **Proofing** | AutoCorrect, spelling and grammar checks and the custom dictionary. |
| **Save** | AutoSave, privacy for the document and the default file folder. |
| **Language** | The language of the interface, the proofing language and dictionaries. |
| **Accessibility** | Animation and Read Aloud. |
| **Advanced** | Editing behavior, units and region, folders, scrolling and customization. |
| **Agents** | Information for automation and AI agents. |

These are the settings that people change most often.

### General

- **Interface theme** is **Light**, **Dark** or **Use system setting**.
- **Interface size** makes the ribbon, menus and dialogs larger or smaller. **Auto** follows the display scaling of your system. The size of the page itself is a different setting, the document zoom.
- **Screen paper color** and **Dark page (white text on black)** change how the page looks on screen only. Saving, printing and PDFs do not change.
- **Show the mini toolbar when text is selected** turns the small toolbar on or off.
- **Tell me when a document's missing fonts can be downloaded** controls a notice on opening.
- **Show the Start screen when WordCraft starts**, under **Start-up**. On: WordCraft opens on **File** > **Home**. Off: it opens a blank document [@wiki-new-document].
- **User name** and **Initials**, under **Personalize**. WordCraft records new comments and tracked changes under this name and these initials. The name field is not available while Restrict Editing is active.

### Display

- **Formatting marks**, **Show rulers**, **Numerals** and **Status bar count** change what the page and the status bar show.
- **Print the page color** and **Update fields before printing** are in the **Printing** group. Both are off by default. Turn on the second one when fields such as page counts must be current on paper.

### Proofing

- **AutoCorrect Options** is a button that opens the AutoCorrect dialog.
- **Ignore words in capitals**, **Ignore words with numbers** and **Ignore web and file addresses** are on by default.
- **Check spelling as you type** and **Mark grammar errors as you type**. The grammar setting needs the spelling setting.
- **Custom dictionary** holds the words you added. **Dictionary file** names the file. Empty means *custom-dictionary.txt* in the settings folder.

### Save

- **AutoSave documents you have saved in WordCraft**, **Privacy for this document**: as described in the topics above.
- **Default local file location** is a folder for **Open**, and for **Save As** of a document that you have never saved. It is not in the browser version [@wiki-file-location].

To set the folder, type its full path in the box and click **Apply**. The folder must exist on your computer. A relative path or a network path is not accepted. If WordCraft cannot use the path, a message under the box says why and the setting stays as it was. Click **Clear** to go back to the system's usual folder.

The dialogs use the folder like this. A folder you picked in an earlier dialog of the same session takes priority over the default. **Save As** for a document that already has a file starts in that document's folder. If the default folder is later moved or deleted, the dialogs start in the system's usual folder until you choose another one [@wiki-file-location].

### Language

- **Interface language** changes menus and commands, not your documents.
- **Your languages** lists the languages in use with their proofing status. Language packs add spelling and hyphenation for more languages.
- **Dictionaries folder** names a folder of Hunspell files that WordCraft uses first.

### Accessibility

- **Animation effects** is **Use system setting**, **On** or **Off**. **Read Aloud** has a speed slider.

### Advanced

- **Editing** has **Typing replaces selected text**, a switch that lets the Insert key toggle overtype, **Overtype** and **Show alignment guides when moving pictures and shapes**.
- **Recent documents to show**, as described above.
- **Measurement units** chooses inches, centimeters, millimeters, points or picas. **Automatic** follows your region.
- **Region** sets the paper that a new document starts on, the default units and the decimal separator.
- **Show KeyTips (Alt or F10)** turns the key badges on or off.
- **User templates** is the personal templates folder.
- **Default formatting** has the **Reset…** button described earlier.
- **Scrolling** sets the mouse wheel speed and, on most systems, the touchpad speed.
- **Display server**, on Linux, applies the next time WordCraft starts.

### Customization and agents

The **Customize…** buttons in **Advanced** open the dialogs for keyboard shortcuts and for the ribbon. The **Agents** pane holds the settings for AI agents. A later chapter covers all of these.

![The Options page](figures/file-options.png "The File page with Options selected and the Save pane open, showing the AutoSave option, Privacy for this document settings and Default local file location box")

## Summary

The **File** page holds the document-wide actions. **New** starts a document from a built-in or personal template. **Open** takes any of the readable formats, and the recent list is one click away. **Save** and **Save As** keep your work, but only .docx, .docm, .dotx, .dotm, .odt, .ott, .fodt, .rtf, .json and .xml become your document's own file. PDF, text, Markdown, web page, LaTeX and image files are copies that leave the document unsaved.

**Recover** returns the unsaved work of a crashed session, except for the last ten seconds or so. **Don't Save** deletes that copy. **Info** has the properties and the password. A forgotten password cannot be reset, and a password does not follow your work into exports in other formats. **Print** and **Export** make paper and copies. **Options** holds the settings that make the program yours.

In the next chapter, we move to the Home tab and start to format text.
