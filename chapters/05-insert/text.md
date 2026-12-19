# Insert

Typing gives you words. Most documents need more than words: a cover, a table, a picture, a link, a page number. In WordCraft, the **Insert** tab holds everything that you add to a document and that is not ordinary text.

The tab has eight groups: **Pages**, **Tables**, **Illustrations**, **Links**, **Comments**, **Header & Footer**, **Text** and **Symbols**. This chapter follows them in that order. Each section says what a button does, where it is and how to use it.

This chapter is only about putting things *in*. When a table, picture, shape, equation or chart is already in the document, you change how it looks with the tabs that appear for it. Chapter 12 explains those. Tables of contents, notes and captions are in chapter 8.

![The Insert tab, with its eight groups from Pages to Symbols](missing/insert-tab.png "The WordCraft 0.21.0 window in the light theme with the Insert tab open, so that all eight groups are visible: Pages, Tables, Illustrations, Links, Comments, Header & Footer, Text and Symbols")

Two things are true for almost every button in this chapter. First, an insert goes where the caret is. If text is selected, some buttons replace it and some keep it. The sections say which. Second, every insert is one undo step, so **Ctrl+Z** takes it back at once.

A note about shortcuts. This book writes them for Windows and Linux. On macOS, use the Command key where the book gives a Windows/Linux Ctrl shortcut, unless a section names a macOS shortcut of its own.

## Pages

The **Pages** group has three buttons. They deal with whole pages: a cover at the start, an empty page in the middle and the point where one page ends and the next begins.

### Add a cover page

The *Cover Page* button puts a ready-made first page at the start of the document. Use it for a report, a proposal or any file that needs a title page.

You find it at **Insert** > **Pages** > **Cover Page**.

1. Click **Cover Page**. A menu opens with one design, called *Studio cover*.
2. Click the design.

The cover always goes at the very start of the document. It does not matter where the caret was. The page has a large title, a subtitle, your author name in bold and today's date. It ends with a page break, so your own text starts on the next page. The text is placeholder text: the title says "Document Title" and the subtitle says "Document subtitle". Click each line and type over it. The author line uses the author name that WordCraft keeps for you.

The caret ends at the top of the cover page. Move the caret yourself if you want to go back to your text.

> **Tip:** A cover page is made of ordinary paragraphs, not of a special object. To remove it, select everything from the top of the document to the page break and delete it.

Limits in this version: there is only one cover design. Choosing it twice adds a second cover. The empty lines that place the title are real empty paragraphs, so a very long title pushes the rest of the cover down.

![The Cover Page menu open over a new document](missing/insert-cover-page.png "The Insert tab with the Cover Page menu open and the Studio cover design under the pointer, over a document that has a few lines of text")

### Add a blank page

The *Blank Page* button gives you an empty page inside the document. It helps when you want a page for a drawing, a signature or a printed insert.

You find it at **Insert** > **Pages** > **Blank Page**.

1. Put the caret where you want the empty page to go.
2. Click **Blank Page**.

Everything before the caret stays where it was. One empty page follows. Everything that was after the caret moves to the page after it. If you check with the counter in the status bar, a document of one page becomes a document of three.

> **Note:** The blank page is made of two page breaks with an empty paragraph between them. If you want it gone, delete the page breaks.

### Start a new page

The *Page Break* button ends the current page at the caret and starts the next page there. Use it when a chapter, a form or an attachment must begin on a fresh page.

You find it at **Insert** > **Pages** > **Page Break**. The shortcut is **Ctrl+Enter**.

1. Put the caret where the new page must start. Text before the caret stays on the current page.
2. Click **Page Break**, or press **Ctrl+Enter**.

The text after the caret moves to the top of the next page. A page break is one character inside the paragraph. To remove it, put the caret after it and press **Backspace**, or before it and press **Delete**. If you do not see it, turn on the formatting marks first.

> **Tip:** Use a page break for a single case. If every chapter heading must start a page, set that in the heading style instead. Then you cannot forget one.

## Tables

A table puts information in rows and columns. The **Tables** group has one button, *Table*. Its menu offers four ways to make a table, and a submenu of samples.

This section is about making the table. To style it, add rows later, merge cells or sort it, use the **Table Design** and **Table Layout** tabs. They appear when the caret is in a table and are described in chapter 12.

