# Draw and Design

This chapter covers two tabs of the ribbon. The **Draw** tab is for ink: you draw and write on the page with a pen, a pencil or a highlighter, you erase what you do not want, and you can turn rough sketches into clean shapes. The **Design** tab is for the look of the whole document: its fonts, its colors, the style of its headings, the space between paragraphs, and the page itself, with a color, a watermark and a border.

The two tabs work in different ways. Draw adds small objects to the page, one stroke at a time. Design changes the document as a whole, with one click. Keep that difference in mind as you read.

Before you start, one rule for the keyboard. In this book, `Ctrl` means the `Ctrl` key on Windows and Linux and the `Command` key on macOS. Most buttons in these two tabs have no keyboard shortcut. They work with the mouse, a pen or a finger on a touch screen.

## Pens and eraser

The first group of the Draw tab is called **Drawing Tools**. It holds the tools that decide what happens when you drag across the page.

Each stroke you draw is kept in the document as a shape that floats on the page. It is tied to the paragraph under the place where the stroke starts. If you add text above that paragraph, the ink moves down with it. A pen or pencil stroke lies in front of the text. A highlighter stroke lies behind the text, so the words stay easy to read.

![The Draw tab with the Drawing Tools group, and a page with ink on it](figures/draw-tab.png "The WordCraft 0.21.0 window in the light theme with the Draw tab open, the Pen tool selected and the Drawing Tools, Convert, Insert and Replay groups visible, over a page with ink strokes and a highlighted line of text")

### Choose a pen

The three pens are *Pen*, *Pencil* and *Highlighter*. Each one remembers its own color and thickness.

| Pen | Starts as | Thickness | Looks like |
| --- | --- | --- | --- |
| Pen | Black, 1.5 pt | 0.5, 1, 1.5, 2.5, 3.5 or 5 pt | Solid ink |
| Pencil | Dark gray, 1 pt | 0.5, 1, 1.5, 2.5, 3.5 or 5 pt | A little lighter than the pen |
| Highlighter | Yellow, 12 pt | 4, 8, 12, 18 or 24 pt | Half see-through, behind the text |

To draw:

1. Click the **Draw** tab.
2. In **Drawing Tools**, click **Pen**, **Pencil** or **Highlighter**. The button stays pressed to show which tool is active.
3. Drag across the page. The stroke appears while you drag and becomes part of the document when you let go.
4. Click **Select** when you are done. You can also press `Esc`.

Each stroke is one step in the undo list, so `Ctrl+Z` removes the last stroke.

A page can hold up to 2,000 strokes.

### Change the color and the thickness

Two small buttons sit beside the pens: *Color* and *Thickness*. They show only their icons.

1. Pick up the pen you want to change.
2. Click the **Color** button's menu arrow and choose a color from the menu. The small bar under the icon shows the color now in use.
3. Click **Thickness** and choose a size. The size now in use has a mark beside it.

The change applies to the pen in use, and to the strokes you draw from now on. Strokes already on the page keep their look. To recolor strokes that are already there, select them with the lasso, as described below.

> **Tip:** A click on the main part of the **Color** button picks up the pen again without changing anything. Use it when you switched to the eraser and want to go back.

### Keep your favorite pens

If you often use the same pen, such as a thin red pen for corrections, you can keep it on the ribbon. This is the *Add Pen* feature.

1. Pick up a pen and set its color and thickness.
2. Click **Add Pen** in **Drawing Tools**, then choose **Pen**, **Pencil** or **Highlighter**. The new pen starts with the color and thickness that kind of pen has now.
3. The pen appears in the group, next to the three standard ones, with a small bar that shows its color and thickness. Click it at any time to pick it up. Point at it to see its kind, size and color.

To remove a pen you added, right-click it and choose **Remove Pen**. The gallery holds up to 24 pens. WordCraft keeps your pens between sessions. The three standard pens cannot be removed.

When a pen from the gallery is in use, changing its color or thickness changes that pen in the gallery too.

### Erase ink

The *Eraser* removes whole strokes. It does not rub out part of a stroke.

1. In **Drawing Tools**, click **Eraser**.
2. Click a stroke, or drag across several strokes. Each stroke the pointer touches is deleted. The pointer does not need to be exactly on the line: a small distance to the side is enough.
3. Click **Select** or press `Esc` to stop.

One drag is one step in the undo list, however many strokes it removed.

Two limits are worth knowing:

- The eraser only works on ink. A stroke that was turned into a shape (see the next topic) is no longer ink, so the eraser skips it. Select the shape and press `Delete`, or use the lasso.
- While ink is hidden, you cannot erase it. Hide Ink is described at the end of this topic.

