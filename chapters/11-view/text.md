# View and Outlining

The **View** tab changes how your document is shown on the screen without changing what prints on paper. You can switch between page, draft, reading, outline and Markdown views, zoom in or out, show guides such as the ruler and Navigation Pane, arrange multiple windows, record macros and manage attached templates.

The tab holds nine groups, from left to right: **Views**, **Immersive**, **Page Movement**, **Show**, **Zoom**, **Dark Mode**, **Window**, **Macros** and **Templates**. Switching to **Outline** view also opens a contextual **Outlining** tab for restructuring long documents.

> **Note:** In the shortcuts of this chapter, `Ctrl` is the Command key on macOS.

![The View tab of the ribbon with its groups from left to right](figures/view-tab.png "The WordCraft 0.21.0 window in the light theme with the View tab open showing Views, Immersive, Page Movement, Show, Zoom, Dark Mode, Window, Macros and Templates")

## Views

Different stages of writing call for different views. WordCraft lets you move between layout, reading, outline and plain-source views at any time.

![Read Mode showing the reading bar and clean page columns](figures/read-mode.png "A document open in Read Mode with the top reading bar displaying Column width, Text size, Line spacing, Page color and Navigation Pane, and three page columns")

### Choose a document view

In **View** > **Views**, you can switch between six views:

- **Print Layout** (`Ctrl+Alt+P`): the default view, showing margins, headers, footers and page breaks exactly as they will print.
- **Read Mode:** hides editing toolbars and shows a clean reading bar with **Reading Column Width** (`auto`, `narrow`, `medium`, `wide` or `page`), **Reading Text Size** (`75%` to `150%`), **Reading Line Spacing** (`document`, `1.0`, `1.25`, `1.5` or `2.0`), **Reading Page Color** (`none`, `sepia` or `inverse`) and **Navigation Pane**. Click **Edit Document** to return to Print Layout.
- **Web Layout:** wraps text to fit the window width as one continuous page, without page breaks.
- **Outline** (`Ctrl+Alt+O`): shows headings by level with expand and collapse controls and opens the **Outlining** tab, covered at the end of this chapter.
- **Draft** (`Ctrl+Alt+N`): shows a simplified editing view without page edges, headers or footers so you can focus on text flow.
- **Markdown Source:** switches to a live Markdown source editor for the document.

### Focus, movement and dark mode

Three groups next to **Views** tune comfort while you write or read:

- **Immersive:** **Focus** hides the title bar, ribbon, status bar, panes and ruler, leaving only a slim top bar (`Esc` exits); **Full Screen View** maximizes the pages with a slim search bar; **Immersive Reader** opens a distraction-free reading layout.
- **Page Movement:** switch between **Vertical** scrolling (the default) and **Side to Side** page flipping.
- **Dark Mode** and **Display:** **Switch Modes** toggles document dark mode, **Interface Theme** switches between `light`, `dark` and `system`, **Screen Paper Color** tints the on-screen page (`document`, `green`, `cream` or `gray`), and **Screen Text Smoothing** chooses `system`, `grayscale` or `subpixel` rendering.

> **Tip:** You can also click the **Focus**, **Read Mode**, **Print Layout** and **Web Layout** buttons at the right end of the status bar.

## Zoom

Zooming changes how large the page looks on your monitor without changing the font sizes inside the document.

### Change magnification and page fit

In **View** > **Zoom**, you can choose a preset or set an exact percentage from `10%` to `500%`:

- **Zoom:** opens the Zoom dialog to pick a preset or type any percentage between `10` and `500`.
- **100%:** returns the page to actual size.
- **Zoom In** and **Zoom Out:** step the magnification up or down.
- **One Page:** fits a full page inside the window height.
- **Multiple Pages:** shows two or more pages side by side when the window is wide enough.
- **Page Width:** fills the window width with the text area so horizontal scrolling is not needed.

You can also drag the zoom slider or click the percentage at the right end of the status bar.

## Show

The **Show** group toggles on-screen guides and navigation panels that help you lay out and inspect a document.

![The Navigation Pane showing Headings, Pages and Results beside the page](figures/navigation-pane.png "A document window with Ruler, Gridlines and the Navigation Pane enabled under View > Show, showing Headings, Pages and Results")

### Toggle guides, panes and field codes

Five switches sit in **View** > **Show**:

- **Ruler:** shows or hides the horizontal and vertical rulers around the page (enabled by default).
- **Gridlines:** displays a non-printing alignment grid behind the page to help line up shapes and pictures.
- **Navigation Pane:** opens a side column with **Headings** (click any heading to jump there), **Pages** (page thumbnails) and **Results** (search hits).
- **Hide White Space:** collapses the top and bottom margins and the gap between pages so consecutive pages sit closer together while you edit.
- **Field Codes** (`Alt+F9`): switches dynamic fields—such as page numbers, captions or tables of contents—between their displayed results and their underlying codes.