### Insert a table from the grid

The fastest way is the size grid. It is in the menu of **Insert** > **Tables** > **Table**. The tooltip of the button says *Add a Table*.

1. Put the caret where the table must go.
2. Click **Table**. A menu opens, headed *Insert Table*, with a grid of squares.
3. Move the pointer over the grid. The squares you cover are highlighted, and the page shows a preview of a table of that size.
4. Click when the size is right.

The table has as many columns and rows as the squares you chose. It is as wide as the text area. All columns have the same width. The caret is in the first cell, and the keyboard goes to the page, so you can start typing at once. Press **Tab** to go to the next cell.

WordCraft always keeps a paragraph after a table, so you can type below it. If the caret was in the middle of a paragraph, the paragraph is split in two. The table goes between the two parts. If the caret was at the start of a paragraph, the table goes before that paragraph.

### Insert a table of an exact size

The grid is small. If you need more columns or rows, use the dialog. Open the same menu and click *Insert Table…*.

1. Click **Insert** > **Tables** > **Table** > **Insert Table…**.
2. In *Number of columns*, type the number of columns. The dialog starts with 5, and the limit is 63.
3. In *Number of rows*, type the number of rows. It starts with 2, and the limit is 1000.
4. Click **OK**.

The result is the same as with the grid, only larger. The table uses the plain grid style, with thin lines around every cell.

> **Tip:** Do not make a table just to place things side by side on the page. Tables are for data. For columns of text, use the layout tools.

### Draw a table

*Draw Table* lets you make a table with the pointer, as if you used a pen. It is good for tables whose cells are not all the same size.

You find it at **Insert** > **Tables** > **Table** > **Draw Table**. While the pen is on, the item shows a check mark.

1. Choose **Draw Table**. The status bar says: "Drag a rectangle to draw a table, or a line across cells to split them. Esc stops."
2. In an empty place on the page, drag from one corner to the opposite corner. A rectangle at least 12 points wide and 12 points high makes a table with one cell.
3. Drag a straight line across the table to split the cells that the line crosses. A vertical line makes columns. A horizontal line makes rows.
4. Press **Esc** when you are done, or choose **Draw Table** again.

Each stroke is one undo step. If you draw one rectangle and then one vertical line and one horizontal line across it, you get a table of two rows and two columns.

The eraser works the other way. It is on the **Table Layout** tab and removes the border between two cells, which joins them.

### Turn text into a table

If your data is already text, do not type it again. *Convert Text to Table* makes the rows and columns for you.

You find it at **Insert** > **Tables** > **Table** > **Convert Text to Table…**.

1. Type or paste the text so that each row is on its own line, and the parts of each row are separated by one character. Tabs and commas are the usual choices.
2. Select all the lines.
3. Choose **Convert Text to Table…**. The dialog has the title *Convert Text to Table*.
4. Under *Separate text at*, choose *Paragraphs*, *Commas*, *Tabs* or *Other:*. For *Other:*, type the character.
5. Check *Number of columns:*. Under *AutoFit behavior*, choose *Initial column width:*, *AutoFit to contents* or *AutoFit to window*.
6. Click **OK**.

For example, take two lines: `a,b,c` and `d,e,f`. Select both, choose *Commas*, and you get a table of two rows and three columns with the letters in the cells.

The opposite command, *Convert to Text*, is on the **Table Layout** tab.

### Start from a sample table

*Quick Tables* inserts a table that already has content. The submenu is at **Insert** > **Tables** > **Table** > **Quick Tables**. It has three items.

- *Tabular List* is a list of seven rows and two columns, with the headings "Item" and "Needed" and a few sample lines.
- *Matrix* is a table of four rows and four columns, with the labels "Column A" to "Column C" and "Row 1" to "Row 3", and the numbers 1 to 9.
- *Calendar* is a table of seven columns, with the letters M, T, W, T, F, S, S in the first row, then the numbers 1 to 31 in the next rows.

These are samples to change, not live tools. Replace the text with your own. In this version the calendar always shows the same 31 days, in the same order. It does not look at the real month. If you need a true month, type the numbers yourself.

