# Page layout

The **Layout** tab controls the shape of the page and the way text sits on it. Some of its tools work on the whole page: size, margins, columns and breaks. Others work on paragraphs or on pictures and shapes.

The tab has three groups, from left to right: **Page Setup**, **Paragraph** and **Arrange**. This chapter follows them in that order. It also covers the Page Setup dialog, which gathers the page settings in one window.

One idea runs through the whole chapter: most page settings do not belong to the document. They belong to a **section**. Read the part about sections in "Columns and breaks" before you change the page in the middle of a long document.

> **Note:** In the shortcuts of this chapter, `Ctrl` is the Command key on macOS.

## Margins, orientation and size

A page has a size, a direction and four margins. You find the three tools for them side by side in **Layout** > **Page Setup**. They change the section that holds the cursor. In a document with no section breaks, that is the whole document.

![The Layout tab, with the Page Setup, Paragraph and Arrange groups](figures/layout-tab.png "The WordCraft 0.21.0 window in the light theme with the Layout tab open: the Page Setup group (Text Direction, Margins, Orientation, Size, Columns, Breaks, Line Numbers, Hyphenation, Fit One Page), the Paragraph group and the Arrange group")

### Set the white space around the text

The *Margins* button is in **Layout** > **Page Setup**. A margin is the empty strip between the edge of the paper and the text. Click the button to open a menu of presets. The preset in use is marked.

1. Put the cursor in the section you want to change.
1. Click **Layout** > **Page Setup** > **Margins**.
1. Choose a preset.

The presets are:

| Preset | Top and bottom | Left and right |
| --- | --- | --- |
| Normal | 1 in (2.54 cm) | 1 in (2.54 cm) |
| Narrow | 0.5 in (1.27 cm) | 0.5 in (1.27 cm) |
| Moderate | 1 in | 0.75 in (1.91 cm) |
| Wide | 1 in | 2 in (5.08 cm) |
| Mirrored | 1 in | Inside 1.25 in (3.18 cm), outside 1 in |
| Office 2003 Default | 1 in | 1.25 in |

The menu shows the sizes of Normal and Narrow in the measurement unit you chose in the options, for example inches or centimeters.

**Mirrored** is for pages that are printed on both sides and bound like a book. The left and right margins swap on every second page, so the wider margin is always on the side of the binding. Choosing it also turns on the *Mirror margins* setting, which you can see in the Page Setup dialog, and choosing any other preset turns it back off.

For other values, choose **Custom Margins…** at the end of the menu. It opens the Page Setup dialog, described below.

A margin can leave no room for text. WordCraft refuses a margin that does that. In the dialog you see a message and nothing changes.

> **Tip:** The ruler above the page also shows the margins. Turn it on with **View** > **Show** > **Ruler**.

### Turn the page

*Orientation* is in **Layout** > **Page Setup**. It has two choices: **Portrait**, where the page is taller than it is wide, and **Landscape**, where it is wider than it is tall. The current choice is marked.

When you turn a page, the margins turn with it. The old left margin becomes the top margin, for example. The size of the paper stays the same. Only its direction changes.

Orientation also belongs to the section. To make one page landscape in a portrait document, you need section breaks. The exercise in "Columns and breaks" shows how.

### Choose the paper

*Size* is in **Layout** > **Page Setup**. The menu lists these paper sizes, each with its width and height:

- Letter
- Legal
- Executive
- A3
- A4
- A5
- B4 (JIS)
- B5 (JIS)
- Tabloid
- Statement
- Envelope #10
- Envelope DL

The size that matches the section is marked, in either orientation. Choose one to apply it. The section keeps its direction: a landscape section stays landscape and takes the new paper turned on its side.

For any other paper, choose **More Paper Sizes…** at the end of the menu. It opens the Page Setup dialog, where you can type a width and a height. Each side must be between 0.1 in and 22 in (2.54 mm to 55.88 cm).

### The Page Setup dialog

The *Page Setup* dialog gathers the page settings in one place. There are three ways to open it:

- Click the small arrow at the corner of the **Page Setup** group.
- Choose **Custom Margins…** from the Margins menu.
- Choose **More Paper Sizes…** from the Size menu.

It works on the section that holds the cursor. Its sections are:

