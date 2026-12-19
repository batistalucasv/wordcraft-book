# Home

The Home tab is the one you use most. It holds the buttons for the everyday work of writing: moving text around, changing how letters look, and shaping paragraphs. When a document opens, this tab is already in front of you.

![The Home tab of the ribbon, with its groups from left to right](missing/home-tab.png "The whole ribbon in the light theme with the Home tab open: the Clipboard, Font and Paragraph groups visible, the pointer resting on no button")

The tab is a row of groups. Each group has a name under its buttons. Some groups have a small arrow at a corner. This arrow is the **dialog launcher**: it opens a window or a pane with the settings of that group. The three groups described here come first, in this order:

- **Clipboard** copies, cuts and pastes, and copies the look of text.
- **Font** changes how the letters look.
- **Paragraph** changes how whole paragraphs are laid out.

Most buttons act on the **selection**. Select some text first, then press the button. If nothing is selected, a Font button changes the text you type next, and a Paragraph button changes the paragraph where the caret is.

Many buttons have a keyboard shortcut. This book writes shortcuts for Windows and Linux, such as Ctrl+B. On macOS, use the Command key where the book says Ctrl.

One idea helps with almost every button in this chapter. WordCraft has two kinds of formatting, and they work in different ways. **Character formatting** belongs to letters: font, size, bold, color. **Paragraph formatting** belongs to a whole paragraph: alignment, indents, spacing. The Font group changes the first kind. The Paragraph group changes the second. The Font topic below explains the difference with an example.

## Clipboard

The Clipboard group holds the tools that move text from one place to another. It also holds the tool that copies the look of text without copying the words.

On the left of the group is the large **Paste** button, with a small arrow under it. On the right, three smaller buttons are stacked: **Cut**, **Copy** and **Format**. The last one is the Format Painter, and its tooltip says so.

### Cut and copy

*Cut* and *Copy* take the selected text and keep it ready to paste. Copy leaves the text where it is. Cut removes it from the document.

1. Select the text.
2. Go to **Home** > **Clipboard** and press **Copy** or **Cut**.

The shortcuts are Ctrl+C for Copy and Ctrl+X for Cut. Copy also answers to Ctrl+Insert. Both buttons are unavailable while nothing is selected.

The copy keeps the formatting of the text. If you cut a word that is bold, it is still bold when you paste it.

### Paste

*Paste* puts the copied or cut text at the caret. If text is selected, the pasted text replaces it.

1. Click where the text must go.
2. Go to **Home** > **Clipboard** and press **Paste**.

The shortcuts are Ctrl+V and Shift+Insert.

A plain Paste keeps the formatting that the text had where you copied it. Copy a bold word, paste it into the middle of a plain sentence, and it stays bold. When this is not what you want, use one of the options below.

Tip: To move a word, cut it, click at the new place and paste. If you change your mind, Ctrl+Z undoes the paste in one step.

### Paste in another way

The arrow under the Paste button opens a menu with other ways to paste. They differ in what happens to the formatting.

- **Keep Text Only** pastes the words and drops all formatting. The text takes the look of the place where you paste it. The shortcut is Ctrl+Shift+Alt+V.
- **Merge Formatting** pastes the words with the look of the text around them. Emphasis that the copied text had, such as bold, is kept.
- **Paste as Nested Table** is for a copied table. If the caret is inside a table cell, the copied table is placed in that cell as a table within a table. A normal Paste in the same place would add its rows to the table or overwrite its cells instead.
- **Paste Special…** opens a window where you choose the format. It is explained in the next feature.

The first row of the menu is Paste itself.

Keep Text Only is the best choice when you copy from a web page or from another document and want the text to match your own. The pasted words then take the font, size and color of the paragraph.

### Choose the format of what you paste

*Paste Special* lets you decide which format of the copied content WordCraft reads. Use it when the clipboard holds the same content in several forms, for example a piece of a web page that is also available as plain text.

1. Copy the content.
2. Click where it must go.
3. Open the Paste menu and choose **Paste Special…**, or press Ctrl+Alt+V.
4. In the **Paste as:** list, choose one of the formats.
5. Press **OK**.

The list shows only the formats that the clipboard really offers. They can be:

| Format | What it does |
| --- | --- |
| Formatted Text | Keeps the fonts and formatting of the copied text. |
| Rich Text Format (RTF) | Reads the clipboard's rich text and keeps its formatting. |
| HTML Format | Reads the clipboard's web content and keeps its formatting. |
| Picture | Pastes the clipboard's picture. |
| Unformatted Text | Drops all formatting and pastes plain text. |

Below the list, a line named **Result** explains in one sentence what the selected format will do. If the clipboard is empty, the window says so and offers nothing to choose.

### Collect several copies in the Clipboard pane

WordCraft remembers the items that you copy or cut during the session. The *Clipboard pane* shows them, so you can paste an item that you copied a while ago, or paste all of them at once.

To open it, press the dialog launcher in the corner of the Clipboard group. The pane opens at the side of the page.

![The Clipboard pane](missing/clipboard-pane.png "The Clipboard pane open at the left of a document, showing a Paste All and a Clear All button above a list of three collected items, each with a small close button")

The pane has these parts:

- **Paste All** pastes every collected item at the caret, the oldest first.
- **Clear All** empties the list.
- Each item is a button that shows one line of the copied text. Click it to paste that item at the caret. A copied picture or object, with no text, shows as *(picture or object)*.
- A small close button next to an item deletes only that item.

Before anything is collected, the pane says that copied and cut items will appear in it.

The newest item is at the top. The pane keeps up to 24 items, and the oldest one goes when the list is full. It also skips a single copy that is very large, although that copy still goes to the clipboard, so a normal Paste works. Copying the same thing twice in a row adds only one item. The list is for the current session, so it starts empty each time you open WordCraft.

### Copy the look of some text

*Format Painter* copies the formatting of some text and applies it to other text. The words do not change. Use it when you have spent time on a heading and want the next heading to look the same.

1. Select text that has the formatting you want.
2. Go to **Home** > **Clipboard** and press **Format**. The button is outlined to show that it is ready.
3. Select the text that must get this look. The formatting is applied when you finish the selection.

A single click on the button works once. A double click keeps the Format Painter on, so you can paint several places in a row. The button then looks selected. To stop, press Esc or click the button again.

There are two more commands that do the same job in two steps, for people who prefer the keyboard:

- **Copy Formatting** (Ctrl+Shift+C) takes the formatting of the selection.
- **Paste Formatting** (Ctrl+Shift+V) applies it to the selection.

These two commands are not buttons on the ribbon. You can use them from the keyboard.

What gets copied depends on what you selected. This is the same difference between character formatting and paragraph formatting that was mentioned at the start of the chapter.

- If the source is part of a paragraph, such as a word, only the character formatting is copied: font, size, bold, color and similar settings. Paragraph settings such as alignment stay as they were in the destination.
- If the source is a whole paragraph, the paragraph formatting is copied too. It is applied to a destination only when the destination is also a whole paragraph. When you paint a single word, the word gets the character formatting and its paragraph stays unchanged.

Tip: To make a paragraph look like another one, select the whole text of both paragraphs, not only a few words.

## Font

The Font group changes the look of letters. It works on character formatting, so first it helps to see what that means.

### Character formatting and paragraph formatting

Every letter in a document has its own character settings: its font, its size, whether it is bold, its color. You can give one word a different look from the words around it. The Font group changes these settings for the selected text only.

A paragraph has settings of its own. They say how the paragraph sits on the page: aligned left or centered, indented or not, how much space it leaves above and below. These settings apply to the paragraph as a whole. They do not belong to any one letter.

An example makes this clear. Take the text *Lanterns light the harbor.* Select the word *Lanterns* and press **Bold**. Only those eight letters are bold. The rest of the sentence is not. Now press **Center**, which is a Paragraph button. The whole paragraph moves to the center, even though you selected only one word, because alignment is a paragraph setting. The bold stays on *Lanterns* and nothing else.

A simple rule helps you decide:

- If a setting can change from one word to the next in the same line, it is character formatting. Examples: bold, color, size.
- If a setting can only change from one paragraph to the next, it is paragraph formatting. Examples: alignment, indent, spacing between paragraphs.

This also tells you what to select. For character formatting, select exactly the letters you want to change. For paragraph formatting, you only need the caret somewhere in the paragraph. To change several paragraphs, select a part of each one.

Both kinds can be removed. The Font group has two commands for the character kind, described near the end of this topic. The Paragraph group has one for the paragraph kind.

### Choose a font and a size

*Font* and *Font Size* are the two boxes at the left of the top row of the group. The Font box shows the font of the selected text. The Size box shows its size in points.

1. Select the text.
2. In the **Font** box, type a name or open the list and click a font. Press Enter to confirm a typed name.
3. In the **Font Size** box, type a number or open the list and click a size.

The list of sizes goes from 8 to 72 points. You can type a size that is not in the list, such as 13, and the size can be a number with a decimal part, such as 10.5.

While the focus is in a box, the Up and Down keys and the mouse wheel step through the fonts or the sizes, and the text changes as you step. After you press Enter or choose from the list, the keyboard goes back to the document, so you can keep typing.

If the document uses a font that is not on your computer, WordCraft draws the text with another font. The font list has an **Add Font…** row for this. It lets you pick a font file from your computer (TTF, OTF, TTC, WOFF or WOFF2) and adds the font to WordCraft.

### Make text larger or smaller

*Increase Font Size* and *Decrease Font Size* are the two buttons beside the Size box. Each press moves the size to the next value in the list of sizes. For example, from 12 points an increase goes to 14 and then to 16. A decrease from 12 goes to 11.

The shortcuts are Ctrl+Shift+> for larger and Ctrl+Shift+< for smaller. On a keyboard where those need extra keys, Ctrl+Shift+. and Ctrl+Shift+, do the same.