![The Table menu open, with a grid of four columns and three rows highlighted](missing/insert-table-grid.png "The Insert tab with the Table menu open: the size grid with a 4 by 3 block of squares highlighted, the items Insert Table, Draw Table, Convert Text to Table and Quick Tables under it, and the preview table on the page behind the menu")

## Illustrations

Pictures, shapes, icons, diagrams and charts are in the **Illustrations** group. The group has five buttons: *Pictures*, *Shapes*, *Icons*, *Diagram* and *Chart*. The first three make objects that you draw or place. The last two ask you to choose a type first.

### Place a picture from a file

The *Pictures* button inserts an image file. Use it for photos, scans, logos and screenshots.

You find it at **Insert** > **Illustrations** > **Pictures**.

1. Put the caret where the picture must go. If you select text, the picture replaces it.
2. Click **Pictures**. The file chooser opens.
3. Choose an image file and confirm.

WordCraft reads PNG, JPEG, GIF, WebP, BMP and TIFF files. It also reads the metafile formats WMF and EMF. The picture goes *in line with the text*: it sits on the line like a very large letter. It keeps the size that it has at 96 pixels per inch. If that is wider than the room it is in, the picture shrinks to fit the text column, or the table cell, where it goes. It is not stretched: the shape stays the same.

After the insert, the picture is selected, and the **Picture Format** tab opens. There you can crop it, change its size, add a border and write the *alt text*, the short description that screen readers speak. Chapter 12 has the details.

> **Tip:** Give every picture that carries meaning an alt text. A person who cannot see the picture then still knows what it shows.

### Draw a shape

*Shapes* has a gallery of simple figures. Use them for boxes, arrows and marks on a page.

You find it at **Insert** > **Illustrations** > **Shapes**.

1. Click **Shapes**. A menu opens with a grid of nine shapes: *Rectangle*, *Rounded Rectangle*, *Oval*, *Triangle*, *Diamond*, *Line*, *Arrow*, *Star* and *Heart*.
2. Click one.

The shape appears at the caret, in line with the text. A new shape is 108 points wide and 72 points high (one and a half inches by one inch). A closed shape has a blue-green fill and a dark outline. A line has an outline only. The shape stays selected, so the **Shape Format** tab is ready for you. If you had selected text, the text stays, and the shape goes after it.

Below the grid, the menu has more items:

- *New Drawing Canvas* adds a rectangle that holds other drawings. See below.
- *Straight Connector*, *Straight Arrow Connector*, *Elbow Connector*, *Elbow Arrow Connector*, *Curved Connector* and *Curved Arrow Connector* are lines meant to join two shapes. A connector floats in front of the text, so you can glue its ends to floating shapes. You glue the ends by dragging them onto a shape.

A *drawing canvas* is a frame, 6 inches wide and 3 inches high at the start. While a canvas is selected, every shape, picture or text box that you insert goes *inside* it and stays selected. This keeps a whole drawing together, so that you can move it as one thing.

![The Shapes menu with the nine shapes, the canvas item and the connectors](missing/insert-shapes-menu.png "The Insert tab with the Shapes menu open: the grid of nine shapes, then New Drawing Canvas and the six connectors under a divider")

### Add a small icon

*Icons* is a library of simple symbols that you can use like pictures: a heart, an envelope, a calendar, a sun. They are made by WordCraft itself, so you can use them without worrying about where they come from.

You find it at **Insert** > **Illustrations** > **Icons**.

1. Click **Icons**. The dialog *Icons* opens, with a search box and the groups to filter by.
2. Search for a word or choose a group. The library has 61 icons in ten groups: Arrows, Communication, Office, People, Nature, Weather, Shapes, Symbols, Technology and Transport.
3. Click the icon you want and click **Insert**. A double click does the same.

The icon becomes a picture, 1 inch (72 points) square, drawn in black. It goes in line with the text, and it already has an alt text with its name, for example "Heart". To change the color, use **Icon Color** on the **Picture Format** tab.

### Add a diagram

A *Diagram* shows how things relate: a list, a process, a cycle, a hierarchy. You type the items, and WordCraft draws the boxes and arrows.

You find it at **Insert** > **Illustrations** > **Diagram**.