- **Margins:** **Top**, **Bottom**, **Left**, **Right** and **Gutter**. The gutter is extra space added to the margin on the binding side. When the margins are mirrored, **Left** and **Right** read **Inside** and **Outside**. If the margins leave no room on the page, a message says so under them.
- **Orientation:** **Portrait** or **Landscape**.
- **Pages:** the **Mirror margins** check box, and under **Paper** the **Paper size** list, with **Custom size** at the end, and **Width** and **Height**.
- **Document Grid:** **No grid**, **Lines only**, **Lines and characters** or **Text snaps to characters**, with **Characters per line** and **Lines per page**. Most readers can leave the grid alone. This section also holds **Section direction**, with **Left-to-right** and **Right-to-left**, and **Vertical alignment**.
- **Headers and footers:** **Different Odd & Even Pages** and **Different First Page**. They are the same as the check boxes in **Header & Footer** > **Options**.

Vertical alignment sets where the text sits on each page: **Top**, **Center**, **Justified** or **Bottom**. With **Justified**, the spare room of each page is shared among its paragraphs and tables.

When you click **OK**, WordCraft applies only what you changed, as one step. One press of `Ctrl+Z` undoes all of it. If the settings cannot work together, for example margins that do not fit the new paper, the dialog stays open with a message and nothing is applied.

### Turn the text sideways

*Text Direction* is the first button of **Layout** > **Page Setup**. It turns the text of the part where the cursor is. In a table cell it turns the selected cells. In a text box it turns the box. Everywhere else it turns the section.

The menu has three choices: **Horizontal**, **Rotate all text 90°** and **Rotate all text 270°**. The current one is marked.

### Make a document fit on one page

When a document runs just a few lines over a page, *Fit One Page* can pull it back. It is the last button of **Layout** > **Page Setup**.

Click it once. WordCraft tries small changes, from the gentlest to the strongest. It first makes the space between paragraphs a little smaller. Then it also makes the fonts smaller, by up to 2 points. It stops at the first change that removes a page. It never makes the text smaller than 8.5 points.

If no safe change is enough, WordCraft tells you and leaves the document as it was. It also says so when the document already fits on one page. The button does not work while Track Changes is recording formatting changes, because the changes it makes cannot be recorded as tracked changes.

> **Tip:** Fit One Page changes fonts and spacing for real. If you do not like the result, press `Ctrl+Z`.

## Columns and breaks

This topic starts with sections, because every tool in it depends on them.

### What a section is

A **section** is a part of a document that has its own page setup. The page setup is the paper size, the orientation, the margins, the number of columns, the line numbers, and the headers and footers.

A new document has one section. All its pages share one setup. That is why, when you click **Landscape**, every page turns.

A **section break** ends one section and starts the next. After the break, the new section can have a different setup. You can mix portrait and landscape pages, change from one column to two, or restart line numbers.

You need a section break when two parts of the same document must differ in:

- orientation or paper size, for example one landscape page for a wide table;
- margins;
- the number of columns;
- line numbering;
- headers and footers.

You do not need a section break for a new page alone. A page break is enough for that. The next feature explains the difference.

A section break also says how the new section starts. This is the break **type**, and you choose it when you insert the break.

### Start a new page, column or line

*Breaks* is in **Layout** > **Page Setup**. Its menu has two lists.

Under **Page Breaks**:

- **Page** ends the page. The text after the cursor goes to the top of the next page. The shortcut is `Ctrl+Enter`.
- **Column** ends the column. The text goes to the top of the next column. In a document with one column, it acts like a page break. The shortcut is `Ctrl+Shift+Enter`.
- **Text Wrapping** ends the line and keeps the paragraph. It is the same as `Shift+Enter`.

Under **Section Breaks**:

- **Next Page** starts the new section on a new page.
- **Continuous** starts the new section on the same page.
- **Even Page** starts the new section on the next even-numbered page.
- **Odd Page** starts the new section on the next odd-numbered page.

If the new section must start on an odd page and the next page is even, WordCraft leaves one page empty. For example, one page of text followed by an odd-page break and one more paragraph gives three pages. The middle page is empty.

A section break is saved with one paragraph. When you insert one, WordCraft adds an empty paragraph at the cursor. The break lives in that paragraph. If you delete the break, the two parts join. The text before the break then takes the page setup of the section that follows.

> **Tip:** Page breaks and section breaks look alike, but they do different jobs. A page break only moves text to the next page. Everything stays in the same section, so the page setup does not change.

