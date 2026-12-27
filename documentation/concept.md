# LanguageOS

*An open-source workbench for human languages.*

**Concept and design direction · [Current prototype](guide.md)**

> You should be able to spend twenty minutes following a single word through three books and return to the sentence you left without having to find it again.

[The Desk](#the-desk) · [Visual design](#beauty-in-everyday-use) · [Learning tools](#learning-by-following-a-question) · [Rendering](#drawing-languageos) · [Architecture](#the-enduring-parts-of-the-system) · [Milestones](#how-we-will-know-it-works)

## A morning at the Desk

You open LanguageOS. Caesar is still open on the left. A grammar lies underneath, open at the ablative absolute. Yesterday you left a question in the margin. The dictionary beside the book still shows the word you were thinking about when you stopped.

This morning you open a second edition and a German translation. You move the grammar a little to the right so that a particular example remains visible. You select a word in Caesar. The Latin–German dictionary turns to its entry. Yesterday’s English definition is still on a sticky note beside the text.

You drag the sentence into your notebook, add a few words of your own and go back to reading. When you close LanguageOS, you leave everything on the Desk.

That is the experience to build.

Reading a book is largely linear. Learning a language involves constant little departures from the page. A physical desk makes those departures easy because several books can stay open at once. A digital desk can also make them talk to one another and remember where every discovery came from.

LanguageOS runs as an application on the user's computer. The name describes how much of the working environment belongs to the reader. They choose the books, arrange the tools, decide which ones communicate and keep the results. There is no prescribed order of study, account requirement, daily quota or compulsory review.

## The Desk

**Desk** is the name people see in the interface. A Desk is a persistent place to work. A reader might have one for Latin, one for Ancient Greek and one just for the *Odyssey*. A comparative study can bring several languages together on the same Desk.

| Object | What it means |
| --- | --- |
| **Library** | The collection shared across Desks. A book lives here once and can appear in many places. |
| **Desk** | A named arrangement of objects, open windows, connections, appearance and language preferences. |
| **Drawer** | A spatial container for arranging books, tools, notes and shortcuts. Opening it reveals the arrangement the reader left inside. |
| **Book** | A work in a particular edition. Readers, dictionaries, grammars and commentaries can all be browsed as books. |
| **Tool** | A way to investigate material, such as Script, a morphology inspector or a search across texts. |
| **Sticky note** | A movable reminder, quotation, dictionary entry or grammar extract that stays wherever you leave it on the Desk. |
| **Notebook** | The reader's own writing, questions, excerpts and links back into the Library. |
| **Window** | One view of an object. Closing a window leaves the object intact. |

### Give every book as much room as the reader wants

Each book uses a single continuous surface with one running head. Keep the width available for reading, with no facing pages or center gutter. Three original texts may sit side by side. The same grammar may be open five times at different chapters. Every window keeps its own position, size, page, zoom, selection and links. Editing a shared note updates its contents everywhere without moving anyone's view.

Windows can overlap, snap together, resize, minimize and fill the display. A single **Focus** command lets one book occupy the screen. Invoke it again to recover the exact arrangement. Keep a searchable list of open windows and keyboard commands for switching, moving and resizing. Someone who prefers a tidy tiled arrangement should be as comfortable as someone who remembers a book by the corner peeking out from under another.

Start with an inviting, ready-to-use Latin Desk and offer an empty one alongside it. There is no permanent master reader, fixed sidebar or limit of one window per tool. Layout presets are starting points the reader can change freely.

Remember the arrangement per display. If a monitor disappears, bring stranded windows into reach and preserve the larger layout for its return. On small screens, keep the same books and links accessible through a switcher or tabs.

### Tools manage their own work

Keep related commands together and separate groups with a fine rule. **File** opens and creates texts. **Study** opens dictionaries and grammars and copies quotations or references. **Notes** separates passage annotations from movable sticky notes. **Window** lists open views and offers an explicit command to arrange them. **Library** opens the browser directly.

**Appearance** controls the Desk surface and interface language. The menu language is independent of each text’s language, the language of a reference work and the filters in each Library window. A reader can use German menus while studying Greek and looking up words in a Greek–English dictionary.

Each dictionary and grammar reference has its own search field, history and type size. Two sizes of A control the type. Fine dividers separate these controls from the sticky note button and the window controls. Overlapping windows open a second copy. After a manual lookup, the next selection updates the dictionary and Forms. Guide stays on its section. The Desk manages placement and connections. A tool can be used entirely on its own.

### Let the reader decide what moves

| State | When the reader selects another word |
| --- | --- |
| **Independent** | The window stays where the reader put it. Search, browse or drop a selection here directly. |
| **Following** | The window responds to selections from its chosen source. Its running head identifies that source. |
| **Sticky note** | A copy of a definition, section or table stays on the Desk while the reference follows new selections. |

One reader can drive two dictionaries, a grammar and a translation. A second reader can drive a different set. Opening a new book never silently redirects an existing link. A small link control in the running head offers a source picker. Dragging between running heads can provide the same operation directly. Show connection lines only while inspecting or editing links.

Click a word for a quick lookup. Drag it to a particular dictionary for a deliberate, one-time lookup. Drag a passage into a notebook to quote it with its citation. Show what the target will do before the drop. Provide the same actions through a keyboard-accessible menu. The source text stays intact.

## Beauty in everyday use

**The most important visual test is a crowded Desk after an hour of reading.** It should still be obvious where to look, what belongs together and which window will respond. An attractive empty desktop is only the beginning.

The spatial freedom of early systems such as Amiga Workbench is an inspiration. LanguageOS should develop its own visual identity around books, typography and the quiet familiarity of a private study.

### Leather, Light Oak and Scholar

**The Desk owns the arrangement, each object owns its behavior and the skin owns the drawing.** See [The Desk, skins and sticky notes](desk-and-skins.md) for the detailed decisions, screenshots and visual checks.

Dark Leather, Slate Leather and Light Oak share slim bindings, ivory pages and quiet shadows. The Desk underneath can be warm brown leather, blue-grey leather or wood. Scholar gives the same objects flat surfaces, fine rules and a configurable warm background. All prioritize compact typography and preserve the reader’s arrangement, annotations and reference history. Switching skins should feel as immediate as changing the light.

Keep the visual character in the working surface and the edges of objects. The reader preserves the source’s words, paragraph breaks and any original illustrations. A grammar is a navigable book of explanations and examples. Pulling out a declension table creates a sticky note that can remain in sight while the reader turns elsewhere. Sticky notes can also hold personal reminders, quotations or dictionary entries. They may stay loose or move with a book.

Let readers adjust typefaces per script, size, line spacing, measure, margins, control density, contrast and colors. A book may keep its own typography across Desks. Offer sensible defaults, previews and a simple way back to the theme. Preserve visible focus, legible controls and non-color cues in every theme. Keep motion sparse and respect reduced-motion preferences.

## Learning by following a question

### A dictionary is a place you can browse

A lookup opens the relevant entry in its surroundings. A grammar opens at the relevant section, with the preceding explanation and the next example within reach. The reader can turn the page, follow a cross-reference, save the result as a sticky note or open another copy. A compact answer is useful, and there should always be a path into the underlying source when one is available.

### Begin with an unprepared text

Use an ordinary document as the test. Paste a paragraph the developers have never seen. Reading, lookup and annotation must work with no lesson file, AI-generated metadata or prepared answers. The text owns the spelling and punctuation. A reference receives the selected form, looks in its own resources and identifies its source. Unknown words remain available for selection and annotation.

In Caesar's *in partes tres*, selecting *partes* leads to *pars, partis*. The written form can be nominative, accusative or vocative plural. A dictionary can give the senses and a morphology tool can show the alternatives. Deciding why the accusative fits here is a separate act of reading. The Desk must never present a prewritten answer keyed to a particular word position as the result of a lookup.

### From a form to its use in a passage

A grammar can explain the range of uses of the imperfect. An editor can explain why a particular author chose it in a particular line. The Desk lets the reader follow the term from Forms into a grammar and return to the original lookup.

A future commentary package could attach an attributed explanation to an edition and a range of words. For *in partes tres*, a teacher might select the whole phrase, explain how *in* governs the accusative here and link directly to the relevant section of a grammar. Readers could add their own links in the margin or compare two commentators. The edition stays readable on its own. A reader should always be able to see who proposed an interpretation and which passage it addresses.

### Write in the margin

Select a word or drag over a phrase. Attach a personal observation, translation or question to that occurrence. Leave a subtle underline and a margin mark. Reopen the note directly from the page, edit it, remove it or move to the next annotation. A second view of the same edition shares these marks while keeping its own reading position and type size.

An annotation belongs to a precise passage. A notebook can bring together thoughts from different books. Neither replaces the other. Store the original text, the reader's annotations and any external editorial material separately. Changing type size or moving a window must leave the same words marked. A revised edition needs its own identity and a careful review of any proposed transfer.

### Script stays open beside the book

**Script** is a first-class window. A beginner should be able to leave it open for weeks. It begins as a stable reference chart. Selecting a word in a linked book highlights its components in place. Selecting a sign in the chart can reveal examples in the current passage. A detail area enlarges the selected form without rearranging the chart.

For Ancient Greek, keep upper- and lowercase pairs visible, including both lowercase forms of sigma. Selecting a vowel with several marks can reveal its base letter, accent and breathing while preserving its printed form. For Thai, show how consonants, vowels and tone marks work together in the selected syllable. Give the reader a way to compare printed and handwritten forms.

The language package decides what is useful to explore. A chart, searchable catalogue, enlarged sign, construction diagram or manuscript detail may all belong here.

| Future Desk | What Script might show |
| --- | --- |
| Japanese | Kana, kanji components, readings and examples from the open text |
| Egyptian | A sign catalogue and grouped hieroglyphs beside an inscription, transcription and translation |
| Sumerian | Cuneiform signs, variant forms and possible readings linked to a tablet image |
| Sanskrit | Devanagari vowel signs and the composition of conjuncts |
| Old Norse | Runic forms and transliteration beside a source image |

Keep language, writing system and edition distinct. A single language may be read in several scripts. A single script may serve several languages. One visible sign can involve several encoded characters, and a learner may want to inspect both the group and its parts.

### The Desk can speak the language

Localize the entire interface from the first widget, including menus, tooltips, keyboard help, errors and accessibility labels. Provide three independent choices.

| Preference | Example | Scope |
| --- | --- | --- |
| Interface language | German | Application default with a per-Desk override |
| Study language | Latin | Desk default, refined by each document and passage |
| Explanation language | English | Preferred language for definitions and teaching material, overridable per tool |

Switching the interface to Latin could turn *Library* into *Bibliotheca* and *Book* into *Liber*. A reader could keep two dictionaries open, one explaining Latin in German and another entirely in Latin. Dictionary content comes from the chosen edition. Changing a menu language leaves that edition untouched.

Offer optional bilingual labels on hover or keyboard focus and an easy way to restore a familiar interface language. Fall back gracefully when a translation is missing. Store translations in contributor-editable resources. Allow for longer labels, different writing directions and script-specific fonts.

### A personal history of reading

Start a search from a dictionary headword. Ask for that precise spelling, for its inflected forms, or just for passages in books already on this Desk. A line of context on either side of each result makes comparison possible. Keep uncertain matches identifiable. Opening a result in a new window preserves the passage that prompted the question.

An entry can show where the reader encountered a word before, including its original form, sense, surrounding sentence, date and the reader's notes. A click returns to the actual passage. Let people decide what to remember, edit or forget. A saved encounter can later become an optional review item.

Keep quotations separate from commentary. An excerpt retains its edition, passage, range and enough surrounding text to help recover it. When an edition changes and the location becomes uncertain, show the original quotation and ask the reader to resolve it. Never silently attach a note to a different sentence.

## Drawing LanguageOS

**Rust, a custom widget and drawing layer, Swash for text, and wgpu for GPU presentation and composition** are the starting decisions. LanguageOS owns the look and behavior of its controls. Libraries can supply specialized rendering techniques behind that interface. The choice of vector rasterizer remains open.

### One Rust application, two hosts

Follow the architecture of Ultimate RPG and Eldiron: First Light. Rust owns the Desk, internal windows, widgets, text layout, language tools, persistence and rendering. The host supplies the native window, display surface, events and operating-system services. Both hosts run the same application and draw the same pages.

| Host | Responsibility |
| --- | --- |
| **Standalone Rust** | Cargo builds the cross-platform desktop executable for macOS, Windows and Linux. winit owns the event loop and native window. Rust creates the wgpu surface from that window. |
| **Optional Xcode project** | A thin Swift host for macOS and iPadOS owns the native view and its `CAMetalLayer`. Xcode builds and links the Rust static library for the selected destination, handles app resources, signing and entitlements, and produces the distributable app. |

Keep winit behind the desktop build feature from day one. The Xcode build calls the library through a small C ABI and an opaque session handle. Swift passes a borrowed pointer to its Metal layer. Rust creates the wgpu surface from that layer and enters the same renderer initialization used by the standalone host. Swift keeps the layer alive until Rust releases the surface. Stop pending draws before detaching a view or destroying a session.

The bridge carries drawable size in pixels, display scale, input, lifecycle events and redraw requests. Keep input coordinates in logical units and apply scale once. Support marked text and composition as well as committed text, so the system keyboard can work inside a Rust-drawn notebook. The host also connects native file pickers, clipboard and accessibility services. Background work can wake an idle host when a result is ready.

Use macOS to exercise both paths early. Open the same reference Desk in each build and compare type, selection and pointer positions at the same scale. Test resizing, display changes, text composition and closing with a pending redraw before extending the Apple host to iPad.

### One drawing language for the whole Desk

A widget lays out content, handles input, exposes its meaning to accessibility tools and describes what to draw. A small drawing API should cover filled and stroked paths, rectangles, rounded corners, rules, images, icons, text runs, rich paragraphs, clips, transforms, opacity and shadows. Keep the paint order explicit so overlapping windows, selections and menus behave predictably.

Build the first controls in the context of a real book. Start with a running head that doubles as a drag handle, page edges, a scrollbar, link and sticky note controls, menus, selection, a search field and a list of results. Establish shared spacing, stroke weights, corner radii, typography and interaction states. A compact control still needs a comfortable hit target and a keyboard equivalent.

A custom interface carries responsibility for keyboard traversal, platform accessibility, clipboard behavior, input methods and composition, text editing and display scaling. Exercise those paths through both hosts before multiplying widgets.

### Typography is part of the data model

Keep the original spelling, macrons, punctuation and combining marks. Store search normalization separately. A note points into the original edition even after a font change, a window resize or a new analysis of the passage.

1. Resolve paragraphs into runs by style, writing system, language, direction and font coverage. Choose fallback fonts that preserve complete clusters wherever possible.
2. Use [Swash shaping](https://docs.rs/swash/latest/swash/shape/) to turn runs into positioned glyphs. Retain the relationship between source ranges, glyph clusters and their visual positions through line breaking and bidirectional layout.
3. Use [Swash scaling and rasterization](https://docs.rs/swash/latest/swash/scale/) for glyph images. Cache them at the relevant physical size, font settings and fractional position. Bound the cache and refresh it when the display scale changes.
4. Use the same layout for drawing, hit testing, caret movement, selection, annotations and Script. A word lookup must recover the exact source text the reader sees. Allow inspection of meaningful parts of a cluster without breaking normal cursor movement.

Leave a place for specialized layout. For example, [Unicode's Egyptian hieroglyph format controls](https://unicode.org/versions/Unicode17.0.0/core-spec/chapter-11/) describe signs arranged within rectangular groups called quadrats. Test a capable font and shaping path before assuming a line of glyphs will reproduce a particular inscription. Preserve a path back to the source image.

### Antialiasing is a design requirement

A fine serif, the diagonal of a pen icon and the edge of a rounded window all deserve care. Evaluate the result at ordinary reading size, in motion and at rest. A sample count alone cannot establish quality.

[Zeno](https://github.com/dfrg/zeno), from the developer of [Swash](https://github.com/dfrg/swash), is a useful visual reference. It can rasterize filled and stroked paths into [antialiased masks](https://docs.rs/zeno/latest/zeno/). A CPU-generated mask for a reusable icon can live in a GPU texture atlas. Moving its window then reuses the mask. There is no need to rasterize an entire Desk on the CPU each frame.

Compare these approaches using the same drawing commands and artwork.

| Drawing task | First approach to evaluate | What to inspect |
| --- | --- | --- |
| Small type and diacritics | Swash glyph masks with grayscale coverage, cached at display resolution | Open counters, consistent stem weight, distinct adjacent marks |
| Rules, frames and rounded controls | GPU primitives with analytic edge coverage and deliberate pixel alignment for hairlines | Even edges and smooth corners at fractional scale |
| Repeated vector icons | Zeno masks cached by size and style, tinted during composition | Thin diagonals, joins, tiny holes and consistent weight |
| Complex paths that change frequently | Compare a GPU path renderer such as [Vello](https://github.com/linebender/vello) with the mask approach | Curves, intersections, clipping, latency and upload cost |
| Overlapping windows | Premultiplied alpha, consistent color handling and tightly bounded shadows | Clean silhouettes on light and dark surfaces without fringes |

Keep text positions fractional where the type requires it. Align a one-device-pixel rule intentionally without rounding every glyph advance. Avoid enlarging a low-resolution page image during normal reading. Redraw sharp text at the new scale. Check smoothing against both pale paper and dark themes. A full-screen blur would compromise the type.

Retain reusable layout and drawing results. Redraw in response to change. Scrolling one book should leave unrelated books alone, dragging a window should reuse its contents, and an idle Desk should have no continuous animation loop. Measure frame time, cache size, uploads and idle activity alongside image quality.

### The reference Desk for visual review

Build one repeatable scene before settling the drawing backend. Use the same scene for screenshots and interactive review.

- Open three overlapping source windows with Latin macrons, polytonic Greek and stacked Thai marks. Leave a narrow strip of one page visible. Put a dictionary, a sticky note and a small toolbar icon in the remaining space.
- Include a focused search field, a selected word, a hairline table, a curved icon, an open menu and a shadow crossing a page. Check that the selection remains readable and the focus indicator survives in monochrome.
- Review at 100%, 125%, 150% and 200% display scaling on leather, oak and Scholar backgrounds. Inspect at actual size first. Look for missing marks, clipped descenders, fuzzy rules, color fringes, jagged curves and seams between adjacent fills.
- Scroll slowly, drag across text, resize a book and move the window between displays. Watch for shimmering stems and jumping baselines. Verify that clicking a mark selects the correct source range after reflow.
- Save approved screenshots with their fonts and scale settings. Compare future changes against them and repeat the motion checks on real hardware. Choose the simplest backend combination that passes.

## The enduring parts of the system

### Keep books, windows and language knowledge separate

The core owns stable identities for works, editions, passages, objects, placements, windows and links. A Desk stores arrangements and preferences. A book owns its content. A window owns its view. Moving a shortcut or closing the last view of an edition cannot invalidate a citation.

A selection carries the edition, passage, source range, original text, language and a bounded reference to its context. Dragging and following use the same information. Route events only to linked tools, prevent feedback loops and discard late answers for earlier selections. Keep slow analysis and indexing off the UI thread. Test these rules without a GPU.

Keep the initial Rust workspace small. SQLite is the leading candidate for durable records, with original files, installed resources and rebuildable indexes kept distinct. Save completed moves and coalesce frequent view changes. Test interrupted writes, migrations, missing resources and offline backup restoration. Provide readable exports of notes, vocabulary and Desk arrangements.

### Let communities contribute complete Desks

A language package can supply fonts, Script data, lexicons, grammar books, morphology, original texts, aligned translations, interface translations and prepared Desks. A teacher could distribute a beginner's Greek Desk. An Egyptologist could assemble a study of a single inscription. Opening a template creates a personal copy of the arrangement with references to its resources.

Start with data packages and built-in Rust providers. Declare capabilities individually so a package with a reader and sign catalogue is useful before it has a morphological analyzer. Keep Latin-specific concepts out of the window manager. Document the format and provide a validator before inviting contributors. Defer executable extensions until a real contribution needs them.

Record sources, editions, versions, attribution, permissions and licenses for every resource. Treat code and content licensing separately. Respect community restrictions on language materials. Validate imports and package updates, preserve originals and keep user notes recoverable when a resource disappears. Use original examples until redistribution terms have been checked.

### Let the library grow with the reader

The [LanguageOS architecture](architecture.md) describes how the desktop app and the online Library ship independently. Readers can discover community resources through a downloadable catalog and use installed editions offline.

Start with plain UTF-8 text and Markdown. Bring DRM-free EPUB into the first round of real reading trials so readers can try a book they already care about. Add TEI for scholarly editions and canonical citations. Later, a page image, comic panel, manuscript or tablet can carry a separate, correctable text layer. Selecting a word there should reach the same tools as selecting one in a typeset book.

A future **Scholar** window can offer optional AI explanations. Keep it independent, identify generated material and show what would leave the device before contacting a remote service. Local dictionaries, references, notes and reading must work offline without an AI subscription.

LanguageOS is intended to be open source, with optional Patreon support for core development. The first release should be useful to an individual even if a community takes years to form. The precise code license, bundled fonts, Latin datasets and distribution terms remain decisions to verify before release.

### A future place for publishers

The [publishing design](publishing.md) covers translations, reference tools, release review, publisher offers and offline access. The first offline implementation is documented under [book packages](book-packages.md).

If LanguageOS attracts a substantial readership, a publisher could offer a licensed edition alongside community resources. Imagine buying a comprehensive PONS Latin–German dictionary for $25, opening it beside a free Latin lexicon and linking both to Caesar. The same purchase would serve every Latin book on every Desk. The publisher and price are hypothetical.

Keep the core tools free and useful offline. Give each edition a stable identity, source and license so readers can cite it and keep their own notes even if the edition becomes unavailable. Those details already matter for community books. Defer commerce infrastructure until readers are asking for particular editions and a publisher wants to supply them.

## How we will know it works

| Milestone | Evidence to look for |
| --- | --- |
| **A page worth reading** | On macOS, render the reference Desk with custom controls. Select and copy multilingual text accurately. Compare antialiasing approaches at ordinary and fractional scales. Exercise keyboard focus and accessibility. |
| **A Desk worth returning to** | Open three texts and two views of one book. Link a dictionary, save a definition as a sticky note, enter Focus and return. Relaunch offline with the same passages, windows and links intact. |
| **A useful Latin session** | Read a short original text. Inspect an ambiguous form, browse the grammar, save a quotation with a question and follow it back after reflow. Restore a backup and recover the note with a resource missing. |
| **A book of one's own** | Import a DRM-free EPUB, use a verified local Latin lexicon and read beyond the prepared examples. Record every reason to leave the Desk. Prioritize the interruptions that recur. |
| **A second community** | A contributor prepares a Desk without recompiling the app. Use Ancient Greek to exercise Script and Thai to challenge assumptions about word boundaries and syllables. |

Keep Windows and Linux builds in view from the first desktop prototype. Explore iPad and Android once everyday reading works well. Treat E Ink as a display profile with high contrast, minimal motion and deliberate refresh behavior. Measure ghosting and latency on a real device.

The first decisive test happens the next morning. With a book on the Kindle and the same reading available on the Desk, which one do you reach for? If you choose the Desk, what did it let you keep within reach?