1. Click **Diagram**. The dialog *Insert Diagram* opens.
2. Choose a group at the top: *All*, *List*, *Process*, *Cycle*, *Hierarchy*, *Relationship*, *Matrix* or *Pyramid*.
3. Click a layout. There are eight: *Basic List*, *Basic Process*, *Basic Cycle*, *Hierarchy*, *Basic Pyramid*, *Basic Radial*, *Basic Matrix* and *Basic Venn*.
4. Click **OK**.

The diagram appears at the caret with sample items, for example "Ideas", "Notes", "Drafts", "Edits" and "Final" in a list. It is selected, and a design tab for diagrams appears. There you open the text pane to type your own items. Chapter 12 explains that.

### Add a chart

A *Chart* turns numbers into a picture: columns, lines, slices. Use it when a reader must compare values at a glance.

You find it at **Insert** > **Illustrations** > **Chart**.

1. Click **Chart**. The dialog *Insert Chart* opens, with a gallery of types.
2. Choose a type: *Clustered Column*, *Stacked Column*, *Clustered Bar*, *Stacked Bar*, *Line*, *Area*, *Pie*, *Doughnut* or *Scatter*.
3. Click **OK**.

The chart appears at the caret, as wide as the text area, with sample data. Change the data and the look with the **Chart Design** tab, which chapter 12 describes.

A limit of this version: charts that WordCraft makes can be edited. Charts that come from files made in other programs are shown and kept when you save, but you cannot edit them yet.

## Links and bookmarks

The **Links** group connects a document to other places. A *link* takes the reader to a web page, an email address or another place in the same document. A *bookmark* marks a place so that a link, or a cross-reference, can find it.

### Link to a web page or a place

The *Link* button turns text into a clickable link. Use it for a web address, an email address, or a jump to a heading or bookmark in the same document.

You find it at **Insert** > **Links** > **Link**. The shortcut is **Ctrl+K**. You can also right-click and choose *Link…*.

1. Select the text that must become the link. If you select nothing, WordCraft adds new link text at the caret.
2. Click **Link**. The dialog *Insert Hyperlink* opens.
3. Under *Link to:*, choose what the link goes to.
4. In *Text to display:*, check the words the reader will see.
5. Click **OK**.

The *Link to:* list has three choices:

- *Existing File or Web Page*: type the web address in *Address:*.
- *E-mail Address*: type the address in *E-mail address:* and, if you like, a subject in *Subject:*. WordCraft writes it as a "mailto" link.
- *Place in This Document*: choose from the list. It shows your headings, under *Headings*, and your bookmarks, under *Bookmarks*. It also offers *Top of the Document*.

The linked text takes the *Hyperlink* style, which makes it look like a link. What happens to the text depends on what you did before:

- With nothing selected, the text from *Text to display:* is inserted at the caret. If you did not change it, it is the address itself.
- With one line of text selected, the selected text is replaced by whatever is in *Text to display:*. Leave it as it is to keep your words.
- With a selection that has more than one line, a picture or a field, the whole selection is linked and keeps its own content. The box shows `<<Selection in document>>`. If you type something else there, WordCraft links the selection anyway and tells you on the status bar that it did not apply your text.

To follow a link, hold **Ctrl** and click it. A link to a place in the document moves the caret there. A web or email link opens in your browser or mail program. WordCraft follows only web (http and https) and email (mailto) links. It does not open any other kind, such as a link to a file or a program. This is on purpose, so that a document cannot start things on your computer.

![The Insert Hyperlink dialog with Place in This Document chosen](missing/insert-link-dialog.png "The Insert Hyperlink dialog opened on a selected word, with Place in This Document chosen and the list showing the groups Headings and Bookmarks, and Text to display filled in")

> **Tip:** A link to a heading or a bookmark stays correct when you move the text, because it points to the place and not to a page number.

### Mark a place with a bookmark

A *Bookmark* gives a name to a spot or to a piece of text. You do not see it on the page. Links and cross-references use the name to find the place.

You find it at **Insert** > **Links** > **Bookmark**. The shortcut is **Ctrl+Shift+F5**.

1. Select the text to mark. To mark only a spot, put the caret there.
2. Click **Bookmark**. The dialog *Bookmark* opens.
3. In *Bookmark name:*, type a name.
4. Click **Add**.

A name must start with a letter or an underscore. After that it can have letters, numbers and underscores, but no spaces. It can be up to 40 characters long. Use `chapter_one`, not `Chapter one`. The **Add** button stays dim until the name is valid. If you add a name that already exists, the bookmark moves to the new place.