### Put one landscape page in a portrait document

This exercise uses the three-section method. The goal: page 1 and page 3 are portrait, and page 2 is landscape.

Start with a document that has three paragraphs. The first is the introduction, the second is the wide content and the third is the conclusion.

1. Put the cursor at the start of the second paragraph.
1. Click **Layout** > **Page Setup** > **Breaks** > **Next Page**. The second paragraph moves to a new page.
1. Put the cursor at the start of the third paragraph.
1. Click **Layout** > **Page Setup** > **Breaks** > **Next Page** again. The conclusion moves to page 3.
1. Put the cursor in the second paragraph, the one on page 2.
1. Click **Layout** > **Page Setup** > **Orientation** > **Landscape**.

Only page 2 turns. Pages 1 and 3 stay portrait, because the orientation is set for the section that holds the cursor. The document has three pages.

Only page 2 is wider than it is tall now. If you add more paragraphs to the middle section, they stay landscape. Text typed after the last break stays portrait.

> **Note:** In this exercise each break leaves an empty paragraph behind. It sits at the end of the section it closes. It is the paragraph that holds the break.

To go back, put the cursor in the landscape section and click **Portrait**. The three sections remain, but they now look the same. To join them again, delete the two breaks.

### Set the number of columns

*Columns* is in **Layout** > **Page Setup**. It splits the text into newspaper columns. The text fills the first column to the bottom of the page and continues at the top of the next one.

The menu has five presets:

- **One**, **Two** and **Three** make equal columns.
- **Left** makes two columns, with a narrow one on the left and a wide one on the right.
- **Right** makes two columns, with a wide one on the left and a narrow one on the right.

The preset in use is marked. For more control, choose **More Columns…**. The Columns dialog has these settings:

- **Presets**, the same five choices as the menu.
- **Number:** the number of columns, from 1 to 12.
- **Width and spacing:** a row for each column, **Col 1:**, **Col 2:** and so on, with **Width:** and **Spacing:**. The spacing is the gap after the column.
- **Equal column width.** Clear it to give each column its own width.
- **Line between.** It draws a thin vertical line in each gap.
- **Preview**, a small picture of the result.
- **Apply to:** the part of the document that changes. The choices are **Whole document**, **This section**, **This point forward** and **Selected text**.

The part that changes depends on what you do.

1. To make a whole section two columns, put the cursor in it and click **Columns** > **Two**.
1. To make only a few paragraphs two columns, select them first, then click **Columns** > **Two**. WordCraft adds section breaks before and after the selection. The rest of the document keeps its setup.
1. For the other choices, use **More Columns…** and pick the part in **Apply to:**.

Here is what the second case does. Take four paragraphs and select the middle two. After **Columns** > **Two**, the document has three sections. The first and the last have one column. The middle one has two columns, and it starts on the same page as the text before it, because it begins with a continuous section break.

If you select no text, the change goes to the whole section.

> **Tip:** Columns work best on a few lines of text, not on a heading. Keep a title in a one-column section, and put the body in a two-column one.

### Move text to the next column

A column break pushes the text after the cursor to the top of the next column. Use it when a column ends in a bad place. The button is **Layout** > **Page Setup** > **Breaks** > **Column**. The shortcut is `Ctrl+Shift+Enter`.

In a section with one column, a column break sends the text to the next page. This makes a column break work as a page break there.

### Other section settings

Two more settings belong to the section. You set them in the Page Setup dialog:

- **Section direction:** choose **Right-to-left** to make the columns of the section run from right to left. Use it for languages that are written that way.
- **Vertical alignment** puts the text of the pages at the top, in the center, at the bottom, or spread over the page.

## Line numbers and hyphenation

These two tools change how lines look and break. Both are in **Layout** > **Page Setup**, in the small buttons next to Columns.

### Number the lines

Line numbers are small numbers in the left margin, one for each line. They help people point to a place in a text, for example "see line 14". *Line Numbers* adds them.

1. Put the cursor in the section you want to number.
1. Click **Layout** > **Page Setup** > **Line Numbers**.
1. Choose one of the four options.

The options are:

- **None** removes the numbers.
- **Continuous** counts from the start of the document without stopping.
- **Restart Each Page** starts again at 1 on every page.
- **Restart Each Section** starts again at 1 in every section.

Line numbers belong to the section, like the margins. To number only part of a document, put that part in its own section.

