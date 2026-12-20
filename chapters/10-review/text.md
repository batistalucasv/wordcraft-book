# Review

The **Review** tab is where you polish a draft and work with other people. It checks spelling and grammar, reads the text out loud, manages proofing languages, checks accessibility, holds margin comments, records tracked edits, compares versions and locks a document against unwanted changes.

The tab has ten groups, from left to right: **Proofing**, **Speech**, **Accessibility**, **Language**, **Comments**, **Tracking**, **Changes**, **Compare**, **Protect** and **Ink**.

> **Note:** In the shortcuts of this chapter, `Ctrl` is the Command key on macOS.

![The Review tab of the ribbon with its groups from left to right](figures/review-tab.png "The WordCraft 0.21.0 window in the light theme with the Review tab open showing Proofing, Speech, Accessibility, Language, Comments, Tracking, Changes, Compare, Protect and Ink")

## Spelling and grammar

The **Proofing** group helps you catch typos, pick better words and measure the length of your draft.

![The Spelling and Grammar pane with suggestions for a misspelled word](figures/proofing-pane.png "A document page with a red wavy underline on misspelled words and the Proofing pane open showing suggestions, Ignore Once, Ignore All and Add to Dictionary")

### Check spelling and grammar

*Spelling & Grammar* scans the document from the caret and stops at each suspected mistake, showing suggestions you can apply in one click.

1. Click where you want to start checking, or go to the top of the document.
1. Click **Review** > **Proofing** > **Spelling & Grammar**, or press `F7` (or `Alt+F7`).
1. For each highlighted word, choose one of the suggestions and click **Change**, click **Ignore All** to skip every occurrence of that word in the session, or click **Add to Dictionary** to teach WordCraft a specialized term or proper name.

By default, WordCraft also underlines questionable words while you type. You can switch **Check Spelling as You Type** on or off in **File** > **Options** > **Proofing**.

### Look up synonyms and count words

Two other tools sit in **Review** > **Proofing**:

- **Thesaurus** (`Shift+F7`) looks up synonyms for the word at the caret so you can avoid repeating the same word in nearby sentences.
- **Word Count** (`Ctrl+Shift+G`) opens a summary showing pages, words, characters with and without spaces, paragraphs and lines, and lets you include or exclude text boxes. You can also click the word count on the status bar to open it.

> **Tip:** Select a single section or paragraph before pressing `Ctrl+Shift+G` if you only want to count the words in that selection.

## Read Aloud

Listening to your own text makes missing words and awkward phrasing jump out right away. *Read Aloud* speaks the document starting from the caret and highlights each sentence as it reads.

### Listen to the document

1. Click where you want reading to begin.
1. Click **Review** > **Speech** > **Read Aloud**, or press `Ctrl+Alt+Space`.
1. Use the floating **Read Aloud** controls to **Play/Pause**, jump with **Previous Sentence** or **Next Sentence**, adjust **Reading Speed** (from `0.5x` up to `3.0x`, where `1.0x` is normal speed), or click **Stop Reading**.

You can also toggle **Skip Citations and Bibliography** (enabled by default) so inline citations and reference lists do not interrupt the spoken flow.

> **Tip:** Use **Read Aloud** on the final pass after editing—hearing a paragraph aloud often catches repeated words that your eyes skim over.

## Language

A single document can mix languages, or be written in another variant such as British English or Brazilian Portuguese. The **Language** group tells WordCraft which dictionary and hyphenation rules belong to each stretch of text.

### Set the proofing language and language packs

*Language* sets the proofing language of the selected text, or of the entire document.

1. Select the text whose language you want to change (or leave the selection empty to change the whole document or set the preference for future documents).
1. Click **Review** > **Language** > **Language**.
1. Pick a language tag such as `en-US`, `en-GB`, `fr-FR` or `pt-BR`.
1. Optionally turn on **Do not check spelling or grammar** for code snippets or proper names, turn automatic language detection on or off, or set the chosen language as the default for future blank documents (**File** > **Options** > **Language** > **Set as Default**).

To check spelling and hyphenation in languages not included in the base download, open **File** > **Options** > **Language** > **Language Packs** to refresh the pack list and install or remove packs.

### What is not available: Translate

The **Language** group has a **Translate** button. In WordCraft 0.21.0 this feature is not available in the offline alpha because it requires an online translation service.

## Comments

Comments let reviewers ask questions and leave notes in the margin without editing the document text itself.

![A document with a threaded comment open in the Comments pane](figures/comments-pane.png "A document page with highlighted text linked to a comment thread in the Comments pane, showing Go to, Reply, Resolve and Delete controls")

### Add, reply to and resolve comments

*New Comment* attaches a note to the selected text (or to the word at the caret).

1. Select the phrase you want to comment on.
1. Click **Review** > **Comments** > **New Comment**, or press `Ctrl+Alt+M`.
1. Type your comment and confirm.

In the **Comments** pane (also opened from **Comments** at the right end of the tab strip or **Review** > **Comments** > **Comments Pane**), you can work with each thread:

- **Reply** adds a response inside the same thread.
- **Edit Comment** changes the wording of an existing comment.
- **Resolve** marks a thread as handled (or reopens it) without deleting the discussion.
- **Delete** removes one comment, every resolved thread, or all comments in the document.

### Move between comments and hide them

Use **Previous** and **Next** in **Review** > **Comments** to step from one comment to the next across the document. Click **Show Comments** to show or hide comment balloons and markers while you read.

## Track changes

When several people revise a document, *Track Changes* records every insertion, deletion and formatting change so the author can review each edit before making it permanent.