The same dialog manages the bookmarks that exist. The list shows them, and you can choose *Name* or *Location* under *Sort by:*. Select one and click **Go To** to move the caret there, or **Delete** to remove the mark. Your text is not deleted, only the mark. Select the check box *Hidden bookmarks* to show the ones that WordCraft makes for itself, such as those that a table of contents uses. If there are none, the list says "The document has no bookmarks yet."

### Refer to another part of the document

A *Cross-reference* is text, such as a heading, a page number or the number of a figure, that points to something else and updates itself. Use it for "see Figure 2" and "see page 12", so that the words stay right when the document changes.

You find it at **Insert** > **Links** > **Cross-reference**.

1. Put the caret where the reference must appear.
2. Click **Cross-reference**. A dialog opens.
3. In *Reference type:*, choose what to refer to, for example a heading, a bookmark, a figure, a table or an equation.
4. In *Insert reference to:*, choose what to show: the text, the page number, the number or *above/below*.
5. In *For which item:*, choose the target and confirm.

WordCraft inserts a field that you can click with **Ctrl**, like a link. Figures and tables get their numbers from captions, which chapter 8 explains. That chapter also has the full details of this dialog.

## Comments

A comment is a note that sits beside the text and is not part of it. Use comments to ask a question, give feedback or remind yourself of something. The **Comments** group has one button. Reading, answering and resolving comments belong to the **Review** tab.

### Add a comment

The *Comment* button attaches a note to the text you selected.

You find it at **Insert** > **Comments** > **Comment**. The shortcut is **Ctrl+Alt+M**. You can also right-click and choose *New Comment*.

1. Select the words that the comment is about. If you only put the caret in a word, the comment is attached to that whole word.
2. Click **Comment**.
3. The Comments pane opens, if comments are not already on display, and the caret waits in a box that says "Add a comment". Type your note.
4. Click anywhere else to save it.

The note shows your name and the date. It belongs to the words you selected, so if you move that text, the comment moves with it. If you press **Esc** while you are typing, the box goes back to the text it had before.

You can come back to a comment and edit it in the same box. Each card in the pane also has the buttons *Go to*, *Reply*, *Resolve* and *Delete*. The **Review** tab has the full tools.

![The Comments pane next to a page, with a new comment being typed](missing/insert-comment-pane.png "The WordCraft window with a word selected on the page, the Comments pane open at the right, and a new comment card with the text box that shows the placeholder Add a comment")

## Headers and footers

A *header* is text at the top of every page, and a *footer* is text at the bottom. Use them for a title, a date or a page number. WordCraft keeps them apart from the main text, so you write them once and they repeat on every page.

The **Header & Footer** group has three buttons: *Header*, *Footer* and *Page Number*.

### Add a header or a footer

The *Header* and *Footer* buttons put a ready-made header or footer on the pages. Each opens a menu.

You find them at **Insert** > **Header & Footer** > **Header** and **Footer**.

The *Header* menu has three designs and two commands:

- *Blank*: an empty line with the text "[Type here]".
- *Blank (Three Columns)*: an empty line with three parts, aligned left, center and right. Use it for the author on the left, the title in the middle and the date on the right.
- *Document Title*: the title of the document, centered. It takes the title from the document properties. If the title is empty, it shows "[Document title]".
- *Edit Header*: puts the caret in the header that is on the current page.
- *Remove Header*: takes the header away.

The *Footer* menu is alike. Its designs are *Blank*, *Blank (Three Columns)* and *Page Number*. The last one makes a footer with the page number, centered. It also has *Edit Footer* and *Remove Footer*.

1. Click **Header** or **Footer**.
2. Choose a design. The caret goes into the new header or footer.
3. Type your text. In a design with three parts, press **Tab** to go from one part to the next.
4. Press **Esc** to go back to the main text.

Choosing a design *replaces* what the header or footer holds. If you want to keep your text, choose **Edit Header** or **Edit Footer** instead.

There is a faster way to enter: in Print Layout view, double-click in the top or bottom margin of a page. If the page has no header or footer yet, WordCraft makes one. If you leave it empty, the empty one is taken away again when you go back to the text, and it is never saved. To go back to the text, press **Esc** or double-click in the body of the page.