For more control, choose **Line Numbering Options…**. It opens the Line Numbers dialog, which has these settings:

- **Add line numbering** turns the feature on or off.
- **Start at:** the first number. It can be from 1 to 32767.
- **Auto** lets WordCraft choose the distance between the numbers and the text. Clear it to type your own distance in **From text:**.
- **Count by:** shows a number only on every nth line, from 1 to 100. With 5, you see 5, 10, 15 and so on. The other lines are still counted.
- **Numbering:** **Restart Each Page**, **Restart Each Section** or **Continuous**.

With **Continuous** and no other changes, the numbers start at 1 and count by 1. Two paragraphs show "1" and "2" in the margin. With **Count by:** set to 2, six lines show only 2, 4 and 6.

To leave one paragraph out, select it and use **Suppress line numbers** in the Paragraph dialog, under Formatting exceptions. The Paragraph dialog is the subject of chapter 4.

### Break long words with hyphens

*Hyphenation* lets WordCraft split a long word at the end of a line with a hyphen. The right edge of a paragraph then has fewer large gaps. It is most useful in narrow columns and in justified text.

The button is **Layout** > **Page Setup** > **Hyphenation**. The menu has these items:

- **Automatic** turns on hyphenation for the whole document. WordCraft places the hyphens for you.
- **None** turns it off. A new document starts with it off.
- **Manual…** goes through the document and suggests a place for each hyphen. You decide.
- **Hyphenation Options…** opens the options dialog.

Hyphenation is a setting of the document, not of the section. The menu marks the current choice.

For example, with Automatic on, a long paragraph breaks "Documentation" as "Docu-" and "mentation", and "administration" as "ad-" and "ministration". With it off, those words move whole to the next line.

The Hyphenation dialog has these settings:

- **Automatically hyphenate document** is the same as Automatic.
- **Hyphenate words in CAPS.** Clear it to keep words in capital letters whole.
- **Hyphenation zone:** the space at the end of a line where a word may be hyphenated. A wider zone means fewer hyphens.
- **Limit consecutive hyphens to:** the largest number of lines in a row that may end with a hyphen, from 1 to 99, or **No limit**.
- The **Manual…** button, the same as the menu item.

The Manual Hyphenation dialog starts at the cursor and looks for the next word at the end of a line that could be hyphenated. It shows that word cut into pieces, with **Hyphenate at:** and one choice for each place where the word may be split. The suggested place is chosen. Click **Yes** to put an optional hyphen at the chosen place, or **No** to leave the word alone. Either way, the dialog goes on to the next word. When no word is left, it says "Manual hyphenation is complete."

Two characters help when you want control over one word. **Insert** > **Symbols** has **Optional Hyphen**, with `Ctrl+-`. It marks a place where a word may be split, and the hyphen shows only when the word breaks there. **Nonbreaking Hyphen**, with `Ctrl+Shift+-`, is a hyphen that never lets the line break after it.

To keep one paragraph from being hyphenated, select it and tick **Don't hyphenate** in the Paragraph dialog.

> **Note:** Hyphenation depends on the language of the text. Language packs add hyphenation for more languages. English text hyphenates with no extra setup.

## Indents and spacing

The **Paragraph** group of the Layout tab has four number boxes, in two pairs. They are a quick way to set the indent and the space around a paragraph. For the full set of paragraph tools, such as alignment and line spacing, see the Paragraph dialog in chapter 4.

The group shows the values of the paragraph that holds the cursor. If you select several paragraphs, the change applies to all of them.

### Indent from the left and right

An **indent** moves the edge of a paragraph away from the margin. Under **Indent** there are two boxes:

- **Left:** moves the left edge of the paragraph to the right.
- **Right:** moves the right edge of the paragraph to the left.

1. Click in the paragraph, or select several.
1. Click **Layout** > **Paragraph** > **Indent** > **Left:** or **Right:**.
1. Type a value and press `Enter`.

The values use your measurement unit and show two decimals. They can go from -11 in to 22 in. A negative value pulls the paragraph into the margin.

Use a left indent for a quotation or for a block of text that must stand apart. Add a right indent to set the block in from both sides.

For example, a left indent of 36 points on three selected paragraphs, then a right indent of 72 points with the cursor in the first one, gives all three a left indent of 36 and the first one a right indent of 72.

