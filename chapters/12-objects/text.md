# Tables, pictures, shapes, equations and charts

Chapter 5 showed how to insert tables, pictures, shapes, diagrams, decorative text, equations and charts. Once any of those objects sits on the page, clicking inside it or selecting it brings up extra ribbon tabs tailored to that object.

This chapter covers those contextual tabs: **Table Design** and **Table Layout**, **Picture Format**, **Shape Format**, the diagram design tab, **Equation** and **Chart Design**.

> **Note:** In the shortcuts of this chapter, `Ctrl` is the Command key on macOS.

## Table design and layout

When the caret is inside a table, two tabs appear at the right end of the tab strip: **Table Design** (colors, borders and table styles) and **Table Layout** (rows, columns, cell sizes, alignment and formulas).

![The Table Design tab open with a styled Quarterly Project Budget table selected and Table Layout beside it in the tab strip](figures/table-tabs.png "A WordCraft window with the caret inside a styled table showing the Table Design and Table Layout tabs")

### Style a table, shade cells and draw borders

**Table Design** controls how the table looks without changing its structure.

- **Table Style Options:** check boxes that highlight special parts of the table—**Header Row**, **Total Row**, **Banded Rows**, **First Column**, **Last Column** and **Banded Columns**.
- **Table Styles:** pick a ready-made style, or use **New Table Style**, **Modify Table Style** and **Delete Table Style** to customize colors, fonts, borders and alternating band sizes per table part.
- **Shading:** fill the selected cells with a solid color or remove the fill.
- **Borders** and **Border Painter:** apply borders to **All**, **Outside**, **Inside**, **None** or individual edges with a chosen width and color, or paint borders edge by edge.

### Add, delete, merge and size cells

**Table Layout** reshapes the grid of rows and columns.

1. Under **Rows & Columns**, click **Insert Above**, **Insert Below**, **Insert Left** or **Insert Right** to expand the table, or use **Delete** (**Delete Rows**, **Delete Columns**, **Delete Table** or **Delete Cells**).
1. Under **Merge**, click **Merge Cells** to combine selected cells into one, **Split Cells** to divide a cell into more rows or columns, or **Split Table** to break one table into two at the current row.
1. Under **Draw**, click **Eraser** and click an inner border to remove it and merge neighboring cells.
1. Under **Cell Size**, choose **AutoFit** (**AutoFit Contents**, **AutoFit Window** or **Fixed Column Width**), **Distribute Rows** or **Distribute Columns** to equalize sizes, or type exact **Table Column Width** and **Table Row Height** values (`At least` or `Exactly`).

You can also resize columns or rows by dragging any border with the mouse, or double-clicking a column border to fit that column to its contents.

### Alignment, sorting, formulas and properties

The remaining groups of **Table Layout** control text inside cells and table-wide behavior:

- **Alignment:** pick one of nine cell alignments (top, center or bottom combined with left, center or right), cycle **Text Direction** (`horizontal`, `down` or `up`), and set **Cell Margins** (`top`, `left`, `bottom`, `right` in points).
- **Data:** turn on **Repeat Header Rows** so a multi-page table repeats its top row on every page; click **Sort** to sort rows by a chosen column (tables with vertically merged cells cannot be sorted); click **Convert to Text** to turn rows into paragraphs separated by tabs, commas or another mark; or click **Formula** to compute a value such as `=SUM(ABOVE)`.
- **Table:** use **Select** (**Select Table**, **Select Row**, **Select Column**, **Select Cell**), toggle **View Gridlines** for borderless cells, flip **Right-to-Left Table**, or open **Properties** (alignment, wrapping, text wrapping around the table, row breaks across pages) and **Alt Text**.

> **Tip:** Turn on **Repeat Header Rows** on every long table that crosses a page break so readers never have to flip back to remember what a column means.

## Pictures

Selecting any picture opens the **Picture Format** tab, with tools to adjust lighting and colors, crop edges, add frames and set exact dimensions.

![The Picture Format tab showing Adjust, Picture Styles, Accessibility, Arrange and Size with a cropped and framed landscape picture selected](figures/picture-format.png "A document page with a picture selected showing Picture Format groups Adjust, Picture Styles, Accessibility and Size")

### Adjust brightness, color, effects and background

The **Adjust** group edits how the image appears without needing an external photo editor:

- **Corrections:** adjust brightness, contrast and sharpness.
- **Color** and **Icon Color:** switch to `grayscale`, `sepia`, `washout`, `blackAndWhite`, `saturation` or `tint`, or recolor vector icons with **Icon Color**.
- **Artistic Effects:** apply `blur`, `sharpen`, `invert`, `posterize` or `pixelate` (or `none` to clear).
- **Transparency:** make a picture partially see-through (`0%` to `100%`).
- **Remove Background:** strip out a uniform background within a tolerance (`0` to `255`).
- **Compress Pictures:** reduce image resolution (`maxPixels`) to keep file sizes small.
- **Change Picture** and **Reset Picture:** swap the image file while keeping its size and placement, or discard edits and return to the original look.

### Frame, crop, resize and describe pictures

The rest of **Picture Format** handles borders, framing, dimensions and accessibility:

- **Picture Styles** and **Picture Border:** apply presets (`simpleFrame`, `thickFrame`, `rounded`, `softEdge` or `shadow`) and set a border color and pixel width.
- **Size** and **Crop:** enter exact `width` and `height` values in points, lock or unlock aspect ratio, scale by percentage, or restore the original size; click **Crop** to trim left, top, right or bottom edges while keeping the visible part in place.
- **Alt Text:** write a short description (or mark the image as decorative) for screen readers.

For positioning, wrapping text around a picture, stacking, aligning and rotating, use **Arrange** (covered in chapter 7).

## Shapes and text boxes

Selecting a shape, connector, text box or drawing canvas opens **Shape Format**.

![Two rounded-rectangle shapes joined by a connector arrow above a callout text box with the Shape Format tab open](figures/shape-format.png "A document page with connected shapes and a text box showing the Shape Format tab")

### Change shapes, style fills and connect objects

- **Insert Shapes:** click **Change Shape** to swap a shape's geometry without losing its text or formatting, or use **Connect Shapes** to glue connector ends (`straightConnector`, `elbowConnector` or `curvedConnector`) to connection sites on shapes so arrows stay attached when shapes move. Plain lines do not glue to shapes.
- **Shape Styles:** set **Shape Fill** (solid color, transparency, or `linear`, `radial`, `rectangular` or `path` gradients), **Shape Outline** (color, width, dash pattern and line cap), and **Shape Effects** (`shadow`, `glow` and `softEdge`), or open the **Format Shape** pane for all controls in one panel.
- **Size, Rotation and Alt Text:** set exact dimensions, degrees of rotation, horizontal/vertical flips and alternative text.

### Format text inside boxes and link text boxes

When a shape or text box holds text, the **Text** group on **Shape Format** adjusts how text flows inside it:

- **Text Direction:** orient text horizontally, rotated `90°`, rotated `270°`, or stacked vertically.
- **Align Text:** anchor text to the top, middle or bottom of the box.
- **Create Link** and **Break Link:** flow overflowing text from one text box into an empty second text box, or break the link so the text stops in the first box.

### Work inside a drawing canvas

When shapes sit inside a **drawing canvas** (**Shape Format** > **Drawing Canvas**), you can manage the whole group cleanly:

- **Fit:** shrinks the canvas frame snugly around its shapes.
- **Expand:** enlarges the canvas right and down to give more room.
- **Scale Drawing:** scales the frame and every member shape together by a factor (`0.1` to `10`).
- **Select Canvas Member:** edit, move, resize, rotate or delete a single shape inside the canvas without ungrouping it.

> **Tip:** Put multi-step diagrams built from shapes and arrows inside a drawing canvas so they move together across page breaks without drifting apart.

## Diagrams and decorative text

WordCraft provides dedicated tools for structured visual diagrams and stylized display headings.

![An arched decorative heading above a four-step process diagram with the Diagram Design tab open](figures/diagrams-decorative.png "A document page showing a multi-step process diagram alongside a decorative text title")

### Edit diagrams and change layouts

Selecting a **Diagram** (inserted from **Insert** > **Illustrations** > **Diagram**) opens its contextual design tab:

1. Click **Text Pane** to show or hide the bulleted outline beside the diagram, and edit items directly.
1. Use **Add Shape** (after an item or below it as a sub-item), **Promote** and **Demote** to change the hierarchy.
1. Click **Change Layout** to switch between `basicList`, `process`, `cycle`, `hierarchy`, `pyramid`, `radial`, `matrix` and `venn` without retyping your text.
1. Use **Change Colors** (`accent1`–`accent6` or `colorful`), **Item Color** (to highlight one specific shape) or **Reset Graphic** (to restore style colors while keeping your items and layout).

### Style and warp decorative text

When decorative text (inserted from **Insert** > **Text** > **Decorative Text**) is selected, **Shape Format** > **Decorative Text Styles** provides four controls:

- **Decorative Text Styles:** choose from eight ready-made presets (`solid`, `outlined`, `hollow`, `gradient`, `shadowed`, `glowing`, `reflected` and `sunset`).
- **Text Fill:** set a solid color, gradient or no fill inside the letters.
- **Text Outline:** set the outline color and point width, or remove the outline.
- **Transform:** warp the text along curves and shapes such as `textArchUp`, `textArchDown`, `textCircle`, `textWave1`, `textSlantUp`, `textInflate`, `textChevron` or `none`.

## Equations

Whenever the caret is inside an equation (inserted via **Insert** > **Symbols** > **Equation** or `Alt+=`), the **Equation** tab appears.

![Two display equations with the quadratic formula focused and the Equation tab open showing Tools, Symbols and Structures](figures/equation-tab.png "A document with a formatted mathematical formula selected and the Equation tab showing Structures, Symbols and Conversions")

### Build formulas with structures, symbols and LaTeX

The **Equation** tab lets you write math either visually with structures or by typing linear or LaTeX syntax:

1. In **Conversions**, pick **Input Format** (`unicode` or `latex`), type your formula (such as `\frac{a}{b} + \sqrt{c}` or `a/b+√c`), and click **Convert** to switch between **Professional** (typeset) and **Linear** form.
1. In **Structures**, insert templates from eleven categories: **Fraction**, **Script**, **Radical**, **Integral**, **Large Operator**, **Bracket**, **Function**, **Accent**, **Limit and Log**, **Operator** and **Matrix**, or pick one of the fourteen built-in formulas in the **Equation Gallery**.
1. In **Symbols**, insert characters from eight sets: **Basic Math**, **Greek Letters**, **Letter-Like Symbols**, **Operators**, **Arrows**, **Negated Relations**, **Scripts** and **Geometry**.
1. In **Tools**, toggle **Normal Text** for words inside an equation, switch between **Display** (centered on its own line) and inline mode, set **Justification** (`centerGroup`, `center`, `left` or `right`), and toggle **Equation Number**.

Note that **Ink Equation** (drawing a formula with a pen or pointer) is only available interactively in the desktop window.

> **Tip:** Press `Space` after typing a linear fraction such as `a/b` or a LaTeX macro such as `\alpha` to build it up into professional form right as you type.

## Charts

Selecting a chart created in WordCraft opens **Chart Design**, where you can change the chart type, update numbers and toggle labels.

![A column chart with title, bottom legend and data labels selected under the Chart Design tab](figures/chart-design.png "A document page showing a chart with title and legend, with the Chart Design tab open")

### Change chart type, data and labels

- **Change Chart Type:** switch between `column`, `columnStacked`, `bar`, `barStacked`, `line`, `area`, `pie`, `doughnut` and `scatter` without re-entering data.
- **Edit Data:** open the chart's data table to edit category names and numeric values for each series.
- **Add Chart Element:** toggle and position **Chart Title**, **Legend** (`right`, `left`, `top`, `bottom` or `none`) and **Data Labels**.

A limit of WordCraft 0.21.0: charts inserted in WordCraft can be edited in **Chart Design**, whereas charts imported from files made in other programs are shown and kept on save, but cannot be edited yet.

## Summary

Contextual tabs appear automatically whenever you work with an object. **Table Design** and **Table Layout** style tables, adjust rows, columns, merges, borders, sorting and formulas. **Picture Format** tunes lighting, colors, effects, borders, cropping and alt text. **Shape Format** styles shapes, connectors, linked text boxes, drawing canvases and **Decorative Text Styles**. The diagram tab restructures and recolors diagrams, **Equation** builds typeset formulas from structures, symbols, Unicode or LaTeX, and **Chart Design** edits chart types, data series, titles, legends and data labels.

The next chapter covers customizing WordCraft, options and connecting AI agents.