![A page with its header being edited and the main text dimmed](missing/insert-header-edit.png "A page in Print Layout view with the caret in the header at the top, the text Quarterly report in it, and the Insert tab with the Header menu open showing Blank, Blank (Three Columns), Document Title, Edit Header and Remove Header")

> **Note:** If the document has sections, a header or footer that you add to the first section shows in all the sections that follow, unless you give them their own. Whether the first page or the even pages have different headers is chosen in the page setup, on the **Layout** tab.

### Number the pages

The *Page Number* button adds the number of the page. It works with the header and the footer, so it makes them if they do not exist.

You find it at **Insert** > **Header & Footer** > **Page Number**. The menu has four items and a dialog:

- *Top of Page*: the number in the header, on the right.
- *Bottom of Page*: the number in the footer, in the center.
- *Page X of Y*: the footer says "Page 1 of 3" and so on. The first number is the page. The second is the total.
- *Current Position*: the number goes where the caret is, in the text, in a header or in a footer.
- *Format Page Numbers…*: opens a dialog, described below.

1. Click **Page Number**.
2. Choose an item.

The number is a *field*. WordCraft updates it for each page, so every page shows its own number. If the header or footer already has a number that WordCraft made, a new choice changes its place instead of adding a second number.

To change the style of the numbers, choose *Format Page Numbers…*. The dialog is titled *Page Number Format*.

1. In *Number format*, choose the kind of numerals: 1, 2, 3; i, ii, iii; I, II, III; a, b, c; or A, B, C.
2. Under *Page numbering*, choose *Continue from previous section*, or choose *Start at:* and type the first number.
3. Click **OK**.

For example, *i, ii, iii* with *Start at:* 3 makes the first page show "iii". The setting is for the section you are in. That is how a document can have Roman numbers for the front pages and ordinary numbers for the rest.

## Text

The **Text** group inserts things that are made of text, or that hold text. It has seven buttons: *Text Box*, *Quick Parts*, *Decorative Text*, *Drop Cap*, *Signature Line*, *Date & Time* and *Object*.

### Add a text box

A *Text Box* is a frame that holds text apart from the main text. Use it for a side note, a quote that stands out, or a label.

You find it at **Insert** > **Text** > **Text Box**.

1. Put the caret where the box must go.
2. Click **Text Box**.
3. Type. The caret is already inside the box.

A new box is 2 inches wide and 1 inch high. It has a white fill and a thin black outline, and it goes in line with the text. To leave the box and continue in the main text, click outside it. To move a box, change its size or let text flow around it, use the **Shape Format** tab.

You cannot put a text box inside another text box. If a drawing canvas is selected, the box goes into the canvas.

### Add Decorative Text

*Decorative Text* is large text with an effect, such as a gradient or a shadow. Use it for a title on a poster or a flyer.

You find it at **Insert** > **Text** > **Decorative Text**.

1. Click **Decorative Text**. A gallery of styles opens.
2. Click a style. There are eight: *Solid Accent*, *Light with Outline*, *Hollow*, *Accent Gradient*, *Dark with Shadow*, *Soft Glow*, *Accent with Reflection* and *Warm Gradient with Outline*.
3. The words "Your text here" appear, and they are selected. Type your own words.

The text is 36 points, bold, and centered. It sits in a frame that floats in front of the text, centered between the margins. The colors come from the theme of the document, so they change when you change the theme. To bend the text into an arch or a wave, or to change the fill and the outline, use the **Shape Format** tab.

![The Decorative Text gallery with eight styles](missing/insert-decorative-text.png "The Insert tab with the Decorative Text menu open: a grid of eight style samples with their names")

### Make a drop cap

A *Drop Cap* makes the first letter of a paragraph large. Use it at the start of a chapter, an article or a letter.

You find it at **Insert** > **Text** > **Drop Cap**.

1. Put the caret in the paragraph.
2. Click **Drop Cap**. The menu has *None*, *Dropped* and *In margin*, and *Drop Cap Options…*. The current choice is marked.
3. Choose *Dropped* to put the big letter inside the text, with the lines wrapped around it. Choose *In margin* to put it in the margin, outside the text.

For more control, choose *Drop Cap Options…*. The dialog *Drop Cap* has a *Position* choice and an *Options* group:

- *Font:* the font of the letter. Leave it empty to use the font of the text.
- *Lines to drop:* from 1 to 10. The start value is 3.
- *Distance from text:* the space between the letter and the text.

Choose *None* to take the drop cap away.

A drop cap needs a letter to work on. The button is dimmed in an empty paragraph, in a paragraph that starts with a space, and inside a table.

### Add a signature line

A *Signature Line* is a line where someone signs after you print the page. Use it at the end of a letter or a contract.

You find it at **Insert** > **Text** > **Signature Line**.

1. Put the caret where the line must go.
2. Click **Signature Line**.
3. Type the name of the signer, and a title if needed, under the line.

WordCraft inserts a line made of an "X" followed by underscores, in the *No Spacing* style. It is only text that looks like a line. It is not a digital signature.

### Insert the date or the time

*Date & Time* puts today's date or the time in the text. You can have a fixed date, or one that WordCraft keeps up to date.

You find it at **Insert** > **Text** > **Date & Time**.

1. Click **Date & Time**. The dialog *Date and Time* opens.
2. Under *Date formats:*, choose a format. The list shows today's date and time written in each format, for example `12/19/2026`, `December 19, 2026` or `2026-12-19`. Some formats have the time only.
3. In *Language*, choose *English (United States)* or *Portuguese (Brazil)*. This changes the names of months and days, and the list of formats.
4. Select the check box *Update automatically* if the date must stay current. Leave it clear for a fixed date.
5. Click **OK**.

Without the check box, WordCraft types the date as ordinary text, and it never changes. With the check box, it inserts a *date field*. The field shows the date when you insert it. It shows the new date when the fields are updated. To update one by hand, right-click it and choose *Update Field*.

The button *Set as Default* saves your choice of format, language and check box for next time. It does not close the dialog.

If you want a date field quickly, press **Alt+Shift+D**. For the time, press **Alt+Shift+T**. On macOS, these are **Ctrl+Shift+D** and **Ctrl+Shift+T**.

### Add a ready-made part or a field

*Quick Parts* is a menu for pieces of content that you use again and again, and for fields.

You find it at **Insert** > **Text** > **Quick Parts**.

The menu lists the *building blocks* that the document holds. A building block is a saved piece of content, such as a standard closing paragraph. Click one to insert it at the caret. If you select text first, the selection is replaced. The last item of the menu is *Field…*.

In this version the menu only lists and inserts building blocks. A building block is in the list when the file already has it, for example from a document made elsewhere. There is no button yet to save your own selection as a new one.

A *field* is a place in the text that WordCraft fills in and keeps up to date, such as a page number, a date or the title of the document. To insert one:

1. Choose **Quick Parts** > **Field…**, or press **Ctrl+F9**. The dialog *Field* opens.
2. Choose a group under *Categories:*. They are *Date and Time*, *Document Information*, *Links and References*, *Index and Tables*, *Mail Merge* and *Numbering*. Or keep *(All)*.
3. Choose a field under *Field names:*. A short description appears. Examples are `NUMPAGES` (how many pages the document has), `TITLE` (the title from the document properties) and `PAGE` (the number of the page).
4. Set the options under *Field properties*, if there are any.
5. Click **OK**.

Three shortcuts insert a field without the dialog: **Alt+Shift+D** for the date, **Alt+Shift+T** for the time and **Alt+Shift+P** for the page number. On macOS, use **Ctrl+Shift+D**, **Ctrl+Shift+T** and **Ctrl+Shift+P**.

### Insert a whole file

*Object* brings the content of another file into the document, at the caret. Use it to join documents or to reuse a section that you keep in a file of its own.

You find it at **Insert** > **Text** > **Object**.

1. Put the caret where the content must go.
2. Click **Object**. The file chooser opens.
3. Choose a file and confirm.

WordCraft opens the file and copies all its content into your document. Pictures, lists and styles come along. The file can be a WordCraft document, or any other kind that WordCraft can open, such as a plain text or Markdown file. A Markdown heading arrives as a heading. The copy is not linked to the file: if the file changes later, your document does not.

This button is for the desktop app. It is not in the web version.

## Symbols

The **Symbols** group has two buttons: *Equation* and *Symbol*. They insert what the keyboard does not have.