> **Tip:** Turn on **Field Codes** (`Alt+F9`) when troubleshooting a cross-reference, index entry or table of contents that shows unexpected numbers.

## Windows

When you work across two parts of a long book or compare two open documents, the **Window** group lets you split the view or arrange several windows together.

### Split, arrange and compare windows

1. Click **View** > **Window** > **Split** (`Ctrl+Alt+S`) to divide the current document window into two independent scrolling panes (for example, keeping the outline or references at the top while writing below).
1. Click **New Window** to open a second full window for the same document—edits in either window appear immediately in both.
1. Click **Switch Windows** to jump between open documents and windows.
1. Click **Arrange All** to tile all open document windows on screen.
1. Click **View Side by Side** when two documents are open to place them next to each other, and toggle **Synchronous Scrolling** so both windows scroll together as you read.
1. Press `F11` (**Full Screen**) to expand the WordCraft window across the whole screen.

> **Note:** In WordCraft 0.21.0, **Split** (`Ctrl+Alt+S`) appears on the ribbon, but the split-pane view is not yet implemented in the desktop interface. Use **New Window** together with **Arrange All** or **View Side by Side** to inspect two parts of the same document at once.

### Record macros and manage templates

Two extra groups sit at the right end of **View**:

- **Macros:** click **Record Macro** to capture a sequence of actions under a name (click again to stop), or open **Macros** (`Alt+F8`) to run, define or delete saved macros.
- **Templates:** click **Templates and Add-ins** to attach or detach a template, turn on **Automatically Update Document Styles**, or run **Update Styles from Template**. Click **Organizer** to copy styles between the open document and a template file, or rename custom styles.

## Outlining

**Outline** view turns your document into a collapsible tree of headings and body paragraphs so you can see the whole structure at a glance and reorganize sections without cutting and pasting.

![Outline view with collapsed sections and the Outlining tab open](figures/outlining-tab.png "A document in Outline view showing heading level markers, collapsed subheadings and the Outlining tab with Outline Tools")

### Promote, demote and move sections

Open **View** > **Views** > **Outline** (`Ctrl+Alt+O`) to show the **Outlining** tab. Each heading displays an outline level (`1` to `9`) and a marker you can collapse or drag.

- **Promote to Heading 1:** turns the current heading or paragraph into a top-level **Heading 1**.
- **Promote** and **Demote:** raise or lower a heading by one level (for example, turning **Heading 2** into **Heading 1** or **Heading 3**).
- **Demote to Body Text:** turns a heading back into ordinary body text.
- **Outline Level:** picks an explicit level from `1` to `9` or **Body Text**.
- **Move Up** and **Move Down:** shift a heading or paragraph above or below its neighbor.

### Collapse, expand and filter levels

To focus on the big picture without scrolling through every paragraph, control how much detail **Outline** view displays:

- **Expand** (`Alt+Shift+=`) and **Collapse** (`Alt+Shift+-`) open or hide the subheadings and text under the selected heading (or use **Expand or Collapse Heading**).
- **Select Heading and Content** selects a heading together with all subheadings and body paragraphs inside it.
- **Show Level:** pick **Level 1** through **Level 9** (`Alt+Shift+1` through `Alt+Shift+9`) to hide deeper levels, or click **Show All Levels** (`Alt+Shift+A`).
- **Show First Line Only** (`Alt+Shift+L`): shortens each body paragraph to its first line so long chapters stay compact.
- **Show Text Formatting:** toggles fonts, bold and colors on or off in Outline view without altering the document.
- **Close Outline View:** closes the **Outlining** tab and returns to **Print Layout**.

> **Tip:** Collapse to **Show Level 2** before moving a whole chapter or major section—you see only the main structure and avoid leaving paragraphs behind.

## Summary

The **View** tab controls how WordCraft presents your work on screen. **Views** switches between **Print Layout** (`Ctrl+Alt+P`), **Read Mode**, **Web Layout**, **Outline** (`Ctrl+Alt+O`), **Draft** (`Ctrl+Alt+N`) and **Markdown Source**, supported by **Immersive**, **Page Movement** and **Dark Mode** options. **Zoom** adjusts magnification (`10%`–`500%`) and page fit, **Show** toggles **Ruler**, **Gridlines**, **Navigation Pane**, **Hide White Space** and **Field Codes** (`Alt+F9`), and **Window** manages **Split** (`Ctrl+Alt+S`), **New Window**, **View Side by Side** and **Full Screen** (`F11`), alongside **Macros** (`Alt+F8`) and **Templates**. In **Outline** view, the **Outlining** tab lets you promote, demote, move, expand (`Alt+Shift+=`), collapse (`Alt+Shift+-`) and filter heading levels (`Alt+Shift+1`–`9`, `Alt+Shift+A`).

The next chapter covers working with tables, pictures, shapes, equations and charts in detail.
