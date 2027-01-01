# Using LanguageOS

A local reading desk for working with texts and independent reference books. See the [concept](concept.md) for the longer-term design and the [architecture](architecture.md) for desktop distribution and the online Library.

[Library](discover.png) · [Local](library.png) · [Dark Leather](dark-leather.png) · [Slate Leather](slate-leather.png) · [Light Oak](light-oak.png) · [Scholar](scholar.png) · [Desk design and sticky notes](desk-and-skins.md)

![The Desk with Caesar, a dictionary, grammar, Notebook and sticky note](caesar-desk.png)

## Try it

[Download the desktop preview](https://languageos.org/download). On macOS, open the signed universal DMG and drag LanguageOS into Applications. On Windows or Linux, extract the ZIP into a writable folder and run `languageos.exe` or `./languageos`. The Windows build is unsigned and may show a publisher warning. Keep separate copies of important work during the preview.

To build from source, run `cargo run --locked` in the project directory. The initial build needs the Cargo dependencies. Reading, lookup and annotations work offline.

Use [Account](account.png) at the top right to sign in or create an account. LanguageOS opens the website for verification. Enter the ten characters shown on the Desk to connect it. You can browse, download and study without an account. [Sharing editions](contributing.md) is optional.

The toolbar shows the build version beside **LanguageOS**. Include it with [feedback](https://languageos.org/#feedback).

Click that version or choose **File → What’s New** to open the [news window](news.png). Expand **Library additions** and click a title to see its edition in the Library. If the edition is missing from the catalog and your installed books, the link opens its page on languageos.org. The editor and download headlines also open in your browser.

The window shows the latest saved news immediately. With an online Library it checks for new posts when opened. Use the circular arrow to refresh. News and software updates are separate. Opening the window never installs anything.

A fresh Desk opens **Library → Books** and fetches the [signed Library catalog](https://languageos-library.languageos-library.workers.dev/catalog.json) in the background. Browsing and installing public editions require no account. The Desk keeps the last verified catalog and installed books on this computer. For an entirely offline first run from the checkout, use `LANGUAGEOS_CATALOG="$PWD/data/catalog" cargo run --locked`.

For a first Latin lesson, [start with D’Ooge](#study-latin-for-beginners). For Greek, [study with White](classics.md#study-with-white) or [read John 1 in parallel](ancient-greek.md). For Latin with German explanations, [try the Anfängerkurs](classics.md#try-latin-with-german-explanations). To try parallel reading, follow these steps.

1. Search for **Gallico**, select **De bello Gallico**, inspect the [release](install.png) and click **Install**.
2. Select the indented **Translation · English** link under *De bello Gallico*, install McDevitte’s *The War in Gaul*, then return to the Latin book.
3. In **Library**, open **De bello Gallico** again. Under **Recommended references**, install **Whitaker’s WORDS** and **New Latin Grammar** separately. Use Back to return to Caesar between installs.
4. Choose **Local → Books → De bello Gallico → Study**. Select *Gallia* to look it up on the Desk. Choose the linked English edition on the book’s details page when you want to read in parallel.

### Desktop updates

The [Download page](https://languageos.org/download) lists available builds. The universal Mac app for Apple silicon and Intel uses Sparkle to update the complete signed app. Drag LanguageOS from the disk image into Applications before running it. Choose **File → Check for Updates…** for a manual check.

The portable builds for macOS (Apple silicon and Intel), Linux x64 and Windows x64 check for updates shortly after you open the Desk and every twelve hours while it stays open. Use [**File → Check for Updates…**](updates.png) any time. Builds from source only check when you ask and leave your checkout untouched.

Accept the prompt to download a new version in the background. Wait for the verification message, then quit normally and reopen LanguageOS. The Desk saves first. Keep the extracted application in a folder you can write to. The previous executable stays beside it as `languageos.previous` or `languageos.exe.previous`. If you need to switch back, close LanguageOS, move the new executable aside and remove the `.previous` suffix from the backup. Library packages update separately.

### iPad development build

The iPad host is for local Xcode testing. Open [LanguageOS.xcodeproj](../apple/LanguageOS.xcodeproj), choose a signing team and an iPad running iPadOS 17 or later, then run the LanguageOS scheme. Install the Rust target with `rustup target add aarch64-apple-ios`. For an Apple silicon simulator use `aarch64-apple-ios-sim`. Xcode builds the shared core with the desktop feature disabled. Development builds are updated through Xcode and require a valid provisioning profile.

Landscape gives the Desk the most room. Tap a word for lookup. Swipe or use a trackpad to scroll. A flick coasts to a stop. Touch the Desk to stop it immediately. Hold briefly before dragging to select text. Drag a title to move a window. Tap a text field or notebook page to bring up the keyboard. **Done** hides it. The Desk and installed resources stay in the app’s local storage, independent of any desktop installation.

### Study Latin for Beginners

In **Library → Books**, search for **Latin for Beginners** and install D’Ooge’s course. If you already have the book, choose **Library → Updates** and install version **1.4.1** for the course layouts, tables and diagrams. Select **Local → Books → Latin for Beginners**. **Read** opens the complete text, including its front matter. **Study** creates a separate Desk starting at Lesson I. Choose it again to resume your work.

![A linked quotation from §24 and the exercises for Lesson II](course.png)

1. Click the right chevron in the Reader to turn to Lesson II. Use the chapter label to jump between lessons. The Grammar, Exercises, Footnotes and Lesson words windows follow the lesson at the top of the Reader. Explore other sections freely within a lesson. Some lessons have no footnotes or separate word list.
2. Click *nauta* in §26. **Source** takes you to the original dictionary entry. **Listed in lesson 2** returns you to the vocabulary list. Try *nautae* as well. The index handles headwords, spelling variants and selected forms from the first lessons. Installing Whitaker’s WORDS adds possible Latin headwords for otherwise unmatched forms. The definition still comes from D’Ooge.
3. Search the grammar for **24**. Drag a sentence from the rule into the Notebook, then type your own examples. Click the reference to reopen the rule. The printed exercises are for independent practice.
4. Choose **Study → D’Ooge · English–Latin** and enter *sailor*. The Study menu lists all six course resources. On a compact screen, use it to open the windows that did not fit. **Notes → Notebook** opens a Notebook.
5. Switch back through the **Desk** menu at the upper right. From any Dictionary or Grammar window, use the chevron to choose a D’Ooge source while reading another text. You can find these resources in **Local → Dictionaries** and **Local → Grammars**.

In Lesson III, scroll to **3.3.18** or choose **§33** in Grammar. Compare the English and Latin cases across each row. Click *domin-ae* in the Reader to look up *domina*. Drag a selection to the Notebook to keep a reference. The same table controls work in **§57** for the first declension and **§357** for the sequence of tenses.

![Lesson III with domin-ae selected, the dictionary entry for domina and the same case table in Grammar](tables.png)

In **§66**, follow *domina* and *bona* down the singular and plural columns. Resize the window or change the type size with the two **A** controls. The columns stay aligned. For a wide conjugation table, expand the Reader to give long forms more room.

In **Lesson XXX**, find the arrows at **3.30.62**. Select *dē* beside the downward arrow to look it up. The Desk shows **3.30.68**, the original line of the label. Drag the selection to your Notebook and follow the link back. Try *hic*, *iste* and *ille* in **Lesson LI** at **3.51.22**.

![The preposition diagram with dē selected and its dictionary entry above the declension table in Grammar](diagram.png)

Use the **Desk** menu to create, rename and switch Desks. Each keeps its own windows, reading positions, appearance and sticky notes. Installed books, annotations and notebooks are shared. The interface language applies to all Desks.

To reopen a closed dictionary, choose **Study → D’Ooge · Latin–English**. To start the entire course Desk over, switch to it and choose **Desk → Delete Desk…**. Confirm the deletion, then select the book in **Local → Books** and choose **Study**. Deletion removes that Desk’s windows, positions and sticky notes. The book, annotations and notebooks stay. The new Desk reopens the notebook if it still has the course title. Deleting a Desk takes you back to Main. Main stays protected even if you rename it. **Delete Desk…** appears only on other Desks.

Search the Library for **starter** to find the course and three other Latin readers. See [Structured publications](structured-publications.md) for the design.

### Library

Click **Library** in the menu bar or press **Cmd/Ctrl+L** to open a movable, resizable browser window. It opens horizontally centered. Clicking **Library** again centers it at its current size and height on the Desk. Type to filter the catalog by title, author, language, edition, alias or ID. Select a result for its details and a preview. Back and Forward retrace your steps. Click the overlapping windows in the title bar to open a second Library with independent history.

New browsers open on **Library → Books**. Choose **Dictionaries** or **Grammars** to browse those collections. **Scripts** appears when a script resource is available. Below the tabs, choose **Study** for the subject and **Read in**, **Definitions** or **Explanations** for the language you want to use. Switching between **Library** and **Local** keeps both choices. [See the German examples](classics.md). Each Library window keeps its own filters. A reference can serve any number of books. You can also use it with pasted text.

**Library** groups translations under the original work. Searching for “English” or “McDevitte” keeps the Latin title in view. Each translation has its own download, credits and reading position. **Local** groups installed editions the same way. If you install only a translation, it stays visible on its own until you add the original. Select an indented translation to read it alone, or use the chain link on the original’s details page to read both together.

**Read** or Enter returns to an existing reader when possible. **New reader** or Shift+Enter opens a separate view. The Library stays on the Desk. With the Library active, **Cmd/Ctrl+L** returns to the catalog, and Escape clears a filter or goes back.

For a structured edition, choose a starting chapter on its details page. While reading, click the chapter number in the heading to [jump directly](chapters.png) or use the chevrons or Page Up and Page Down. *De bello Gallico* scrolls continuously through all eight books. The margin and citations preserve the source numbering, including Hirtius’s preface at 8.0.

**Local** lists installed resources, registered folders and private drafts. **Library** searches the cached catalog. **Updates** shows newer versions of your installed releases. Select a release to compare versions and update. If an update fails, the installed version stays available. **Cmd/Ctrl+R** refreshes the catalog and local folders.

Use **Local → Add package…** to register an editable source folder in place. See [Resource packages and catalog tools](book-packages.md) for the format, signing, installation and local HTTP testing. Books load from disk at runtime. The [Perseus edition](../data/library/gallic-war.losbook/README.md) is credited to the Perseus Digital Library, Tufts University, under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

### Try parallel reading

Choose **Local → Books → De bello Gallico**, optionally select a chapter, then click the chain row **English · W. A. McDevitte · The War in Gaul**. This opens the [two readers together](parallel.png). Scroll either reader or click a section number in either margin. Corresponding sections start at the same height, even if you change the font size in just one reader. Try 1.1.2, where two English sentences share one Latin section.

The blue numbers in the [English edition](../data/library/gallic-war.mcdevitte.losbook/README.md) show estimated matches to the Latin across all eight books and the preface. English citations still use book and chapter. Click the chain in the English reader to unlink it and return to the original paragraphs.

To [correct a section break](marker.png), drag the blue number in the translation margin onto the word that should start the section. A blue line previews the break. Release to realign both readers or press Escape to cancel. A small dot marks a personal correction. With the translation active, use **Study → Undo section move** or **Cmd/Ctrl+Z** to undo the latest move, even after reopening the Desk.

You can move a break earlier or later between the neighboring markers. Chapter starts and the Latin numbering stay fixed. A range such as 1.29.2–3 moves as a unit. Your Desk saves corrections privately alongside your notes. The installed package and quotations stay unchanged.

### Write and translate

- **File → New book…** or **Local → Books → New book…** creates a text, grammar, script reference or dictionary. Use Tab to move between fields. A local text draft needs a title and language. Import UTF-8 prose with blank lines between paragraphs, numbered TSV sections or a dictionary TSV. **Prepare book…** in a plain text’s details makes an editable copy.
- Select **Local → Books → De bello Gallico → Translate…**, enter the target language and choose **Save draft**. You can also use **File → Create translation…** with a reader open. Click **Write…** or a margin reference to [edit a passage](translation.png). Enter saves. **Save & next** continues. Escape discards the current edit. Click a reference again to revise a passage. On an unnumbered original draft use the footer **+** to append a paragraph.
- An edition’s Library page lists related editions. Click one to open the pair side by side. Readers with matching schemes follow each other by passage. Toggle the chain in each reader footer to join or leave linked navigation. A red chain indicates an unmapped passage. Hover over a control for [help](hover-help.png).
- **Edit / share…** in a local draft’s details opens its [rights and edition settings](rights.png). On the [Share tab](share.png), **Submit for review** sends a finished Community edition to an editor. **Export package** writes a readable folder on this computer. All written passages including unfinished drafts go into that folder. Annotations, empty passages and the source book of a translation stay out. Review the [publishing design](publishing.md) before preparing a release.

### Read and compare

- **Appearance → Interface language** changes the menus, buttons and hover help. English, Deutsch and Latīna are available. You can work with texts and references in several languages on the same Desk. The language filter inside the Library only narrows its results.
- Choose [**Appearance**](appearance.png) to switch between Dark Leather, Slate Leather, Light Oak and Scholar. New Desks start with Dark Leather. Your Desk remembers its last choice. Choose Warm, Sand, Cool or Custom for the Scholar background. Enter six hex digits with an optional leading #. Warm restores the default.
- **File → Open text…** (Cmd/Ctrl+O) reads a UTF-8 file. **Read from clipboard** (Cmd/Ctrl+V) imports a passage. Reopen stored texts from **Local → Books**. Each view is one continuous surface. Click the overlapping windows in the running head to open another view.
- Hover over a book for controls. Drag the heading to move it, resize at the lower right and adjust type size in the reader footer or reference heading. The reader's corner brackets toggle Focus. Use **Window** to bring a covered book forward.
- Click a word or use the arrow keys. The dictionary and Forms look it up. You can search a reference or browse its history. The next word you select updates the lookup. Guide stays on the section you opened.
- Open [**Study → Dictionary**](study.png) or **Study → Grammar**. The chevron beside the title lets you switch installed resources in this window or find more in the Library. Click the overlapping windows to open a second copy with its own history.
- Click the [search field](search.png) in Dictionary, Guide or Forms. Type to replace the selection, or click again to position the cursor. Enter or the magnifying glass submits the search. Escape or clicking elsewhere cancels an unfinished edit.
- In **Guide**, enter *222A* to jump to that section. Try *ablative absolute* for [matching sections](topics.png). Headings appear first, followed by matches in the text with short excerpts. Choose a result to read it or click × to return to the previous section. The chevron opens the full contents.
- In **Forms**, look up *amabat*. Click *imperfect* in the analysis to search the installed grammar. With Bennett, the first result is §260. Choose **Forms** again to return to the lookup. These links search for the English grammatical terms displayed by WORDS. Results depend on the wording of the installed grammar.
- With WORDS installed, choose [**Forms**](forms.png) for declensions and conjugations. Highlighted cells show every matching spelling in the table. Click a form to look it up.
- Drag to select a passage. The reference link at the lower-left corner of the Desk and **Study → Copy reference** copy the title, source reference or local paragraph range, and quoted words. Cmd/Ctrl+C copies only the selection.
- Choose **Notes → Annotate selection…**, the pencil or Cmd/Ctrl+N to annotate. **Notes → Next annotation** cycles through annotations in the most recent reader. Enter saves and Escape cancels. Click a margin mark to reopen a note. All views of that document share annotations.

### Write in a notebook

Open **Notes → Notebook** and start typing on the page. Each chapter is one continuous document. Press Enter for a new paragraph. Click anywhere in your writing to revise it. Your changes save locally as you work.

![A continuous chapter with writing around linked quotations](notebook.png)

To insert a **whole table or diagram**, hover over it in the Reader or Grammar and drag the folded page icon in its left margin onto an open Notebook page. The blue outline shows the destination and a red mark shows where the clipping will go. Release there, or press Escape to cancel. Dropping on the Desk creates a separate sticky note.

![Notebook with a diagram and a noun and adjective table, beside a sticky showing every singular and plural row from §66](notebook-clippings.png)

The layout and its blue source link move together. Write above or below them, copy them into another chapter or undo the insertion. A saved clipping stays readable without the book. With the book installed, click its link to reopen the original passage.

- Use the notebook title to create, name or switch notebooks. The chapter menu below it does the same for chapters. The overlapping windows button opens an independent view. Windows showing the same chapter share its text.
- Drag to select text or hold Shift while moving the caret. Use Cmd/Ctrl+A, C, X and V to select all, copy, cut and paste. Undo with Cmd/Ctrl+Z and redo with Cmd/Ctrl+Shift+Z. Undo history lasts for the current session.
- Select words in a book, dictionary or grammar and [drag the highlight to the insertion mark](drag-reference.png) on the notebook page. You can also drag a form directly from a table. After a drop into a notebook or sticky note, the blue selection in the dictionary or grammar clears. The reader keeps its yellow highlight. Each quotation includes a blue link. Keep writing above or below it.
- To quote at the last caret position, use **Notes → Quote in notebook** or **Cmd/Ctrl+Shift+N** with the source window active. This targets the frontmost notebook or opens one.
- Click the blue reference to reopen the source with the original selection highlighted. The quotation stays readable if its source is unavailable. A quotation and its reference form one object. You can remove them together with Backspace or Delete. Copy a quotation into a sticky note or another chapter to keep the link. Other apps receive the quotation and its source label as plain text.
- Press Cmd/Ctrl+F or click the search field to look across all chapters, including quotations and references. Press Enter, then click a match to go to the passage. Clear the search with **×** or Escape.

### Keep a sticky note

Choose [**Notes → New sticky note**](notes.png) and start typing on the paper. Each note is one continuous page. Click to place the caret, drag to select and press Enter for a new paragraph. The same cut, copy, paste and undo shortcuts work here as in a notebook. Changes save as you write. Press Escape or click away to finish.

![A sticky note with a linked quotation from Caesar between two lines of writing](sticky-writing.png)

Select text in a book, dictionary or grammar. Drag the selection to the insertion mark on the note or choose **Notes → Sticky note from selection** to give it a note of its own. Click the blue reference to reopen the original passage. You can keep multiple quotations on one note and write between them.

You can also copy a selection or the Desk reference and paste it onto the paper. LanguageOS keeps links for the last copy made in this session while the clipboard text still matches. Other text pastes as ordinary, editable writing.

To keep a **whole table or diagram**, hover over it in the Reader or Grammar. Drag the folded page icon in its left margin to the Desk. A preview follows your pointer. Release to place the note, press Escape to cancel or click the icon once for automatic placement. Dragging selected words still quotes just those words.

![The diagram from §179 and the declension from §66 on separate sticky notes](clippings.png)

Write above or below the clipping. Resize the note to reflow the columns and scroll to see longer tables. The blue reference opens the original passage in the Reader. The snapshot stays readable even if you remove the book. This works with any [book package that defines its tables or diagrams](book-packages.md#tables). Plain text alone has no table boundaries.

Hover over a dictionary or grammar to reveal the [title bar controls](reference.png). The small and large **A** change the type size in that window. Click the page with the folded corner between the dividers to make a sticky note in one click. It copies the top entry, the current grammar section or a table with the matching forms highlighted. If there are several results, use the note button beside another entry to copy that one. Further lookups leave your notes unchanged.

Drag the paperclip or the top strip to move a [sticky note](sticky.png). It stays where you put it when you move or close the book. Drag the lower-right corner to resize it or pull the top edge upward to make room near the bottom of the Desk. Text wraps to the new width. Scroll to read longer notes. On a note created from **Forms**, write above the fixed forms table.

Hover and click **×**. A blank note closes immediately. For a note with content, choose **Keep** or **Delete** on the top strip. Deleting the note leaves the source and its annotations intact.

## What is stored

This prototype keeps a local, unencrypted JSON session including editable drafts, imported text snapshots, annotations, tool history, interface language, skin, Scholar color, sticky notes, notebooks and open books. On macOS it lives in `~/Library/Application Support/org.LanguageOS.LanguageOS/desks.json`. This build starts a fresh session and leaves previous prototype files untouched. An unreadable session is preserved. Use one instance at a time. Closing a window keeps its imported text in the session.

Installed package text stays in the package. A draft remains in the session after export. Editing an earlier passage shifts later notes with their text. A passage containing an annotation is protected from text edits while that annotation exists. The session stores its edition key, reading positions and annotations. Each annotation uses an exact UTF-8 byte range in a specific text. Reopening identical text with the same title reuses its notes. Changed text becomes a separate snapshot. No automated migration between editions is attempted.

## Current scope

- Latin lookup uses the [original WORDS data and licence](../data/library/whitaker.losbook/README.md). The [Rust reader](../src/latin.rs) indexes stems and joins them to a subset of inflections, plus entries from the irregular forms file. Lookup folds case, macrons and j/i. This is a partial implementation. Some forms, spellings and enclitics are missed, and some matches may be spurious. Tables show common endings. Results are candidates, with no sentence-level interpretation or generated explanations.
- Latin and polytonic Greek can share a Desk. Greek uses bundled Gentium Plus. Swash shapes mixed scripts with installed fonts. Reader lines use bidirectional ordering and ICU segments Japanese, Chinese and Thai. Test your fonts and edition before sharing. Right-to-left editing, very long words and large documents still need work. Basic Desk commands have English, German and Latin labels. Reference content remains in English. The annotation editor is single-line and uses keyboard navigation.
- The new authoring forms use English labels. Button help follows the Desk language. TSV dictionaries can index headwords and inflected forms. Submit Community editions from the Share tab or through the [contributor website](contributing.md). Paid editions remain future work.
- The desktop build runs on macOS with Metal. The Windows and Linux graphical interfaces still need hands-on testing. See [font loading](../src/paint.rs) for local system font requirements. The iPad development host uses the shared Rust library without winit through a Swift bridge. EPUB support remains future work.

## Capture the README screenshots

Run `cargo test --locked --lib render_readme -- --ignored` with a graphics adapter. LanguageOS draws the Desk directly into offscreen textures. The laptop display size and scale have no effect. This uses a sample session and leaves your own Desk untouched.

The Caesar and D’Ooge overviews and the diagram example use a 1920 × 1080 Desk at 2× scale. The three detail views use a 1280 × 820 Desk at 3× scale to keep the text easy to read when the image is reduced. Those six PNGs are 3840 pixels wide. The table example uses a 1280 × 820 Desk at 2× scale. The sticky note and Notebook clipping examples each use a 1440 × 900 Desk at 2× scale. The test checks that each window and sticky note fits on the Desk with room between them.

For the Lesson 76 reading view use `LOS_SHOT=white` with `render_readme` and save `target/white.png` as `documentation/white-watchword.png`. The German Library example uses `LOS_SHOT=german` with `render_desk`.

The Greek parallel reading uses a 1440 × 900 Desk at 2× scale. Set `LOS_SHOT=john` to render this view alone.

Review `john.png`, `notebook-clippings.png`, `clippings.png`, `diagram.png`, `tables.png`, `course.png`, `caesar-desk.png`, `drag-reference.png`, `sticky-scholar.png` and `parallel.png` in `target/` at full size and at README width. Copy the approved images into `documentation/` under the same names. The [screenshot test](../src/gpu.rs) sets the resolution and theme. The [Desk examples](../src/desk/author_tests.rs) set the window positions and demonstrate the reading interactions.

## Verify

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --lib --no-default-features --locked
cargo test --lib downloads_signed_catalog --locked -- --ignored
cargo test --lib live_ --locked -- --ignored
cargo test --lib render_desk --locked -- --ignored
```

The first download test uses a temporary loopback port. The four live tests start with empty temporary Libraries. They install D’Ooge’s course, both Caesar editions, the Greek New Testament with Dodson and both translations and the Latin reference packages over HTTPS, exercise parallel reading, search and inflection tables, then reopen saved Desks offline. The last test uses a graphics adapter to write previews of all four skins under `target/` at 100%, 125% and 200% display scaling.