### Write an equation

An *Equation* is a formula, such as a fraction or a square root, that is built from parts and laid out as in a book. Use it in school work, reports and papers.

You find it at **Insert** > **Symbols** > **Equation**. The shortcut is **Alt+=**.

1. Put the caret where the equation must go.
2. Click **Equation**, or press **Alt+=**. A new, empty equation opens, and the caret is inside it.
3. Type the formula. The **Equation** tab appears while the caret is in an equation.
4. Click outside the equation to go back to the text.

The button has a small arrow. Its menu has a *Built-In* gallery of ready formulas, with names such as "Sides of a right triangle" (a² + b² = c²), "Circle area from its radius", "Euler's identity" and "Bayes' rule". There are fourteen. Click one to insert it. The last item, *Insert New Equation*, is the same as the button.

An equation on a line of its own is shown large, in *display* mode. The **Equation** tab, the structures that it offers, and the ways to type a formula are in chapter 12.

### Insert a symbol

*Symbol* inserts a character that you cannot type, such as a copyright sign, an arrow, a Greek letter or a currency sign.

You find it at **Insert** > **Symbols** > **Symbol**.

1. Put the caret where the character must go.
2. Click **Symbol**. A small grid opens. It shows up to 30 characters: the ones you used lately first, then common ones such as ©, ®, ™, §, ¶, €, £, °, ±, ≠, ∞, π, Ω, → and ✓. Rest the pointer on a character to see its name.
3. Click the character.

If the one you need is not there, choose *More Symbols…*. The dialog *Symbol* has two tabs.

On the *Symbols* tab:

1. Choose a font in *Font:*.
2. Choose a block of characters in *Subset:*, for example *Greek and Coptic* or *Arrows*. Or type a number in *Character code:*, which is a Unicode (hex) value.
3. Click a character. The rows of *Recently used symbols:* help you find one again.
4. Click **Insert**.

The dialog stays open, so you can insert more than one character. Click **Close** when you are done.

On the *Special Characters* tab, you get a table with the character, its name, and its shortcut key. It lists, for example, *Em Dash*, *En Dash*, *Nonbreaking Space*, *Copyright*, *Ellipsis* and the typographic quotes. Choose a row and click **Insert**.

A symbol from a symbol font, such as Wingdings, remembers its font. If you change the font of the text later, the symbol stays the same.

![The Symbol dialog on the Symbols tab with a grid of characters](missing/insert-symbol-dialog.png "The Symbol dialog open on the Symbols tab: the Font box, the Subset box, a grid of characters with one selected, the Recently used symbols row, the Character code box and the Insert and Close buttons")

### Type a special character with the keyboard

Some special characters have a shortcut, which is faster than a dialog. The *Special Characters* tab of the Symbol dialog lists some of them.

| Character | Shortcut |
| --- | --- |
| Copyright sign © | Ctrl+Alt+C |
| Registered sign ® | Ctrl+Alt+R |
| Trademark sign ™ | Ctrl+Alt+T |
| Ellipsis … | Ctrl+Alt+. |
| Em dash — | Ctrl+Alt+- |
| Nonbreaking space | Ctrl+Shift+Space |
| Nonbreaking hyphen | Ctrl+Shift+- |
| Optional hyphen | Ctrl+- |

Three of these are not visible. A *nonbreaking space* looks like a space, but the line never ends there. Use it between a number and its unit, for example "10 kg". A *nonbreaking hyphen* looks like a hyphen, but the line never breaks there. An *optional hyphen* is invisible until a word falls at the end of a line. Then the word can break at that point, and the hyphen shows.

## Summary

The **Insert** tab puts things into a document at the caret. **Pages** adds a cover, a blank page or a page break. **Tables** makes a table from a grid, a dialog, a pen, a text or a sample. **Illustrations** places pictures, shapes, icons, diagrams and charts. **Links** connects text to the web or to places in the document, and bookmarks mark those places. **Comments** attaches notes to text. **Header & Footer** repeats text and page numbers on every page. **Text** inserts text boxes, decorative text, drop caps, signature lines, dates, fields and whole files. **Symbols** inserts equations and characters you cannot type.

Once an object is in the document, you change how it looks with its own tab. Chapter 12 describes those tabs.