The **Eraser** in the Table Layout tab is a different tool. It removes cell borders inside a table.

### Select ink with the lasso

The *Lasso* picks up ink and drawings by drawing a loop around them. You can then move, recolor or delete what you picked.

1. In **Drawing Tools**, click **Lasso**.
2. Drag a loop around the strokes. Let go to close the loop. A dashed outline shows what is selected.
3. Drag the selection to move it, or press `Delete` to delete it. To recolor it, choose a color with the **Color** button. While something is selected, that button recolors the selection instead of changing the pen.
4. Press `Esc`, or click without dragging, to let the selection go.

A stroke is picked when most of it is inside the loop (about six tenths of its points). Other drawings, such as shapes, are picked when their center is inside the loop. The loop must have at least three points, and it works on one page at a time. Moving, recoloring and deleting are each one undo step.

> **Tip:** The lasso is the quickest way to remove a shape that came from ink, and the only way to move many strokes together.

### Hide and replay ink

Ink can get in the way when you read or edit text. Click **Review** > **Ink** > **Hide Ink** to hide all of it. Click the button again to show the ink. The strokes stay in the document. While ink is hidden, the eraser and the lasso do not see it.

Ink also remembers the order in which you drew it. The **Replay** group has the *Ink Replay* button. It plays your strokes again on the page, one after the other, in the order you drew them. A bar at the bottom of the window has **Rewind**, **Play** or **Pause**, **Forward** and **Close** buttons. It also says which stroke is showing, as "Stroke 3 of 12". Press `Esc` or click **Close** to stop.

If the document has no ink, Ink Replay says so and does not start. Ink that came from another program may have no recorded order. WordCraft plays that ink first, in document order.

## Convert ink

Hand-drawn lines are rarely straight, and hand-drawn circles are rarely round. The **Convert** group turns your ink into clean shapes that you can resize, fill and format like any other shape.

### Turn ink into shapes as you draw

*Ink to Shape* is a switch. When it is on, each pen or pencil stroke that looks like a shape becomes that shape the moment you lift the pen.

1. Click the **Draw** tab.
2. In the **Convert** group, click **Ink to Shape**. The button stays pressed while the switch is on.
3. Pick up a pen or a pencil and draw. Draw a rectangle, a circle or an arrow in one or two strokes.
4. Click **Ink to Shape** again to turn the switch off.

WordCraft knows these shapes:

- A straight line.
- An arrow, with a head at the end.
- A rectangle, or a square when the sides are nearly equal.
- An ellipse, or a circle when it is nearly round.
- A triangle, or another closed shape with up to eight corners.

A line and an arrowhead that you draw as two strokes become one arrow. It does not matter which one you draw first, as long as the two strokes are close to each other.

The new shape keeps the color and thickness of the stroke and the place where you drew it. A scribble, a curve, a letter or a very small mark stays as ink. The smallest stroke that can change is about 6 pt on its longer side.

The highlighter is never converted. Neither is a stroke that was turned or flipped after you drew it.

> **Tip:** The switch works while you draw, so it is a good way to sketch boxes and arrows quickly. If a stroke does not become a shape, it stays as ink. You can erase it and draw it again.

### Convert ink you already drew

You do not have to decide in advance. The same button also works on ink that is already on the page.

1. Click **Lasso** and drag a loop around the strokes you want to convert.
2. Click **Ink to Shape**. The button turns the selected strokes into shapes. It does not turn the switch on or off in this case.
3. WordCraft changes each stroke that looks like a shape and leaves the others. If none of the selected strokes looks like a shape, it tells you so and changes nothing.

The whole conversion is one undo step. The converted shapes stay selected, so you can recolor or move them right away.

### What is not available: Ink to Math

The **Convert** group also has a button called **Ink to Math**. In WordCraft 0.21.0 this button is dimmed and does nothing. It needs a handwriting recognition service from the operating system, and the alpha does not have one.

## Themes and style sets

The **Design** tab starts with the look of the whole document. Two groups do the work: **Themes** and **Document Formatting**.

Here is the idea. A document has a **theme**: a set of fonts and colors. It also has a **style set**: the way the headings and the title are drawn, for example with a line under them. When you change either one, the change goes through the entire document at once. You do not select any text first.

There is one condition. These tools change *styles*, not individual words. A style is a named set of formatting, such as Heading 1 or Normal. Styles are the subject of chapter 4. If your headings use the heading styles, and your body text uses Normal, the whole document follows the theme. If you formatted headings by hand, for example by selecting a title and choosing a font and a color, that hand formatting wins. Those headings will not change.