There are two more shortcuts that change the size by exactly one point. They have no button: Ctrl+] makes the text one point larger, and Ctrl+[ one point smaller. They are good for small adjustments when the list steps are too big.

### Bold, italic and underline

*Bold*, *Italic* and *Underline* are the first three buttons of the bottom row. Each one is a switch. Press it to turn the style on, press it again to turn it off. While the selection has the style, the button looks pressed.

The shortcuts are Ctrl+B, Ctrl+I and Ctrl+U.

If you press one of these buttons with no selection, the style applies to the text you type next.

The Underline button is split in two. The left part switches a single underline on and off. The arrow opens a menu with more choices:

- A list of line styles, each shown as a sample of the line: single, double, thick, dotted, dashed, dot-dash, dot-dot-dash and wave.
- **Words only** underlines the words and leaves the spaces between them clear. The shortcut is Ctrl+Shift+W.
- **None** removes the underline.
- **More Underlines…** opens the Font window, described at the end of the topic.
- **Underline Color** opens a list of colors for the line. **Automatic** makes the line follow the color of the text. A color from the palette makes the line a different color from the letters.

Double underline also has its own shortcut, Ctrl+Shift+D.

Tip: Use underline with care. Readers often take underlined text for a link. Bold or italic is usually a better way to mark a word.

### Strikethrough, subscript and superscript

Three more switches follow in the bottom row.

- **Strikethrough** draws a line through the text. The shortcut is Ctrl+Shift+X. A double line is available as **Double Strikethrough** in the text effects menu, described below.
- **Subscript** lowers the text below the line. It is used in formulas such as H2O. The shortcut is Ctrl+=.
- **Superscript** raises the text above the line. It is used for powers, such as 10 to the power of 2, and for ordinal endings. The shortcut is Ctrl+Shift+=.

Subscript and superscript exclude each other. If the text is raised and you press Subscript, it is lowered instead. Press the same button again to return the text to the line.

### Put a frame around letters

*Character Border* draws a thin box around the selected characters. It is the next switch in the bottom row. It is a character setting: it belongs to the letters, not to the paragraph. For a box around a whole paragraph, use the Borders button of the Paragraph group, described later.

### Change capital letters

*Change Case* changes the capital letters of the selected text without retyping it. It is in the top row, and its tooltip reads Change Case. Its menu has five choices:

| Choice | Result on "lanterns light the harbor." |
| --- | --- |
| Sentence case. | Lanterns light the harbor. |
| lowercase | lanterns light the harbor. |
| UPPERCASE | LANTERNS LIGHT THE HARBOR. |
| Capitalize Each Word | Lanterns Light The Harbor. |
| tOGGLE cASE | LANTERNS LIGHT THE HARBOR. (each letter switches to the other case) |

This changes the letters themselves. It is not a look that can be switched off later, so use Undo if you need the old text back.

The shortcut is Shift+F3. Each press goes to the next choice of a short cycle: lowercase, then UPPERCASE, then Capitalize Each Word, then lowercase again.

If you want capitals only as a look, without changing the letters, use All Caps or Small Caps instead. They are in the text effects menu and in the Font window. Small Caps shows lowercase letters as smaller capitals. The shortcuts are Ctrl+Shift+A for All Caps and Ctrl+Shift+K for Small Caps. With these, the text is still stored in the case you typed.

### Color the letters and highlight them

Two buttons at the right end of the bottom row color the text.

*Font Color* changes the color of the letters. The button has two parts. Click the left part to apply the color shown on the button, which is the last one you chose. Click the arrow to open the palette and pick another color. **Automatic** at the top of the palette returns to the standard color of the text. **More Colors…** opens a window with a larger choice.

*Text Highlight Color* paints a colored background behind the letters, like a highlighter pen. It has the same two parts. The arrow opens a set of highlight colors: yellow, bright green, turquoise, pink, blue, red, dark blue, teal, green, violet, dark red, dark yellow, two grays and black. **No Color** removes the highlight. The first time, the button uses yellow. The shortcut is Ctrl+Alt+H.

After you choose **No Color**, the next click on the button removes the highlight from the selection instead of adding one.

Do not confuse highlight with the **Shading** button in the Paragraph group. Shading also paints a background. When you select only part of a paragraph, it shades that text, much as the highlight does. When you select the whole paragraph, or only put the caret in it, it shades the paragraph. This is explained in the Paragraph topic.

### Text effects

The *Text Effects and Typography* button is in the bottom row, between Enclose Characters and Text Highlight Color. It opens a menu with ready-made looks and finer controls:

- A gallery of eight ready-made looks. Their names are Solid Accent, Light with Outline, Hollow, Accent Gradient, Dark with Shadow, Soft Glow, Accent with Reflection and Warm Gradient with Outline. Click one to apply it to the selected text.
- **Text Fill** and **Text Outline** open lists of colors for the inside and the edge of the letters. Fill has No Fill, and Outline has No Outline.
- **Shadow**, **Glow** and **Reflection** open lists of presets.
- At the bottom: **Outline**, **Shadow**, **Small Caps**, **All Caps** and **Double Strikethrough**. These are simple switches. **Outline** and **Shadow** here give the letters a plain outline or a plain shadow.

The words do not change. Only how the letters are drawn changes.

Tip: Strong effects are for titles, not for body text. A paragraph with a shadow on every letter is hard to read.

### Remove formatting

Two commands bring text back to plain.

*Clear All Formatting* is in the top row, next to Phonetic Guide. It removes all character formatting from the selection, and it also sets the selected paragraphs back to **Normal**: they lose their alignment, indents and spacing, and a style such as Heading 1 becomes Normal. If you have only a caret, it clears the formatting that would apply to the next text you type.

*Reset Character Formatting* does only the character half. It removes the direct formatting of the letters, but keeps the paragraph as it is. It has no button. The shortcut is Ctrl+Space.

Use Reset Character Formatting when a paragraph is centered and spaced as you want, but the letters have picked up odd fonts or colors, for example after pasting from another source. Use Clear All Formatting when you want to start over.

### Enclose characters

*Enclose Characters* draws a circle, a square, a triangle or a diamond around one or two characters, as in a numbered mark. It is in the bottom row, after Character Border.

1. Select one character. Two narrow characters also work, such as two digits. A single full-width character, as used in Chinese, Japanese and Korean, also works.
2. Press **Enclose Characters**.
3. In the window, choose the **Enclosure** shape and a **Style**: **None**, **Shrink text** or **Enlarge symbol**. The **Preview** shows the result.
4. Press **OK**.

The **Text:** box shows the characters, and you can change them there. It holds at most two.

If the selection is longer, WordCraft says to select one full-width character or up to two half-width characters. The enclosed text is a single object in the paragraph, so it moves like one character. To change it later, put the caret next to it and open the window again.

### Add a pronunciation guide

*Phonetic Guide* puts a small line of text above the selected characters. It is used in Chinese and Japanese to show how a character is read, and it works for any text.

1. Select the characters.
2. Press **Phonetic Guide**, the button in the top row after Clear All Formatting.
3. Type the guide in the **Ruby text:** box. The **Base text:** box shows the selected characters.
4. Choose the **Alignment:** of the guide over the base text: Center, Distribute letters, Distribute spacing, Left, Right or Right (vertical). Set the **Offset (pt):** and the **Size (pt):** if the default does not fit.
5. Press **OK**.

To remove a guide, put the caret in it, open the window again and press **Remove**.

### The Font window

The *Font* window holds the character settings of the group in one place. It is useful when you want to change several things at once and look at a preview before you confirm.

To open it, press the dialog launcher of the Font group, choose **More Underlines…** in the Underline menu, or press Ctrl+D.

![The Font window](missing/font-dialog.png "The Font window open over a document with a word selected, showing the font, size, color and spacing boxes, the Effects box with nine check boxes, and the Preview box")

The window has these parts:

- **Font:** and **Size:** hold the font and the size. The size can be from 1 to 1638 points. When the selection holds East Asian text, the window shows two font boxes instead: **Asian text font:** and **Latin text font:**.
- **Font color:** has **Automatic** and a palette, with **More Colors…** for the full choice.
- **Spacing (pt):** adds space between letters, or takes it away with a negative number. The range is from −20 to 20 points. Wider spacing is often used in headings made of capital letters.
- **Kerning for fonts:** is a check box. When it is on, WordCraft adjusts the space between some pairs of letters, for text of the size in the box beside it and larger. That box is labeled **Points and above**.
- **Effects** holds nine check boxes: Bold, Italic, Underline, Strikethrough, Superscript, Subscript, Small caps, All caps and Hidden. The Underline box turns on a single underline.
- **Preview** shows a sample of the settings before you press OK. It notes that hidden text is not shown unless you display it.

When the selected text mixes values, for example two sizes, the box is left alone unless you change it. WordCraft applies only the settings that you changed. This keeps the other differences in the text.

Press **OK** to apply the changes as one step. Press **Cancel** to close the window without changing anything.

**Set As Default** is a button at the bottom of the window. It does not change the selected text. It makes the settings in the window the default character formatting of the document, so every paragraph that does not set its own look starts from them. A small window asks: **Use this formatting as the default for:** **This document only?** or **All documents based on the Normal template?** The second choice also applies the settings to new documents.

Tip: To change the font of a whole document, Set As Default is better than selecting all the text. The text that you format by hand later still keeps its own settings.

## Paragraph

The Paragraph group changes how paragraphs sit on the page. Its buttons work on the paragraph where the caret is, or on every paragraph that the selection touches. You do not need to select the whole paragraph.

The buttons covered here begin after the three list buttons at the start of the top row.

### Line up the text

Four buttons set the **alignment**, the way the lines of a paragraph sit between the margins. They are in the bottom row of the group, at the left. The one that is active looks pressed.

| Button | Shortcut | What it does |
| --- | --- | --- |
| Align Left | Ctrl+L | Lines start at the left margin. The right edge is uneven. |
| Center | Ctrl+E | Each line is centered between the margins. |
| Align Right | Ctrl+R | Lines end at the right margin. The left edge is uneven. |
| Justify | Ctrl+J | The text is spread so both edges are straight. |

Justified text gets its straight edge by widening the spaces between words. The last line of a paragraph stays at the left.

There is a fifth choice with a shortcut but no button: **Distributed** (Ctrl+Shift+J). It spreads the letters of every line, including the last one, from margin to margin. A short last line becomes a row of widely spaced letters, so use it with care.

Alignment is a paragraph setting. You do not have to select the whole paragraph. Put the caret in it and press the button.

### Choose the direction of the text

Two buttons next to the alignment buttons set the **text direction**: *Left-to-Right Text Direction* and *Right-to-Left Text Direction*. Use the second for languages such as Arabic and Hebrew, which are read from right to left.

The direction is a paragraph setting. When a paragraph is right to left, its lines start at the right side. The Align Left and Align Right buttons keep their meaning: Align Left always means the left side of the page, and Align Right the right side.

### Move text in from the margin

*Decrease Indent* and *Increase Indent* move the left side of the paragraph. They are in the top row. One press of Increase Indent moves it by half an inch (36 points). Decrease Indent moves it back. The shortcuts are Ctrl+M and Ctrl+Shift+M.

Use indents to set a block of text apart, such as a quotation. Do not use the Tab key or spaces at the start of each line for this. An indent applies to the whole paragraph, and it stays correct when the text wraps. Spaces do not.

Two more indent shortcuts do not have buttons:

- **Hanging Indent** (Ctrl+T) leaves the first line where it is and moves all the other lines in. Each press moves them further in.
- **Reduce Hanging Indent** (Ctrl+Shift+T) moves them back.

A hanging indent is common in lists of references and in glossaries, where the first word of each entry stands out at the left.

### Set the space between lines and paragraphs

*Line and Paragraph Spacing* is in the bottom row, after the two direction buttons. Its menu has two parts.

The first part is a list of numbers: 1, 1.15, 1.5, 2, 2.5 and 3. Each is a **line spacing**, the distance from one line to the next inside a paragraph, as a multiple of the size of the text. A new document uses 1.15. The value 1 is single spacing, and 2 is double spacing.

The shortcuts for the three most used values are Ctrl+1 for single, Ctrl+5 for 1.5 lines and Ctrl+2 for double.

The second part has three commands:

- **Add Space Before Paragraph** adds 12 points of space above the paragraph. If the paragraph already has space before it, the same command takes it away, so it works as a switch. The shortcut is Ctrl+0.
- **Remove Space After Paragraph** sets the space below the paragraph to zero. A new document puts 8 points after each paragraph.
- **Line Spacing Options…** opens the Paragraph window, where you can set exact values.

Line spacing in the menu is always a multiple. The Paragraph window also offers two fixed choices: **At least**, where lines are never closer than a set number of points but can be larger if a big letter needs room, and **Exactly**, where every line has the same set height.

### Space with settings, not with empty lines

It is easy to make a gap between two paragraphs by pressing Enter an extra time. This leaves an empty paragraph there. It looks right at first. It causes trouble later, and settings are the better way.

A gap made with settings is a property of the paragraph: the space before it and the space after it, in points. A gap made with empty lines is a real, empty paragraph in the text. The differences matter:

- An empty paragraph has the height of a line of text, so the gap depends on the size of the text. Settings can be any number of points.
- To change the gap, you must add or delete empty paragraphs one by one. With settings, you change one number.
- A change in the style of a paragraph, such as a larger font, also makes the empty paragraphs larger.
- An empty paragraph can end up alone at the top of a page, or it can push a heading to a new page by itself.

The settings in WordCraft are simple. Open the Paragraph window and set **Spacing before** and **Spacing after**. A paragraph in a new document already has 8 points after it, so ordinary paragraphs are separated without any extra work.

The same applies to lines made with the space bar, and to an indent made with spaces or the Tab key at the start of a paragraph. Use the indent settings instead.

To see what is in your document, press the paragraph mark button, which is described below. Every empty paragraph shows as a lone ¶ on its own line. These are the ones to replace with settings.

The Paragraph Tools menu can clean up a document that already has such empty lines. It is covered a little later.

### See the hidden marks

*Show/Hide ¶* is the button with a paragraph mark in the top row. When it is on, WordCraft shows marks that are normally invisible, such as the paragraph mark at the end of each paragraph. The shortcut is Ctrl+Shift+8, or Ctrl+8.

Leave the marks on while you format. They tell you if a gap is a setting or an empty paragraph, and if two words are separated by one space or by two.

### Sort lines

*Sort* puts the selected paragraphs in alphabetical order, from A to Z. Select two or more paragraphs and press the button. With a list of two paragraphs that begin with *Lanterns* and *Boats*, the result puts *Boats* first.

It sorts whole paragraphs by their text, so it works well on a plain list with one item per line. After a sort, use Undo if you did not want the new order.

### Shade and frame paragraphs

*Shading* and *Borders* are the last two buttons in the bottom row. Both are for the background and the edges of a paragraph.

**Shading** fills the background with a color. It works like Font Color: click the left part to use the last color, or the arrow to pick from the palette, with **No Color** to remove the fill. What gets colored depends on your selection:

- If you select some text inside one paragraph, only that text is shaded. This is much like a highlight.
- If you select whole paragraphs, or only put the caret in one, the shading fills the paragraph.

**Borders** draws lines around the paragraph. The left part applies a bottom border. The arrow opens a list: **Bottom Border**, **Top Border**, **Left Border**, **Right Border**, **No Border**, **All Borders**, **Outside Borders** and **Inside Borders**. Below the list there are two more rows:

- **Horizontal Line** inserts a line below the paragraph where the caret is.
- **Borders and Shading…** opens a window with three tabs: **Borders**, **Page Border** and **Shading**. In the Borders tab you choose a **Setting** (None, Box, Shadow, 3-D or Custom), the **Style**, **Color** and **Width** of the line, and which sides get it. Use **Apply to** to say whether the border goes around the paragraph or around the text.

### The Paragraph window

The *Paragraph* window gathers the paragraph settings in one place, with exact numbers. It is the place to set what has no button, such as spacing in points.

To open it, press the dialog launcher of the Paragraph group, or choose **Line Spacing Options…** in the Line and Paragraph Spacing menu.

![The Paragraph window](missing/paragraph-dialog.png "The Paragraph window on its Indents and Spacing tab, with a paragraph selected, showing the alignment, indentation, spacing and line spacing boxes and the Preview")

The window has three tabs. If more than one paragraph is selected and they differ in a setting, that box starts empty. A box that you do not touch leaves each paragraph as it was.

**Indents and Spacing** is the first tab.

- **Alignment** has Left, Center, Right and Justify. A paragraph that is already Distributed also shows that choice.
- **Direction:** has Left-to-right and Right-to-left.
- **Indentation** has two boxes: **Before text** for the left indent and **After text** for the right indent. They are the sides as you see them on the page, so a right-to-left paragraph still has its left indent on the left.
- **Special** has three choices: **None**, **First line** and **Hanging**. The **By** box next to it sets how far. A first-line indent moves only the first line in, as in a printed book. A hanging indent moves all the other lines in. The first time you pick a kind, the distance starts at half an inch.
- **Mirror indents** swaps the labels of the two sides to **Inside** and **Outside**. It is for pages that will be printed on both sides, where the inner margin faces the binding.
- **Spacing** holds **Spacing before** and **Spacing after**, in points, and **Line spacing**, with the choices Single, 1.5 lines, Double, Multiple, At least and Exactly. The **At** box holds the value that goes with the choice.
- **Don't add space between paragraphs of the same style** removes the space between paragraphs that have the same style, such as the lines of a list of short items. Space between different styles stays.
- **Preview** shows a sample paragraph with your settings.

The **Tabs…** button at the bottom applies your changes and opens a separate window where you set tab stops: positions that the Tab key jumps to.

**Line and Page Breaks** is the second tab. It controls where a paragraph may be split between pages. Each of these is a check box.

- **Widow/Orphan control** avoids a single line of a paragraph alone at the top or at the bottom of a page. It is on in a new document.
- **Keep with next** keeps the paragraph on the same page as the one that follows. Use it for a heading, so it is never left alone at the bottom of a page.
- **Keep lines together** keeps all the lines of the paragraph on one page.
- **Page break before** starts the paragraph on a new page.
- **Suppress line numbers** and **Don't hyphenate** are listed under **Formatting exceptions**. The first leaves the paragraph out of line numbering. The second stops the paragraph from being hyphenated.

Keep with next, Keep lines together and Page break before are also commands of their own. They have no ribbon button, and the window is the place to set them.

**Asian Typography** is the third tab. Its options are for Chinese, Japanese and Korean text, such as the rules for how lines may break and how punctuation may hang past the margin.

Press **OK** to apply every change you made as one step, which one Undo reverses. If the settings can't be applied, the window stays open and tells you why.

**Set As Default** is a button at the bottom of the window. It does not change the selected paragraphs. It makes the settings in the window the default paragraph formatting of the document, so every paragraph that does not set its own spacing, alignment or indents uses them.

### Clean up empty lines and spaces

The *Paragraph Tools* button sits in a small group of its own, to the right of the Paragraph group. Its job is to fix the problems this topic describes. Its menu works on the selected paragraphs, with three rows that work on the whole document.

| Command | What it does |
| --- | --- |
| Split Lines into Paragraphs | Turns every manual line break (Shift+Enter) into a paragraph break. |
| Add Blank Paragraphs Between | Inserts one empty paragraph between the selected paragraphs. |
| Separate Paragraphs | The same, and also one after the last selected paragraph. |
| Delete Blank Paragraphs | Removes the empty paragraphs. |
| Remove Leading Spaces | Removes the spaces at the start of each paragraph. |
| Remove Extra Spaces | Reduces each run of spaces to one space. |
| Indent Leading Spaces | Replaces the spaces at the start of each paragraph with a first-line indent. Each space becomes 1 inch (72 points). |
| Indents to Leading Spaces | Replaces the indents of each paragraph with spaces, one space for each inch of indent. |
| Join Lines | Deletes the manual line breaks, so the lines join in one paragraph. |

The last three rows of the menu are **Delete Blank Paragraphs in the Whole Document**, **Remove Leading Spaces in the Whole Document** and **Remove Extra Spaces in the Whole Document**. They work on the whole document, with or without a selection.

Some of these have limits. Remove Extra Spaces leaves the spaces at the start of a paragraph alone, so use Remove Leading Spaces for those. Join Lines removes the break and adds no space, so if the lines ended without a space, the last word of one line and the first word of the next join in one word. Add a space by hand where needed.

A good way to repair a document that uses empty lines for spacing is to run **Delete Blank Paragraphs in the Whole Document**, and then set **Spacing after** in the Paragraph window to the gap you want.

### Reset the paragraph

*Reset Paragraph Formatting* sets the selected paragraph back to the plain settings of its style: no direct alignment, no indents, no changed spacing. It does not touch the letters. The shortcut is Ctrl+Q. It has no button.

It is the paragraph counterpart of Reset Character Formatting. Use it when a paragraph has been adjusted by hand in so many ways that it is easier to start again.

### Move paragraphs and change their level

These keyboard shortcuts move paragraphs, or change their level, without cutting and pasting:

- Alt+Shift+Up moves the paragraph up, above the one before it.
- Alt+Shift+Down moves it down.
- Alt+Shift+Left (**Promote**) and Alt+Shift+Right (**Demote**) change the heading level of the paragraph. Promote turns a Heading 2 into a Heading 1, and Demote does the opposite.

They have no buttons on the ribbon. Moving a paragraph up or down is a quick way to reorder the items of a list without any copying.

## Lists

A list turns a run of paragraphs into clear points or steps. The three list buttons sit on the top row of **Home** > **Paragraph**: **Bullets**, **Numbering** and **Multilevel List**.

Each button has two parts. Pressing the button itself turns that kind of list on or off for the selected paragraphs. Pressing the small arrow beside it opens a menu of styles and list tools.

![A multilevel list on the page with the Multilevel List menu open](missing/home-lists.png "The document page showing a three-level list in the light theme, with the Multilevel List menu open under Home > Paragraph")

### Bulleted lists

*Bullets* puts a symbol in front of each selected paragraph, with a hanging indent so wrapped lines line up under the text.

1. Select the paragraphs, or click on one paragraph.
2. Go to **Home** > **Paragraph** and press **Bullets**.

The shortcut is Ctrl+Shift+L. Pressing it again turns the bullets off.

To choose a different mark, open the arrow beside **Bullets**. The **Bullet Library** shows seven marks: a solid dot, an open circle, a square, a diamond, an arrowhead, a check mark and a dash. Choose **None** to remove bullets.

The menu also has **Change List Level**, with **Level 1** through **Level 9** to indent or outdent an item in a list. **Define New Bullet…** opens the **Define New Bullet** window, where you can pick any character with **Symbol…**, change its font, size and color with **Font…**, choose **Left**, **Center** or **Right** under **Alignment:**, and check the **Preview** before pressing **OK**.

### Numbered lists

*Numbering* puts numbers or letters in order in front of each paragraph. When you add or remove an item, WordCraft updates the numbers that follow.

1. Select the paragraphs, or click where the list starts.
2. Go to **Home** > **Paragraph** and press **Numbering**.

Open the arrow beside **Numbering** to pick a style: `1. 2. 3.`, `1) 2) 3)`, `I. II. III.`, `A. B. C.`, `a) b) c)`, `a. b. c.` or `i. ii. iii.`. Choose **None** to turn numbering off.

To start a new numbered sequence at 1 instead of continuing from an earlier list, open the **Numbering** menu and choose **Restart at 1**.

Tip: You can also start a list by typing an asterisk or `1.` followed by a space at the start of a blank line, or press Tab at the start of a list item to move it to the next level.

### Multilevel lists

*Multilevel List* builds a list with levels inside levels, such as `1.`, `1.1.` and `1.1.1.`.

1. Select the paragraphs, or click on the first item.
2. Go to **Home** > **Paragraph** and open the arrow beside **Multilevel List**.
3. Pick one of the two plain list patterns (`1. 1.1. 1.1.1.` or `I. A. 1. a.`), or one of the four heading-linked presets (`1 Heading 1 / 1.1 Heading 2 / 1.1.1 Heading 3`, `Article I. Heading 1 / Section 1.01 Heading 2 / (a) Heading 3`, `I. Heading 1 / A. Heading 2 / 1. Heading 3`, or `Chapter 1 Heading 1`).

The heading-linked presets attach each level to a heading style, so every **Heading 1**, **Heading 2** and **Heading 3** in the document gets its number automatically.

To move an item to another level, open the **Multilevel List** menu and choose **Change to Level 1** through **Change to Level 9**. To build your own numbering scheme, choose **Define New Multilevel List…**: pick a level under **Click level to modify:**, set its **Number format** (text, style, starting number, linked style, font and **Legal style numbering**) and its **Position** (**Number alignment:**, **Aligned at:**, **Text indent at:** and **Follow number with:**), and check all nine levels in the **Preview**.

## Styles

A style is a named bundle of formatting. Instead of setting font, size, bold and spacing by hand on every heading, you apply one style, and every paragraph with that style stays consistent.

![The Styles gallery on the Home tab and the Styles pane open beside the page](missing/home-styles.png "The WordCraft window in the light theme with Home > Styles visible and the Styles pane docked on the right")

### Apply a style from the gallery

The **Styles** gallery in **Home** > **Styles** shows tiles for the main styles, with a preview of how each one looks.

1. Click in a paragraph, or select several paragraphs.
2. Go to **Home** > **Styles** and click a style tile, such as **Normal**, **Heading 1**, **Heading 2** or **Heading 3**.

Four common styles have keyboard shortcuts:

| Style | Shortcut |
| --- | --- |
| Normal | Ctrl+Shift+N |
| Heading 1 | Ctrl+Alt+1 |
| Heading 2 | Ctrl+Alt+2 |
| Heading 3 | Ctrl+Alt+3 |

Right-click any tile in the gallery to see two quick actions: **Update to Match Selection** changes that style to look like the selected text, and **Modify…** opens the **Modify Style** window for it.

### The Styles pane

*Styles Pane* lists all visible paragraph and character styles in one place.

1. Go to **Home** > **Styles** and press the dialog launcher in the corner of the group, or press the More button at the end of the gallery.

The shortcut is Ctrl+Alt+Shift+S.

At the top, the pane shows **Current style:** and three buttons: **New Style…**, **Update to Match** and **Clear**. Below them sit **Manage Styles…** and the **Style Inspector** toggle. Each row in the list shows `¶` for a paragraph style or `a` for a character style. Click a row to apply that style, or right-click a row for **Modify…**, **Update to Match Selection** and **Delete** (built-in styles cannot be deleted).

### Create and modify styles

*New Style* and *Modify Style* let you build your own styles or change an existing one.

1. Open the **Styles** pane.
2. Press **New Style…** to create a style from a name and a base style, or right-click a style and choose **Modify…**.
3. In **Modify Style**, edit **Name:**, **Font:**, **Size:**, **Color:**, **Space before/after:**, **Bold** or **Italic**.
4. Check **New documents based on this template** if you want the change saved for future documents too, then press **OK**.

When you modify a style, every paragraph in the document that uses it updates at once.

### Manage styles

*Manage Styles* shows every style in the document, including hidden ones and table styles.

1. Open the **Styles** pane and press **Manage Styles…**.
2. Choose **As Recommended** or **Alphabetical** under **Sort order:**.
3. Click a style to see its preview and description.

From here you can check **Show in the Styles gallery** or **Hide from style lists**, or press **Modify…**, **New Style…** or **Delete** (for custom styles). Table styles cannot be modified here; edit them from **Table Design**.

### Inspect formatting with Style Inspector

*Style Inspector* shows where the formatting at the caret comes from: the style or direct formatting on top of it.

1. Open the **Styles** pane and press **Style Inspector**, or press Shift+F1.

The pane splits into **Paragraph** and **Characters**. Each section shows the applied **Style** and any **Direct formatting**, with a clear button beside each row (**Reset to Normal**, **Clear Paragraph Formatting**, **Clear Character Style** and **Clear Character Formatting**). **Clear All** strips all direct formatting and resets the selection, and **Styles Pane** switches back to the style list.

## Find and replace

The **Editing** group at the right end of **Home** holds tools to search for text, replace it, jump to a place in the document and select text.

![The Find and Replace window on the Replace tab with Search Options open](missing/home-find-replace.png "The Find and Replace window in the light theme on the Replace tab, with Search Options expanded")

### Find text in the Navigation pane

*Find* opens the **Navigation** pane so you can search the document as you type.

1. Go to **Home** > **Editing** and press **Find**, or press Ctrl+F.
2. Type the word or phrase in **Search document**.

If you already selected text on one line before pressing Ctrl+F, WordCraft puts that text in the box and searches right away.

The pane switches to the **Results** tab, shows the number of matches and highlights each hit in context. Click any result to jump to it in the document. You can also switch to **Headings** to browse the document outline or **Pages** to jump by page thumbnail.

### Advanced Find and search options

*Advanced Find* opens the **Find and Replace** window on the **Find** tab for step-by-step searching and pattern matching.

1. Go to **Home** > **Editing**, open the **Find** menu and choose **Advanced Find…**.
2. Type what you want in **Find what:** and press **Find Next** (or press Enter).
3. Press **Highlight All** to mark every match in the document, or **Clear Highlighting** to remove the marks.

Press **Search Options** to show more controls: **Match case**, **Whole words**, **Use wildcards**, **Match prefix**, **Match suffix**, **Ignore punctuation characters**, **Ignore white-space characters** and **Regular expressions**. **Special** inserts codes such as `^p` for a paragraph mark or `^t` for a tab character into the active box.

Note: Turning on **Use wildcards** disables **Match case**, **Whole words** and the prefix, suffix and ignore options.

### Replace text

*Replace* swaps one piece of text for another, one match at a time or all at once.

1. Go to **Home** > **Editing** and press **Replace**, or press Ctrl+H.
2. Type the search text in **Find what:** and the new text in **Replace with:**.
3. Press **Find Next** to jump to the first match, then **Replace** to change that match and move to the next, or **Replace All** to change every match in the document.

When **Replace All** finishes, the status line at the bottom of the window tells you how many replacements it made. You can also use **Search Options** and **Special** here.

Tip: Test with **Find Next** and **Replace** once before pressing **Replace All**, especially when using wildcards or regular expressions.

### Go to a page or bookmark

*Go To* jumps straight to a page number or a named bookmark.

1. Go to **Home** > **Editing**, open the **Find** menu and choose **Go To…**, or press Ctrl+Alt+G or F5.
2. Under **Go to what:**, choose **Page** or **Bookmark**.
3. For a page, type a page number, or type `+2` or `-1` to move forward or back from the current page, then press **Go To**. If the box is empty, **Next** and **Previous** step one page at a time. For a bookmark, pick its name from the list and press **Go To**.

### Select text

The **Select** menu in **Home** > **Editing** selects whole parts of the document in one click:

- **Select All** selects the entire document. The shortcut is Ctrl+A.
- **Select Paragraph** selects the paragraph where the caret is.
- **Select Sentence** selects the sentence where the caret is.