![Tracked insertions, deletions and the Reviewing Pane](figures/track-changes.png "A document page with underlined insertions and struck-through deletions in color, changed lines in the margin, and Track Changes active on the Review tab")

### Turn tracking on and choose how markup appears

1. Click **Review** > **Tracking** > **Track Changes**, or press `Ctrl+Shift+E`, to turn tracking on. Press it again to stop recording new changes (existing marks stay until accepted or rejected).
1. Use **Display for Review** and **Show Markup** to switch between seeing markup and checking how the clean text reads, and to filter which kinds of markup appear (insertions and deletions, formatting, comments or ink).
1. Click **Reviewing Pane** to list every recorded change with its author, timestamp and kind (`insert`, `delete`, etc.).

The **Track Changes Options** dialog lets you customize how marks look: underline or color for insertions, strikethrough or caret for deletions, double underline/strikethrough for moves, whether formatting changes are tracked, whether changed lines appear in the left or right margin, and whether comments and formatting appear in margin balloons or inline.

> **Tip:** Turning **Track Changes** off does not accept or remove changes already in the document—it only stops recording future edits.

### Accept or reject changes

The **Changes** group lets you decide the fate of each tracked edit one by one or all at once.

1. Click **Next Change** or **Previous Change** in **Review** > **Changes** to jump to a tracked edit.
1. Click **Accept** to keep the edit (or **Accept and Move to Next** to accept it and jump straight to the next change).
1. Click **Reject** to undo the edit and restore the original text (or **Reject and Move to Next**).
1. To clear the entire document in one step, open the **Accept** or **Reject** menu and choose **Accept All Changes** or **Reject All Changes** (optionally stopping Track Changes at the same time).

## Compare

When someone sends back an edited copy without turning on Track Changes, you can still see every difference by comparing the two files.

![Two versions compared with differences marked as tracked changes](figures/compare-documents.png "A compared document showing differences between an original and a revised file as tracked insertions and deletions with changed lines in the margin")

### Compare or combine two documents

*Compare* places two versions side by side internally and produces a document marking every difference as tracked changes. *Combine* merges revisions from multiple reviewers into one file.

1. Click **Review** > **Compare** > **Compare** (or **Combine**).
1. Pick the **Original document** and the **Revised document**, and optionally set an author label for the detected changes.
1. Choose comparison options: **Level** (**Word** or **Character**), **Case changes**, **White space**, **Formatting** and **Footnotes**.
1. Choose where to show the result: in the **Original** document, in the **Revised** document or in a **New** untitled document.

In **Character** level comparison, paragraphs longer than 2000 characters fall back to word-level comparison so large paragraphs stay responsive.

## Protect

Before sharing a final file or sending a form to fill out, you can restrict what other people are allowed to edit.

### Restrict editing

*Restrict Editing* locks parts of the document or limits changes to specific actions.

1. Click **Review** > **Protect** > **Restrict Editing**.
1. Choose an editing restriction mode: **No changes (Read only)**, **Comments** (reviewers can only add comments), **Tracked changes** (every edit is recorded as a tracked change and cannot be accepted away without stopping protection), or **Filling in forms**.
1. Optionally turn on **Formatting restrictions** to lock specific styles so readers can only apply unlocked styles.
1. Optionally select ranges and add **Exceptions** so everyone can still edit those specific paragraphs or fields.
1. Start enforcing protection, with an optional **Password**. To unlock a password-protected document later, you must enter the same password when stopping protection.

> **Note:** Keep a note of your protection password. If you forget it, WordCraft cannot remove password-enforced restrictions for you.

### What is not available: Block Authors

The **Protect** group also has **Block Authors**. In WordCraft 0.21.0 this command is unavailable because real-time co-authoring requires an online collaboration service that the offline alpha does not include.

## Accessibility

Checking accessibility makes sure screen readers and assistive tools can read your document properly.

### Check accessibility and alt text

*Check Accessibility* scans the document for structural and media problems—such as a missing document title, images without alternative text, or skipped heading levels—and lists each issue with how to fix it.

1. Click **Review** > **Accessibility** > **Check Accessibility** to open the **Accessibility** pane.
1. Click an issue in the list to jump to that element in the document and follow the suggested fix (for example, setting a title in **File** > **Info** or adding descriptions in the **Alt Text** pane).

You can also open the **Alt Text** pane directly from **Review** > **Accessibility** to write or edit alternative text descriptions for pictures and shapes.

### Hide ink while reviewing

If a document contains handwritten ink annotations drawn from the **Draw** tab, click **Review** > **Ink** > **Hide Ink** to hide or show ink strokes temporarily while you review the text.

## Summary

The **Review** tab brings proofing, collaboration and protection together. **Proofing** checks spelling and grammar (`F7`), looks up synonyms (`Shift+F7`) and counts words (`Ctrl+Shift+G`). **Read Aloud** (`Ctrl+Alt+Space`) speaks the draft aloud, **Language** assigns proofing languages and manages language packs (while **Translate** stays unavailable offline), and **Accessibility** checks structure and alt text. For teamwork, **Comments** (`Ctrl+Alt+M`) holds threaded feedback, **Track Changes** (`Ctrl+Shift+E`) records edits with **Accept** and **Reject** controls, **Compare** and **Combine** highlight differences between files, **Restrict Editing** locks down changes (while **Block Authors** stays unavailable offline) and **Hide Ink** toggles ink strokes.

A later chapter covers the **View** tab and **Outlining** mode, for changing how your document appears on screen.