You can see this in a short test. Take a document with a Heading 1 title, then select the title and give it the font Courier New and the color red. Now apply a theme. The Heading 2 and Heading 3 lines change at once. The title keeps its red Courier New, because that formatting was applied directly to the text and not to the style.

So, before you use Design, apply styles to your text. If you want a heading to look different, change its style, not the heading.

![The Design tab with the Themes menu open](figures/design-themes.png "The WordCraft 0.21.0 window in the light theme with the Design tab open and the Themes menu showing the six theme names, over a document with a title, two headings and body text")

### Change the whole look with a theme

A *Theme* gives the document a pair of fonts and a set of colors in one click.

1. Click the **Design** tab.
2. Click **Themes** in the **Themes** group.
3. Choose a theme from the list.

WordCraft 0.21.0 has six themes:

| Theme | Heading font | Body font |
| --- | --- | --- |
| Craft | The WordCraft default | The WordCraft default |
| Studio | Georgia | Georgia |
| Gallery | Helvetica Neue | Helvetica Neue |
| Atelier | Palatino | Palatino |
| Darkroom | Futura | Avenir Next |
| Sketchbook | Gill Sans | Gill Sans |

A theme does three things:

- It sets the heading font and the body font.
- It colors the headings (Heading 1 to Heading 5) and the Intense Quote, Intense Emphasis and Intense Reference styles with the first color of the theme. The lines under or over those styles take that color too.
- It replaces the theme colors that the color menus offer, and it remembers its name.

Fonts you set by hand on a run of text stay as they are. Font sizes are not changed by a theme.

> **Tip:** Applying a theme is safe to repeat. If you do not like the result, choose another theme, or press `Ctrl+Z`.

### Fonts and colors on their own

Sometimes you like the colors of one theme and the fonts of another. The **Document Formatting** group has two menus for this.

- **Fonts** lists each theme with its two fonts, for example "Studio: Georgia / Georgia". Choosing one changes only the fonts. Heading styles get the heading font. Other styles get the body font.
- **Colors** lists the six theme names. Choosing one changes only the heading color, and the first of the theme colors. The fonts stay as they are.

The menus are called *Theme Fonts* and *Theme Colors* in their tooltips.

### Change the style of the headings

A *Style Set* changes how the title and the headings are drawn. The gallery of style sets is in the **Document Formatting** group, at the left of the Fonts and Colors buttons. Each tile is a small page that shows a title, a heading and a paragraph.

1. Click the **Design** tab.
2. In the **Document Formatting** group, click a tile in the gallery.

The gallery has seven sets:

| Style set | What it does to headings |
| --- | --- |
| Default | The plain look |
| Basic | Bold headings and title |
| Lines | A thin line under Heading 1 and under the title |
| Shaded | A colored band behind Heading 1 |
| Casual | Italic headings and title |
| Centered | Centered headings and title |
| Minimalist | Capital letters with a little space between the letters |

Choosing a style set first puts every built-in style back to WordCraft's own version, and then applies the set on top. The fonts of the current theme are kept, and the headings get the first color of the theme.

This has a cost. If you changed a built-in style, for example the size of Normal or of Heading 2, the style set undoes that change. Styles that you created yourself keep their settings, and so does direct formatting on the text. A theme is gentler: it changes fonts and colors, and keeps the sizes you set. So change your styles after you choose the style set, not before.

> **Tip:** Choose the theme first, then the style set, then change the styles to your taste. In this order, nothing you did is undone by a later step.

**A known problem in 0.21.0.** In the Shaded set, the heading text and the band behind it get the same color, so the text of Heading 1 cannot be seen. To fix it, open the Heading 1 style and change its font color to white. Chapter 4 explains how to modify a style. Do this after you choose the style set, because choosing a theme or a style set gives the headings their color again.

### Space between paragraphs

*Paragraph Spacing* sets the space between paragraphs and between lines for the built-in styles in one click. Click **Paragraph Spacing** in the **Document Formatting** group and choose one:

| Choice | Space after a paragraph | Line spacing |
| --- | --- | --- |
| Default | 8 pt | 1.15 |
| No Paragraph Space | 0 pt | 1.0 |
| Compact | 4 pt | 1.0 |
| Tight | 6 pt | 1.15 |
| Open | 10 pt | 1.15 |
| Relaxed | 6 pt | 1.5 |
| Double | 8 pt | 2.0 |

