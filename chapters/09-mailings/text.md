# Mailings

The **Mailings** tab lets you send one letter or notice to many people, each with their own name, address and details. It also builds single envelopes and sheets of labels.

The tab has five groups, from left to right: **Create**, **Start Mail Merge**, **Write & Insert Fields**, **Preview Results** and **Finish**. Most commands stay dimmed until you connect a recipient list, except **Envelopes**, **Labels**, **Start Mail Merge** and **Select Recipients**.

> **Note:** In the shortcuts of this chapter, `Ctrl` is the Command key on macOS.

![The Mailings tab of the ribbon showing Create, Start Mail Merge, Write & Insert Fields, Preview Results and Finish](figures/mailings-tab.png "The WordCraft 0.21.0 window in the light theme with the Mailings tab open: Create, Start Mail Merge, Write & Insert Fields, Preview Results and Finish")

## Mail merge

A **mail merge** combines two things: a **main document** (the text that stays the same for everyone) and a **recipient list** (a table of names, addresses or other values). WordCraft fills the placeholders in the main document with one row at a time and creates a merged copy.

### Choose the kind of document

*Start Mail Merge* sets what kind of output the merge produces.

1. Open a new or existing document that holds the shared text.
1. Click **Mailings** > **Start Mail Merge** > **Start Mail Merge**.
1. Choose one of the document kinds:

The choices are:

- **Letters:** places each merged record on its own page, separated by a break.
- **E-mail Messages:** formats the main document as a message body.
- **Envelopes:** prepares an envelope layout for one envelope per recipient.
- **Labels:** prepares a label sheet for merged addresses.
- **Directory:** outputs every record one right after another with no page breaks between them, useful for rosters and catalogs.
- **Normal Word Document:** turns the document back into an ordinary document without a merge type.

> **Tip:** Write the shared body of the letter first, leave clear spots for names and dates, and only then insert merge fields.

## Recipient lists

Before WordCraft can fill in names or filter records, you must connect a list of recipients to the document.

![The Edit Recipient List dialog showing recipient rows, merge-order numbers, filter and sort rules, and the Show only records that will be merged option](figures/recipient-list.png "The Edit Recipient List window in the light theme showing a table of recipients with column headers, checkboxes, Filter and Sort controls")

### Connect a list of recipients

*Select Recipients* loads a table from a CSV, TSV or plain-text file, or from a spreadsheet workbook (`.xlsx`, `.xlsm`, `.xls` or `.ods`). You can also enter or paste rows directly.

1. Click **Mailings** > **Start Mail Merge** > **Select Recipients**.
1. Pick a CSV, TSV, text or spreadsheet file from your computer.
1. If you open a spreadsheet workbook with several sheets, pick the sheet you want to read.
1. Confirm whether the first non-blank row holds the column headers (the field names). If it does not, WordCraft names the columns `Column 1`, `Column 2` and so on.

For plain-text and CSV files, WordCraft detects the text encoding automatically, and lets you switch encoding (such as `UTF-16LE`, `GBK`, `Big5` or `Shift_JIS`) if characters look wrong.

### Edit, filter and sort recipients

*Edit Recipient List* lets you inspect the loaded rows, edit values, filter who receives the mailing and sort the output order.

1. Click **Mailings** > **Start Mail Merge** > **Edit Recipient List**, or press `Alt+Shift+E`.
1. Review the rows and edit any cell if needed.
1. Click **Filter Recipients** to set one or more rules on any field: equal, not equal, less, greater, less or equal, greater or equal, blank, not blank, contains or does not contain. Combine rules with **And** or **Or** (**And** binds tighter).
1. Click **Sort Recipients** to sort by one or more columns, ascending or descending.

Only the records that match your filter rules are used by **Preview Results**, **Finish & Merge** and merged **Labels**, in the sort order you chose.

> **Tip:** Keep column headers short and clear in your spreadsheet, such as `First Name`, `City` and `Balance`. Those exact names appear in your merge menus.

## Fields and rules

Once a recipient list is connected, the **Write & Insert Fields** group turns active so you can place data columns and conditional logic inside the document.

![A letter showing AddressBlock, GreetingLine, First Name and Company merge fields and an IF rule with Mailings > Write & Insert Fields open](figures/merge-fields.png "A document page showing highlighted merge fields such as «First Name», an Address Block and a Greeting Line, with Mailings > Write & Insert Fields visible")

### Insert individual fields, blocks and greetings

Three buttons insert placeholders that pull data from each row:

- **Insert Merge Field** (**Mailings** > **Write & Insert Fields** > **Insert Merge Field**, or `Alt+Shift+F`) inserts a single column at the caret, such as `First Name` or `Balance`.
- **Address Block** inserts a ready-made multi-line name and address block built from the recipient's address columns.
- **Greeting Line** inserts a salutation such as `Dear Ana Silva,`.

### Match fields and highlight placeholders

Two helper tools keep blocks accurate and fields easy to spot while you edit:

- **Match Fields** opens a mapping table that links your spreadsheet's column names (for instance, `GivenName` or `ZIP`) to WordCraft's standard fields (`firstName`, `lastName`, `company`, `address`, `city`, `state`, `postal`, `country` and `title`) so **Address Block** and **Greeting Line** find the right columns.
- **Highlight Merge Fields** toggles shading on every merge field in the document, making placeholders stand out from ordinary typed text.

