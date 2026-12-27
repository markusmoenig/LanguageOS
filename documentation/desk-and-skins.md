# The Desk, skins and sticky notes

[LanguageOS concept](concept.md) · [Book references](books-and-references.md) · [Running the Desk](guide.md)

A reader should be able to point to a dictionary, a passage and a reminder at the same time. The test for a beautiful Desk is whether it still feels inviting after the reader has covered most of it with work.

## One continuous surface per book

Give every text, dictionary and grammar one heading, one continuous flow of text and its own type size. Use the whole available measure up to a comfortable reading width. Avoid simulated facing pages, duplicate running heads and a center gutter. A thin edge is enough to suggest a book. A reference entry can contain a table without turning the surrounding work into columns.

A second book always means a second independent view. For a parallel study, open the Latin, German and English editions side by side. The reader chooses the width and position of each one. Clicking a word can update several references while a sticky note keeps an earlier definition in view. Longer term, let a reader link editions by verified passage addresses, with independent scrolling available at any time. Similar wording or equal paragraph numbers alone cannot establish correspondence.

## Four skins, one arrangement

| | [Dark Leather](dark-leather.png), [Slate Leather](slate-leather.png) and [Light Oak](light-oak.png) | [Scholar](scholar.png) |
| --- | --- | --- |
| Working surface | Fine leather grain in brown or blue-grey, or warm oak with a horizontal grain | Solid warm neutral, initially `#EAE4D9` |
| Book | Ivory, fine oxblood binding, shallow paper edges, soft contact shadow | Flat off-white reading area, square edges, fine rules |
| Sticky note | Pale straw paper with a paperclip | Muted cream paper with a fine rule and a simple outline paperclip |
| Selection | Quiet amber, legible dark text | Same selection and contrast |
| Annotation | Ink blue type and a margin mark | Typographic note and a margin mark |
| Reference | Reference link flush with the lower-left corner | Same anchor and copy control |

New Desks open on Dark Leather. The [Appearance menu](appearance.png) shows color swatches and saves the selection with the Desk. Scholar is an equal choice for a full day of close reading. Its **Warm**, **Sand** and **Cool** presets affect the space around books. A custom six-digit RGB value lets readers match their surroundings. The menu preserves the chosen Scholar color when changing skins. The text surfaces keep their own contrast.

A future dark Scholar variant should adjust the page, ink, markings and controls together. A dark Desk background alone leaves the text surfaces light. Other possible skins include the richer Scriptorium, a quiet linen surface and a monochrome treatment. None should require a separate layout.

The Desk owns positions, sizes, stacking and the active skin. Each book owns its type size, reading position, history and selection. The document owns its source and personal annotations. Skin code draws materials and paperclips in the rectangles supplied by layout. Changing the skin must leave every byte range, lookup candidate and object position intact.

Keep menus available across the Desk. Put commands that belong to a book on that book. On hover reveal the less frequent actions along its edges. Preserve the source's spelling, structure and punctuation. Keep study marks separate from the text. A handwritten appearance is optional future styling for personal material only.

## Sticky notes in use

A student keeps forgetting the forms of *pars*. They choose *partes*, open **Forms** in the grammar and take a sticky note from the relevant analysis. The sticky note retains its table when the student goes on to read *Belgae*. Multiple cells can match the same spelling. Highlight them all and leave the grammatical interpretation to the reader.

Three kinds of information have different lifetimes.

- A **personal annotation** stays with the exact passage through reflow, zoom, reopening and duplicate views.
- A **sticky note** holds a reminder or a snapshot of useful material. It can stay out for three weeks or disappear after a minute.
- A [**notebook**](guide.md#write-in-a-notebook) keeps longer writing and linked excerpts in searchable chapters. Each chapter is a continuous page of writing. A dropped passage and its live citation move together as the surrounding prose changes. A blue spine distinguishes the window from the printed sources.

A sticky note is a single editable page on the Desk. Creating one places the caret directly on the paper. The notebook and sticky note share an editor, selection gestures, undo and clipboard behavior. Drag selected words from a book, dictionary or grammar onto the paper to insert a quotation with a clickable citation. Keep the quoted words and their source together as one object. Write freely around them. A snapshot of a forms table keeps its rows beneath the editable text.

The margin control on a book table or diagram creates a [linked snapshot](clippings.png). Drag it to a Notebook page to insert it between lines of writing, or to the Desk for a separate sticky note. Click for automatic placement on the Desk. A clipping from a study tool points back to the same book passage as one taken directly from the Reader. Store the layout with the quote so it remains legible when the package is unavailable.

Drag the paperclip or top strip to reposition the note. Drag the lower-right corner to resize or the top edge to change the height while keeping the bottom in place. Text and clipped tables reflow. Long clippings scroll. Forms tables keep enough height for all rows. The note keeps its own Desk position when books move or close. Hover to reveal **×**. A blank note closes immediately. For a note with content, show **Keep** and **Delete** on the note itself. Removing a note leaves its source and annotations intact.

Named stacks and script reminders are further directions.

## Grammar, dictionary and citation

The grammar is a reference volume. It should support chapters, examples, explanations, cross-references and extracted tables. The **Guide** view opens an installed grammar such as Bennett’s *New Latin Grammar*. Browse sections, search the text or jump to a printed section number. The separate [Forms view](forms.png) uses an installed copy of Whitaker’s WORDS. Select a cell to inspect that spelling. The guide is independent of the selected text. A lookup never invents a chapter or a reading-specific explanation.

The [Library](library.png) is a Desk window with its own position, size, search and navigation history. **Library** shows the online catalog. **Local** lists [installed books](book-packages.md), imported texts and drafts. Both keep dictionaries and grammars in separate sections. Each structured edition has a chapter grid on its details page. Click the chapter number in a reader to [jump within that view](chapters.png) without changing the Library’s page.

The current selection’s reference link sits flush against the left and bottom edges of the Desk. Click it to copy the full citation. The installed Latin edition uses the source’s book, chapter and section numbers, including the preface of Book VIII. For an unprepared text use its title, local paragraph or range and the selected words. A short visible label can omit the title while the copied version retains it. These references are local to a snapshot. The [reference design](books-and-references.md) covers traditional numbering, edition identity and sharing across installations.

## Visual checks

1. Open the same selection in each skin at several display scales. Check the book edges, text baselines, paragraph numbers, table and highlighted words. The active passage and all object positions should match.
2. Place a sticky note over a book. Move and resize the book, then close it, change the skin and reopen the session. The note stays at its original Desk position throughout.
3. Compare a short selection with a passage spanning paragraphs on an imported text. Copy the citation and check its paragraph range against the source.
4. Check a small display. Keep the citation, sticky note and reader controls separately reachable in the initial arrangement. Allow deliberate overlap after that.

The early [Light Oak](concepts/minimal-scholar/light-oak.png) and [Scholar](concepts/minimal-scholar/scholar.png) studies explored the same two-page composition. The one-surface decision supersedes that composition. The screenshots at the top of this document come from the Rust renderer. Generated study images supply no text, dictionary data or metadata to the application.
