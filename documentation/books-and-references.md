# Books, metadata and references in LanguageOS

*Design proposal · Companion to the [LanguageOS concept](concept.md)*

A reader selects *partes* in Caesar, writes “Why the accusative here?” in the margin and sends a friend a reference. The friend has a German translation. LanguageOS should be able to take the friend to the corresponding passage, say how closely it matches and leave the Latin word attached to the Latin text.

**Every book gets a working reference system the moment it opens.** A reader can add an author, a date or a traditional citation system later. None of that work should invalidate a highlight already made on the first day.

[Book details](#book-details) · [Identity](#what-a-book-identifies) · [Metadata](#metadata-that-can-grow) · [Reference systems](#reference-systems) · [Sharing](#copy-paste-and-resolution) · [Annotations](#annotations-and-notebooks) · [First implementation](#first-implementation)

## Installed Latin edition

See [Book packages](book-packages.md) for the current directory format and runtime discovery rules.

The [complete De bello Gallico](../data/library/gallic-war.losbook/README.md) supplies book, chapter and section identifiers from the source TEI. For example, selecting *partes* in the opening sentence yields `Caes. Gal. 1.1.1`. Hirtius’s preface begins at `Hirt. Gal. 8.0.1`. Selection ranges retain their start and end addresses. Imported texts use local paragraph numbers. The [plain text example](examples/caesar.txt) below illustrates the separate case of importing an unmarked excerpt.

## Book details

Give every book a **Book Details** command in its window menu and in the Library. All windows showing the same book share these details. Each window keeps its own typography, margins, zoom and reading position.

The first page should answer the questions a reader actually asks. Here is how the [plain text in this repository](examples/caesar.txt) could appear after someone identifies the work.

| Field | Example |
| --- | --- |
| Title | De bello Gallico |
| Author | Gaius Iulius Caesar |
| Written | 1st century BCE · broad dating |
| Original language | Latin |
| This copy | Latin excerpt, Book I, part of Chapter 1 |
| Editor and publication | Unknown |
| Cite as | Caes. Gal. |
| Preferred reference system | Book → Chapter → Section |
| Coverage | Chapter identified. Section boundaries still to verify. |
| Available fallback | Paragraphs in this copy |
| Preview at current selection | Caes. Gal. 1.1 · excerpt, ¶1 · “partes” |

The example illustrates the distinction between knowing what the text is and knowing which edition supplied it. The project file has no editor or publication statement. Identifying Caesar does not establish that the file is a particular Perseus edition.

Three further pages keep less frequent tasks out of the way.

- **Edition and source** records translators, editors, publication, identifiers, source, rights and the text revision.
- **References** chooses a numbering system, previews citations and shows which boundaries have actually been located. A reader can mark a passage, assign its reference, review gaps and export the resulting map.
- **History and sources** shows where a value came from, competing claims, local corrections and earlier revisions. A reader can inspect an imported record without losing their preferred display.

No form blocks reading. A pasted paragraph starts with a provisional title, an unknown author and date, and automatic paragraph references. Offer explicit actions to **Identify work**, **Choose edition** and **Set reference system** independently. A book can remain private and uncatalogued indefinitely.

## What a book identifies

The Library needs to distinguish four things even if the reader sees one item.

| Record | What belongs here | What creates a new one |
| --- | --- | --- |
| **Work** | The intellectual work, its titles, creators, composition history and recognized citation traditions | A distinct work, such as a commentary on Caesar |
| **Edition** | A particular version, translation, transcription or edited text, including its contributors, language and publication details | A different translation or editorial version |
| **Text revision** | An immutable reading text, its exact character sequence and the rules used to extract it | A change to the reading text, including a corrected transcription |
| **Library copy** | The reader's local item, original file, chosen labels, preferred references and links to personal material | A separately managed import or a deliberately independent copy |

A **window** points to a Library copy. Opening five windows creates five views. They can share one set of annotations and use five different type sizes. A Desk shortcut can be renamed or moved freely.

A work may have many editions. An edition may have several revisions and source files. A PDF and an EPUB might represent the same edition but produce different reading texts. A collection may contain multiple works. Represent its contents as ordered parts that can each point to a work, an edition and a range. An excerpt can cover only part of a work. Preserve that fact when displaying or sharing it.

### How identity travels

- Assign durable local IDs on import. Never derive them from a filename, title, author spelling, shelf position or database row number.
- Attach recognized identifiers as typed values at the level they describe. A CTS work URN can identify a work. An edition URN identifies a version. Keep publication identifiers such as ISBN with the relevant publication or format. Preserve the issuing namespace.
- For an original work without a public identifier, assign a shareable UUID when the creator exports its record. Copies of the exported record retain that ID. Unrelated imports do not invent a common identity just because their titles match.
- Compute separate fingerprints for original file bytes and extracted reading text. For the proposed `utf8-v1` text profile, hash the exact UTF-8 bytes with SHA-256. Preserve line endings, whitespace, punctuation, case, combining marks and macrons. Store the extraction profile with the digest. Keep more permissive matching for search and suggestions.
- Matching reading-text fingerprints let two installations locate the same string of text. They do not prove common authorship, establish an edition or merge two readers' notes. If several local copies match, offer a choice.

This gives a useful answer to the independent-import problem. Two people can rename the same text file and still exchange precise selections offline. If one changes the line endings, they need a verified passage map or a reviewed match. A matching title alone is never enough.

## Metadata that can grow

Keep the common properties typed. Let language and collection packages add namespaced properties with a schema version, value type, units where appropriate, and localized labels. Preserve unknown fields when importing, editing and exporting. A reader should be able to install an Egyptology package later without migrating every Latin book.

| Group | Suggested properties |
| --- | --- |
| Titles and names | Original title, alternate titles by language and script, short citation forms, sort title, aliases |
| Contributors | Person or group ID, name as printed, preferred name, role, attribution status, applicable part or passage |
| Composition | Date or period, place, original language, script, historical stage, genre, subject and related works |
| Edition | Editor, translator, reviser, source edition, edition statement, publisher, publication place and date, language, script, orthography |
| Source | Provider, catalogue record, acquisition URL, retrieval date, original format, rights statement, license, attribution and revision |
| Structure | Whole work or excerpt, parent volume, component works, order, available reference systems and their coverage |
| Personal details | Reader's title, collections, tags, study status and preferred translation. Private by default. |

### When was it written?

Store **events**, each with its own date and evidence. Composition, revision, copying of a manuscript, first publication, translation, publication of this edition and digitization can be centuries apart. A date in an EPUB publication field should never silently become the date the author wrote the work.

A date can be a year, a bounded interval, an open interval, an approximate date, an uncertain date, a named period or unknown. Keep the original wording and calendar alongside any sortable bounds. For historical year input use positive year numbers and an explicit BCE or CE era, with no display year zero. Define conversion to astronomical years only at boundaries that require it. A century label must remain a century label after a round trip.

For example, this illustrative claim records a broad period without manufacturing an exact year.

```json
{
  "event": "composition",
  "date": {
    "display": "1st century BCE",
    "earliest": { "era": "BCE", "year": 100 },
    "latest": { "era": "BCE", "year": 1 },
    "precision": "century"
  },
  "source": { "kind": "reader" }
}
```

Treat a disputed author or date as a set of attributed claims. Store the value, source, scope, status and optional explanation. Distinguish anonymous, attributed, disputed and unknown authorship. Let the reader prefer one claim without destroying another. When a package updates, preserve local choices and surface conflicts for review.

A future Library query could ask for *Latin works composed before 1 CE, with German translations published after 1950*. Offer a choice between dates wholly inside the requested period and dates that merely overlap it. Keep unknown dates visible as a separate category.

### Examples of extensions

A manuscript might add holding institution, shelfmark, folio and scribal hand. A cuneiform tablet might add excavation number, provenance, material, period and faces. A dictionary can declare source and explanation languages, headword conventions and sense identifiers. An extension that affects citation must supply a reference definition too. A free-form property by itself cannot locate a passage.

## Reference systems

The reader chooses a **preferred reference system** for a book. Other systems remain available. The work can suggest a traditional scheme, the edition declares which schemes it supports, and a mapping records how those labels correspond to this exact revision.

There are three separate decisions.

1. **Scheme** defines the levels, valid labels, ordering, ranges, aliases and display rules. A scheme can be reused across many books.
2. **Passage map** connects actual labels to one or more spans of this revision. It records the source, coverage and verification status of those connections.
3. **Display preference** chooses how to print a citation for this reader. Changing the preference cannot move a note or change the underlying address.

Choosing “Book → Chapter → Section” for a raw file cannot reveal where the chapters start. A map must come from structured source markup, a matching package, an imported index or boundaries the reader confirms. A preview should show both the proposed citation and the text it selects.

| Material | Preferred reference | Mapping requirement |
| --- | --- | --- |
| Caesar | `Caes. Gal. 1.1.1` | Ordered book, chapter and section labels |
| Epic poetry | `Il. 1.1–7` | Editorial verse lines independent of screen wrapping |
| Bible | `John 3:16` | Book identifier, chapter, verse and named versification system |
| Plato | `Rep. 514a` | Stephanus page and letter labels, possibly within paragraphs |
| Grammar | `§ 42, ex. 3b` | Source section and example labels |
| Dictionary | Headword, homograph and sense | Edition-specific entry and sense IDs |
| Manuscript | `fol. 12r, col. b, l. 7` | Physical folio, side, column and line, optionally an image region |
| Ordinary text | `¶12–14` | Automatic paragraph index tied to this revision |

### Plain text works immediately

For `los.paragraph.v1`, number nonempty blocks from 1 in reading order. A blank line is empty or contains only spaces or tabs. Recognize CRLF, LF and CR as line endings. A run of blank lines divides blocks. Preserve single line breaks inside a block. An address spans the bytes from the first line's start to the last line's end, excluding its final line terminator. Whitespace-only input has no addressable paragraphs.

A one-paragraph file can still support exact selections. Offer a separate physical-line index for poetry or transcripts. Sentence numbers and word positions can be useful navigation aids, but they depend on segmentation rules. Persist a range in the revision when someone highlights a word. Replacing the tokenizer must never move the highlight.

### Passage maps and their limits

Store scheme ID and version, work or collection ID, revision fingerprint, map ID and version, ordered path labels, one or more source spans per path, and provenance. Labels are strings so `3b`, `12r`, Roman numerals and named divisions survive. Sort by the declared sequence. A path can identify an entire chapter, an individual section or a range of sections.

Keep map versions immutable once shared. Validate the text fingerprint, UTF-8 boundaries, order, duplicate labels, range endpoints and parent coverage. Allow gaps and explicitly documented overlaps. A partial map can navigate a known chapter while reporting a missing section. An imported map for another revision stays inactive until reviewed.

A concrete example shows why this matters. Perseus lists the [Latin edition of Caesar](https://atlas.perseus.tufts.edu/library/urn%3Acts%3AlatinLit%3Aphi0448.phi001.perseus-lat2/) beginning at `1.1.1–1.1.5` and an [English translation](https://atlas.perseus.tufts.edu/library/urn%3Acts%3AlatinLit%3Aphi0448.phi001.perseus-eng2/) beginning at `1.1–1.5`. An implementation can offer the corresponding chapter when only chapter-level navigation is available. It must label that result **Chapter only**.

For Bible editions, record which verse numbering system each uses. Where numbering differs, require a crosswalk. In general, a mapping can connect one passage to many, many to one, or a passage to no equivalent. Distinguish editorial alignments, personal mappings and unverified suggestions.

## Copy, paste and resolution

A reference records the reader's **intent**. “Read this passage in your edition” and “Look at this exact wording” lead to different results.

| Command | Clipboard content | Expected behavior elsewhere |
| --- | --- | --- |
| Copy text | Selected text | Paste as ordinary text |
| Copy reference | Human citation plus a structured reference when the destination supports it | Use any compatible edition for a work citation |
| Copy exact link | A portable locator for this revision and range | Select the original wording only in a verified match |
| Copy quotation with reference | The selected words, citation and available edition credit | Preserve the quoted wording even if the recipient reads a translation |

Offer **Cite as** in the copy menu to switch between the preferred scheme, a supported scholarly identifier and this copy's fallback. Show the actual outgoing text before sharing a quotation or exporting notes. Copying a link alone includes no excerpt, personal note, file path, Desk name or local account identifier. A content fingerprint can still identify a known text. Explain this when sharing private material.

### Two ways to cite the same reading

A work-level address can use an established identifier. For the opening section of Caesar, the compact scholarly reference and its CTS form are:

```text
Caes. Gal. 1.1.1
urn:cts:latinLit:phi0448.phi001:1.1.1
```

The [Perseus work record](https://atlas.perseus.tufts.edu/library/urn%3Acts%3AlatinLit%3Aphi0448.phi001/) supplies the work identifier. The [CTS URN specification](https://cite-architecture.github.io/cite/specs/cite/ctsUrn/Contents.html) describes hierarchical passages and ranges. Only offer that section automatically when the installed map supports it. Copy the original URN intact when available.

An exact link can work even if the Library knows nothing about Caesar. In the repository's current [caesar.txt](examples/caesar.txt), *partes* is at UTF-8 bytes 27 through 32. The following **proposed LOS format** uses a zero-based start and an exclusive end.

```text
los://ref/v1/text/utf8-v1/sha256/3d77a0f290068ea21ec0966542f2f83dc6957ea5fdd867acf950628fcc4e6ad6?start=27&end=33
```

This URI can travel as plain text through an email or message. LanguageOS should also accept it in **Open Reference** on platforms without a registered link handler. The URI identifies content and a range. It contains no download address and requires no central server.

A richer clipboard object can retain the parent citation alongside the exact range. Here the local paragraph is known and only the chapter has been identified externally.

```json
{
  "version": 1,
  "intent": "exact",
  "text": {
    "profile": "utf8-v1",
    "sha256": "3d77a0f290068ea21ec0966542f2f83dc6957ea5fdd867acf950628fcc4e6ad6"
  },
  "range": { "unit": "utf8-byte", "start": 27, "end": 33 },
  "passages": [
    { "scheme": "los.paragraph.v1", "path": ["1"] },
    { "scheme": "cts", "urn": "urn:cts:latinLit:phi0448.phi001:1.1" }
  ]
}
```

A passage-only reference omits the exact range and uses `intent: passage`. For a custom scheme, include the portable work ID, scheme ID and version, and start and optional end paths. A custom map can be distributed separately. If a recipient lacks it, they can still inspect the citation. Reserve the exact URI spelling and clipboard media type for interoperability testing before publishing a stable format.

### What happens when someone pastes a reference?

1. Parse structured data, a recognized URI or a human citation. Expand aliases using the Library's citation records. Ask for a choice if a name or abbreviation identifies multiple works.
2. For an exact request, find the matching text profile and digest. Validate range order, bounds and UTF-8 boundaries. Check any supplied quotation. Only then apply the selection. Treat invalid offsets or inconsistent evidence as a conflict.
3. For a passage request, locate the work and scheme in the recipient's Library. Prefer a requested edition, then their preferred compatible edition. Follow an explicit mapping when the numbering differs. Show edition and language.
4. If exact wording is unavailable, offer an identified passage or the nearest verified parent as a separate navigation option. Never transfer a word offset between translations.
5. Keep an unresolved reference intact. Let the recipient locate a local file, install a matching resource or revisit it later. Opening a reference neither fetches a book nor executes package content.

Use visible outcomes such as **Exact selection**, **Corresponding passage**, **Chapter only**, **Choose a match**, **Missing resource** and **Conflicting evidence**. A search result that merely resembles a quotation remains a suggestion until the reader reviews it.

## Annotations and notebooks

A personal annotation has its own ID, a target reference, an optional body, a creator, a layer and timestamps. A highlight may have only a target and a style. A notebook entry may refer to several passages, or to another annotation by ID. A commentary can address the work as a whole while a correction to one printed word belongs to an exact revision.

Store the exact quotation and short surrounding context locally when appropriate. This follows the selector approach in the [W3C Web Annotation Data Model](https://www.w3.org/TR/annotation-model/#text-quote-selector). LOS stores UTF-8 byte positions internally. An exporter must convert offsets to the destination standard's character counting and normalization rules before emitting position selectors.

When a new revision appears, keep the original annotation valid against the old snapshot. Look for the quote within a mapped passage, use the neighboring words to distinguish repeated occurrences and present a proposed destination. A confirmed reattachment adds a new target and records how it was chosen. Preserve the original target, including when no match is found.

Layers are independently visible and exportable. A teacher can share grammatical comments without exporting personal highlights. An export preview lists required editions, maps, unresolved targets, quotations and any included source material. Exclude source text, context snippets and private layers by default. A recipient can import the comments without owning the book and attach them later.

## First implementation

The [current reader](../src/document.rs) stores a title, UTF-8 text and byte spans for annotations. [Local authoring](../src/author.rs) adds distinct work and edition IDs, translators, source credits, licensing and passage maps. Readers can follow explicitly shared anchors. Local drafts are editable, with safeguards for annotated passages. Installed editions remain read-only. The [session](../src/desk.rs) currently uses document positions within an array. Those positions are adequate for a single saved session and have no meaning in another Library.

1. **Keep reading frictionless.** Add stable copy and revision IDs, the exact text digest, automatic paragraphs and optional book details. Validate every annotation against the source revision to which it belongs.
2. **Prove sharing offline.** Implement Copy Reference, Copy Exact Link and Open Reference. Test across two independent libraries with different filenames, local IDs and display settings.
3. **Add a genuine scholarly map.** Use Caesar to test work identification, partial coverage and CTS. Use a Bible passage to test named versification and an explicitly different numbering system. Keep the fallback available.
4. **Support portable scholarship.** Exchange maps, bibliographic records and annotation layers independently. Add adapters for structured formats as real sources require them.

For structured imports, consult the [TEI header guidelines](https://www.tei-c.org/release/doc/tei-p5-doc/en/html/HD.html) for bibliographic and reference declarations, [USFM chapter and verse markers](https://ubsicap.github.io/usfm/usfm3.0.3/chapters_verses/index.html) for scripture and the [Library of Congress EDTF specification](https://www.loc.gov/standards/datetime/) for exchanging qualified dates. Preserve source identifiers and original date strings whenever a conversion loses precision.

### Acceptance cases

| Test | Required result |
| --- | --- |
| Paste anonymous prose with no metadata | Read, highlight, annotate and copy an exact link immediately. |
| Add author and composition period later | Existing links and annotations resolve identically. |
| Rename the same file on another computer | The exact link resolves offline if the text bytes match. |
| Change LF to CRLF, or edit one character | The revision changes. No blind reuse of offsets. |
| Attach a chapter map to an excerpt | Display coverage honestly. Unmapped sections keep paragraph addresses. |
| Open a Latin section in a chapter-only translation | Offer the chapter with a visible precision warning. |
| Change the preferred numbering scheme | Existing citations retain the scheme in which they were made. |
| Mark the second of two identical phrases | Reflow and duplicate windows preserve that occurrence. A later ambiguous match requires review. |
| Import a disputed date or anonymous work | Preserve source wording and uncertainty. Never silently fill in an author or year. |
| Share a commentary layer without the edition | Preserve unresolved citations and omit the underlying book and private notes. |

The first milestone succeeds when two readers can independently import a plain text, exchange a link to the second occurrence of a word, and later catalogue the book without breaking that link.