The Layout tab has no box for the first line or for a hanging indent. Use the Paragraph dialog or the ruler for those.

### Add space before and after

Under **Spacing** there are two more boxes:

- **Before:** is the space above the paragraph.
- **After:** is the space below it.

The values are in points. The range is 0 to 1584 points. Type a value and press `Enter`. Setting **After:** to 0 on a selection of paragraphs removes the space below all of them.

> **Tip:** To change the space for the whole document, change the paragraph style instead of every paragraph.

> **Note:** The small arrow at the corner of the Paragraph group opens the Paragraph dialog. It has more choices than the four boxes. The dialog is described in chapter 4.

## Arrange objects

The **Arrange** group works on pictures, shapes and text boxes. Click an object first. Most buttons are off until something is selected.

An object can sit **in line** with the text, as if it were a big letter. Or it can **float**, which means it has its own place on the page and the text moves around it. The group also sets the order in which objects overlap.

![The Arrange group of the Layout tab with a shape selected](figures/arrange-group.png "The Layout tab with a rectangle selected in the document and the Arrange group active: Position, Wrap Text, Bring Forward, Send Backward, Selection Pane, Align, Group and Rotate")

### Place an object on the page

*Position* is the first button of **Layout** > **Arrange**. It sets the selected object free from the text and puts it in the middle of the text area, horizontally and vertically. The wrapping becomes **Square**. If the object was in line with the text, it now floats.

Use it as a first step. Then drag the object where you want it, or use **Align** below. Without **Alt**, a dragged object snaps to the edges and the center of the page, to the margins and to other objects. Hold `Alt` while you drag to move it freely.

### Wrap text around an object

*Wrap Text* is in **Layout** > **Arrange**. It decides how the text flows around the selected object. The menu has seven styles. The current one is marked.

- **In Line with Text.** The object sits in the text like a character.
- **Square.** The text goes around the object in a box.
- **Tight.** The text follows the shape of the object.
- **Through.** The text fills the open parts of the object.
- **Top and Bottom.** The text stops above the object and starts again below it.
- **Behind Text.** The object sits under the text. The text does not move.
- **In Front of Text.** The object sits over the text. The text does not move.

For Square, Tight and Through, the submenu **Wrap Text Sides** says on which side the text flows: **Both Sides**, **Left Only**, **Right Only** or **Largest Only**. Largest Only uses the wider side, line by line.

The right-click menu of a floating object has two more choices, **Move with Text** and **Fix Position on Page**:

- **Move with Text.** The object keeps its place relative to its paragraph. If the paragraph moves down, the object moves down with it.
- **Fix Position on Page.** The object stays where it is on the page.

### Stack objects

*Bring Forward* and *Send Backward* change which object lies on top when two overlap. They are the first two small buttons next to Wrap Text. Select an object and click one of them to move it up or down one step.

Objects in front of the text and objects behind it are in different layers. **Send Backward** on an object that is in front of the text changes its wrapping to **Behind Text**. It moves the object to the layer below the text.

The third small button, *Selection Pane*, lists all the objects of the document. Each entry has a name such as "Rectangle 1" or "Ellipse 2", the kind of object and its size. Use it to find an object that is hidden behind another.

### Align, group and rotate

The last three buttons of the group show only their icons.

**Align** puts the selected object at the left, center or right of the text area. Its menu has **Align Left**, **Align Center** and **Align Right**. For example, **Align Center** puts a 100-point-wide rectangle in the middle of a 451-point text width.

**Group** joins several objects into one, so they move, turn and resize together. The button changes: when a group is selected, it becomes **Ungroup**. Its menu has both choices.

1. Click the first object.
1. Hold `Shift` and click each other object.
1. Click **Layout** > **Arrange** > **Group**.

**Ungroup** gives you the separate objects again.

**Rotate** has four choices:

- **Rotate Right 90°** and **Rotate Left 90°** turn the object a quarter turn. The turn adds to the angle the object already has. An object at 30° that turns right 90° ends at 120°.
- **Flip Vertical** and **Flip Horizontal** mirror the object.

Rotating changes the angle and the mirroring of the object. A picture keeps all of its pixels.

For an exact angle, type it in the **Rotation** box in the **Size** group of the format tab that opens when you select a shape or picture. Values from -360 to 360 degrees are allowed.

> **Tip:** When you want several pictures to behave as one, group them and then set the wrap and the position once, for the group.