Every choice also sets the space before paragraphs to 0 pt. This applies to the document defaults and to all built-in paragraph styles, headings included. Styles that you created yourself keep their own spacing.

### Other buttons in Document Formatting

Two more buttons sit in the same group.

**Set as Default.** *Set as Default* saves the document's present style set, fonts, colors and paragraph spacing so that new documents start with them. A question comes first: "Use the current style set and theme for all new documents?". Confirm to save. The saved settings are kept in your *Normal template*, the file that new documents are based on. Documents that already exist do not change. To go back to WordCraft's built-in formatting, use **Reset Default Formatting** in **File** > **Options** > **Advanced**.

**Effects.** In 0.21.0, the **Effects** button does not change the look of the document. It only adds the word "(Subtle)" to the theme's name, which the document stores. You can leave it alone.

**Scale Font Sizes.** The command *Scale Font Sizes* (`design.scaleFontSizes`) scales font sizes across the document; it has no ribbon button in 0.21.0 and is reached through command search.

## Page background

The last group of the Design tab, **Page Background**, changes the page itself and not the text on it. It has three buttons: **Watermark**, **Page Color** and **Page Borders**.

![The Page Background group and a page with a color, a watermark and a border](figures/page-background.png "The WordCraft 0.21.0 window in the light theme with the Design tab open and the Page Background group visible, over a page with a pale yellow color, a gray diagonal DRAFT watermark and a double blue border")

### Add a watermark

A *Watermark* is large, pale text behind the words of every page, such as DRAFT or CONFIDENTIAL.

1. Click the **Design** tab.
2. In the **Page Background** group, click **Watermark**.
3. Choose one of the ready-made words: DRAFT, CONFIDENTIAL, DO NOT COPY, SAMPLE, ASAP or URGENT.

To use your own words:

1. Click **Watermark**, then **Custom Watermark…**.
2. In the **Custom Watermark** dialog, type the text. It can have up to 200 characters.
3. Under **Layout**, choose **Diagonal** or **Horizontal**.
4. Click **OK**. The dialog starts with the text CONFIDENTIAL and the diagonal layout.

To remove it, click **Watermark** and choose **Remove Watermark**.

A document has one watermark, and it shows on every page. A new one replaces the old one. The color is a light gray, so that the text on top stays easy to read. The dialog does not offer a color.

### Color the page

*Page Color* paints the background of every page.

1. Click **Page Color** in the **Page Background** group.
2. Choose a color from the menu. The menu has the theme colors, the standard colors and more.
3. To go back to white, click **Page Color** and choose **No Color**.

The page color shows on screen. A printed page stays white unless you turn on **File** > **Options** > **Display** > **Print the page color**. That setting is off at first. It belongs to you, not to the document.

Choose a pale color, so that the text stays easy to read.

> **Note:** Page Color is different from **File** > **Options** > **General** > **Screen paper color**. That option only changes how blank paper looks on your screen, and it is not saved in the document. Page Color is saved in the document.

### Draw a border around the page

*Page Borders* draws a line around the edge of every page, a little inside the paper.

1. Click **Page Borders** in the **Page Background** group.
2. The **Borders and Shading** dialog opens on its **Page Border** tab.
3. Under **Setting**, choose **None**, **Box**, **Shadow**, **3-D** or **Custom**. With **Custom**, use the **Top**, **Bottom**, **Left** and **Right** check boxes to choose the sides.
4. Choose a **Style**: Single, Dotted, Dashed, Dot dash, Double, Triple, Thick or Wave.
5. Choose a **Color** and a **Width**, from 0.25 pt to 6 pt. You can watch the result in the **Preview**.
6. Under **Apply to**, choose **This section** or **Whole document**.
7. Click **OK**.

The border sits 24 pt from the edge of the paper. The dialog starts with **Whole document** chosen. To remove it, open the dialog again, choose **None** and click **OK**.

If the document has more than one section, **This section** changes only the section where the caret is.

## Summary

The Draw tab puts ink on the page. You pick a pen, a pencil or a highlighter, set its color and thickness, and drag. The eraser deletes whole strokes, and the lasso selects strokes to move, recolor or delete. Ink to Shape turns neat-looking strokes into real shapes, either as you draw or afterward. Ink Replay plays the drawing back, and Hide Ink takes it off the screen.

The Design tab changes the whole document. A theme sets the fonts and colors. A style set changes the look of the headings. Paragraph Spacing changes the space between paragraphs. All of them act on styles, so they work best when your text uses styles. Page Background adds a watermark, a page color and page borders.