### Add rules for conditional text

*Rules* inserts fields that decide what text appears, skip records, or print the current record number.

1. Click where the rule belongs in the document.
1. Click **Mailings** > **Write & Insert Fields** > **Rules**.
1. Pick one of the five rules and fill in its options:

The five rules are:

- **IF:** compares a field against a value and inserts the **then** text when true or the **else** text when false (for example, `Paid in full.` when `Balance` is `0`, and `Balance due.` otherwise).
- **SKIPIF:** skips the current recipient completely when the condition matches, moving on to the next row.
- **NEXTIF:** moves to the next recipient within the same document when the condition matches.
- **NEXT:** advances to the next recipient on the same page, useful in directories and label sheets where each document holds multiple records.
- **MERGEREC:** inserts the current record number (`1`, `2`, `3`…).

## Preview and finish

Before you produce dozens or hundreds of merged pages, check how real rows look in the layout and run an error check.

![Preview Results active on a letter showing record 1 filled with recipient data, record navigation controls and Finish & Merge](figures/preview-results.png "The Mailings tab with Preview Results active showing record 1 filled with real recipient data, and the First, Previous, Next, Last, Go to Record and Finish & Merge buttons")

### Preview records and find a recipient

The **Preview Results** group replaces field names with real data from the active recipient list without creating a separate file yet.

1. Click **Mailings** > **Preview Results** > **Preview Results**, or press `Alt+Shift+K`, to turn preview on or off.
1. Step through records with **First Record**, **Previous Record**, **Next Record** and **Last Record**, or type a number in **Go to Record** to jump straight to that row.
1. Click **Find Recipient** and type part of a name or value to jump directly to the matching record.

> **Tip:** Preview both the shortest and the longest names in your list so you catch lines that wrap awkwardly before merging the whole batch.

### Check for errors and finish the merge

The **Finish** group validates the fields and produces the final output.

1. Click **Mailings** > **Finish** > **Check for Errors** to verify that every merge field in the document matches a column in the recipient list and count how many records will merge.
1. Click **Mailings** > **Finish** > **Finish & Merge**, or press `Alt+Shift+N`, to create the merged document. Choose **All** records, the **Current** previewed record only, or a **From / To** range of record numbers.
1. To send the merged output straight to the print dialog, choose **Print Documents** (`Alt+Shift+M`) under **Finish & Merge**. It creates the merged document and opens **Print** for it.

**Check for Errors** reports any unknown field names before you merge, so a typo in a field name does not leave blank spots across all pages.

## Envelopes and labels

You do not need a full mail merge just to print one envelope or a sheet of return-address labels. The **Create** group on the left of **Mailings** builds both directly.

![A formatted Envelope #10 document created from Mailings > Create showing return and delivery addresses](figures/envelopes-labels.png "A document page showing a formatted Envelope #10 or A4 label grid created from Mailings > Create")

### Print or add an envelope

*Envelopes* formats an envelope with a delivery address and an optional return address.

1. Click **Mailings** > **Create** > **Envelopes**.
1. Enter the **Delivery address** and, if needed, the **Return address**.
1. Choose a standard envelope size (**Envelope #10**, **#9**, **Monarch**, **DL**, **C4**, **C5**, **C6** or **B5**), or set a custom **Width** and **Height** in points.
1. Choose whether to create a **New Document** with the envelope or **Add to Document** to place the envelope as the first page of the current document.

### Create a sheet of labels

*Labels* builds a table sized to standard sticky-label sheets so text lines up inside each sticker.

1. Click **Mailings** > **Create** > **Labels**.
1. Type the address or text in the box, or choose to fill one label per selected recipient from your connected recipient list (continuing across as many sheets as needed).
1. Pick a built-in sheet layout (**Letter** 3x10, 2x10, 2x7, 2x5 or 4x20; **A4** 3x7, 2x7, 3x8 or 2x4) or specify custom **Rows** and **Columns**.
1. Choose either **Full page of the same label** or **Single label**, giving its **Row** and **Column** position on the sheet.

> **Tip:** Print a test sheet on plain paper first and hold it behind a label sheet against the light to confirm the alignment before using real stickers.

## Summary

The **Mailings** tab handles both batch documents and single mailings. **Start Mail Merge** sets the output kind (**Letters**, **Directory**, **Envelopes**, **Labels** or **E-mail Messages**), while **Select Recipients** and **Edit Recipient List** (`Alt+Shift+E`) load, filter and sort data from CSV, TSV, text or spreadsheet files. **Write & Insert Fields** adds **Insert Merge Field** (`Alt+Shift+F`), **Address Block**, **Greeting Line**, **Match Fields**, **Highlight Merge Fields** and conditional **Rules** (`IF`, `SKIPIF`, `NEXTIF`, `NEXT`, `MERGEREC`). **Preview Results** (`Alt+Shift+K`) lets you inspect real rows before **Check for Errors** and **Finish & Merge** (`Alt+Shift+N`) produce the merged file, and **Create** builds **Envelopes** and **Labels** on demand.

The next chapter covers the **Review** tab, for spelling, comments, tracked changes and document protection.
