# Structured publications

Imagine opening D’Ooge at Lesson II. One hand holds the page at *Nauta pugnat*, the other turns to *nauta* in the vocabulary. The rule about number and the exercise are still in sight. The next day, while reading another author, you reach for the same small dictionary. That continuity is the point of a structured publication.

## One work, several ways in

The Library presents a publication once. Installing it brings the complete text, source information, licence and all its study material to the computer in one transaction. **Read** opens the text on the current Desk. **Study** prepares a separate, named Desk for this edition. Return to it through the Desk menu or choose Study again. The arrangement belongs to the reader from the first moment. Move, resize, duplicate or close the windows, change their type sizes and choose other sources.

A plain book needs only text and a reference scheme. A reader might add vocabulary and passage notes. A course can add a progression of lessons, grammar, exercises and a suggested arrangement. These describe editorial possibilities. They should never constrain how people use a book.

## What belongs where

* **Source.** Preserve the edition, including preface, examples, readings, special vocabularies, appendices and index. Keep its original numbering, bibliography, credits and rights statement. A reader can check a passage against the surrounding text.
* **Structure.** An editor or deterministic importer supplies an index over the text. Each entry identifies its parent edition and a source location. Headword keys, dictionary direction, lesson membership, section numbers and links describe what is actually there. A published note can explain the construction used in a particular sentence. A morphology engine alone can offer possible forms. Leave the interpretation open when there is no editorial evidence. No AI enrichment is required.
* **Opening Desk.** The publisher chooses the starting passage, Desk and notebook names, tools, order, proportions, screen sizes and which guides follow the lesson. The [package](book-packages.md#the-opening-desk) supplies these as data. LanguageOS selects the first layout that fits and opens ordinary windows. D’Ooge keeps the Latin–English dictionary and grammar beside the Reader even on the smallest Desk.
* **Personal work.** The Notebook, answers, highlights, annotations, sticky notes, reading positions and Desk layout stay private. A quotation keeps both a readable copy and a link. Installing a course never writes into a learner’s existing notebook. A future personal vocabulary can remember where a learner encountered a word and which definition they chose.

## The first course

[Latin for Beginners](https://www.gutenberg.org/ebooks/18251) by Benjamin L. D’Ooge supplies the test case. The complete text edition remains readable from beginning to end. Study starts at Lesson I. The lesson chooser and normal page navigation drive the accompanying material. A learner can look up a word in either vocabulary, consult a numbered rule, read the original footnotes and work through the printed exercises in a private Notebook. The same Dictionary and Grammar source menus work beside Caesar or a pasted text. Closing the course Desk does not remove those sources.

A word in the lesson list, a word found in an example and a word the learner knows are three distinct facts. Show an introduction only where the course lists it. Future concordances can link later occurrences and later references to a rule. Keep exact matches distinct from proposed lemmas. Neither reading a lesson nor looking up a word proves mastery.

### What this edition provides

The [source index](book-packages.md#structured-publications) exposes 1,416 Latin–English entries, 747 English–Latin entries and 359 numbered grammar and lesson sections. The exercises include dialogues, review work and reading assignments. All 79 lessons have practice material, 61 have footnotes and 48 have indexed vocabulary lists. The lesson references point to printed lists wherever an entry could be matched. All text, including unindexed material, is available in the Reader.

The Desk follows the lesson at the top of the page. Within a lesson, use the arrows, search or the section menu. A link on each indexed section opens its first source paragraph. For example, the definition of *nauta* links to the general vocabulary and its lesson link opens the noun list in §26. The exercises and footnotes use the Grammar widget’s search and citation controls. On small screens the Study menu offers the other course windows on demand.

The Reader and Grammar share [the same tables](tables.png). The course maps the three bordered tables and 463 unboxed tables to source fragments. Singular and plural forms share column widths. Pronunciation examples, conjugations and review lists keep their printed groupings. The [layout importer](../tools/dooge_layout.py) uses the spacing of the pinned transcription before the edition joins lines.

The [diagrams](diagram.png) cover subject and predicate, prepositions (§179), demonstratives (§290) and the third declension review (§520). The transcription notes repeat two of them. A label is a selectable part of the source. Its reference points to the line containing the word, even when the whole diagram has one number in the margin. The package supplies the geometry and reading order. The Desk measures the text and draws the connectors.

D’Ooge’s transcription marks bold type with guillemets. The importer records those passages in the [book’s style file](book-packages.md#book-typography). The Reader and study tools use the same ranges for bold type. Copied text and new quotations omit the marks. Source positions still refer to the unchanged transcription. The Reader keeps the printed divisions within words. Select *Naut-ae* or *pugna-t* as one word. The dictionary supports explicit early forms and can consult installed WORDS data for additional candidate lemmas. The course has no automatic grading, generated commentary or sentence parser. Its footnotes follow lessons. More precise links to individual phrases and a cross-lesson concordance remain future work.

## A script guide that stays open

A course can keep a printed alphabet chart in view as the reader advances. The script tool can have its own topics, with lesson tracking switched off. In [White’s First Greek Book](classics.md#study-with-white), the package opens the alphabet and specifies the starting lesson, layout, dictionary, lesson grammar, vocabulary, exercises and notebook. Its chart stays on the selected topic even as the reader advances. The fixed chart and lesson tracking use the same publication format for every book.

## Editorial direction

A later reader may attach a commentary to a phrase, several translations to a passage, or a script chart to the beginning of a course. A publisher may offer a specialist dictionary independently. Keep each independently distributed edition identifiable and licensed. Validate its references and rights before publication. Bundled tools inherit the parent edition’s terms. Public and commercial distribution must respect each source’s licence.

The practical test is simple. Can someone read the whole book, use the author’s tools elsewhere, get back to the exact source, and leave their own work on the Desk?
