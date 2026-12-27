# Resource packages

A resource starts as a `.losbook` folder of UTF-8 files. A catalog release wraps those same files in a compressed `.losbook.zip` archive. Both use one schema and one package parser. The [Library](library.png) reads installed archives directly and can also register a source folder for local authoring. All personal notes and reading positions stay in the local Desk session.

The easiest route is **File → New book…**. See [Write and translate](guide.md#write-and-translate) for authoring and [Publishing](publishing.md) for release checks. The following instructions cover manual preparation.

## Structured publications

A [structured publication](structured-publications.md) is a book in the sections format with a **publication.json** index. The [D’Ooge folder](../data/library/dooge.latin.losbook/) is a working example. The index and the exact source travel in one signed archive. Only the parent has a release, update and installation receipt.

The index uses schema 3. The **lessons** number identifies a part of the book. Each chapter in that part represents one lesson. The **resources** array holds a title and a unique role per tool.

* **dictionary** and **reverse** supply a language direction and entries. Each entry has lookup keys and a three-number span giving the start of the headword, the boundary with the definition and the exclusive end. These are UTF-8 byte offsets in the Reader text formed by joining section bodies with two LF characters. An optional **listed** address points to a lesson vocabulary paragraph.
* **grammar**, **script**, **exercises**, **commentary** and **vocabulary** supply topics with a unique label, a title and ordered paragraph addresses in **rows**. All rows of a topic belong to one lesson. These tools use the same searchable, quotable views as standalone grammars.

Every tool declares **follow_lesson**. Set it to false for dictionaries. A guide with this flag set to true follows the chapter at the top of the course Reader. The index’s **word_joiners** string lists marks that keep adjacent letters together for selection and are ignored for dictionary searches. Use an empty string for ordinary word boundaries. D’Ooge specifies `-´` so that *Naut-ae* and *agri´cola* each select as a single word.

### The opening Desk

The **desk** object defines the name, the starting paragraph within a lesson, and an ordered list of layouts. For example, a composition course might place an English–Latin dictionary to the left of the text.

```json
{
  "name": "Composition",
  "start": "3.2.20",
  "layouts": [
    {
      "min_width": 0, "min_height": 0, "gap": 17,
      "columns": [
        {"weight": 1, "rows": [{"widget": {"tool": "reverse"}, "weight": 1}]},
        {"weight": 2, "rows": [{"widget": "reader", "weight": 1}]}
      ]
    }
  ]
}
```

* List layouts in preference order. The [layout engine](../src/publication/template.rs) chooses the first that meets both thresholds and fits every window at its minimum size. At least one layout must fit the smallest Desk of 860 × 610 logical pixels. The gap between windows and around the edges is 8 to 64 logical pixels.
* Positive integer weights divide the available width among columns and each column’s height among rows. Minimum window sizes take priority. List columns from left to right and rows from top to bottom.
* Include exactly one `"reader"` per layout. Other widgets can be `"notebook"` or a tool identified by a role present in **resources**. Each widget can appear once per layout. If any layout uses a notebook, set **desk.notebook** to its title. Study reopens a shared notebook with that title or creates one if needed.
* These settings apply when Study creates a Desk. Returning to an existing Desk preserves the learner’s arrangement, including closed windows. Deleting that Desk and choosing Study again applies the current edition’s layout.

Run **python3 tools/import_readers.py** from the project root to regenerate the starter editions from pinned transcriptions. [D’Ooge’s importer](../tools/structure_dooge.py) reconciles the dictionary entries against the Reader bytes. Regenerate the index whenever the source changes. The [loader](../src/publication.rs) checks roles, boundaries, directions, lesson membership and ordering before the book becomes available. The book specifies its initial Desk in the same index.

## Book typography

Any plain or sectioned book can include an optional `styles.json` alongside its manifest. The same styles apply to the Reader and to passages extracted for study tools. A book without this file displays punctuation literally. An edition can mark text as bold without inserting special characters anywhere in its source.

For the source `«nauta», sailor` the following file displays **nauta**, sailor.

```json
{
  "schema": 3,
  "markers": ["«", "»"],
  "bold": [[2, 7]],
  "tables": []
}
```

Each bold range starts at the first included byte and ends immediately after the last included byte. Count UTF-8 bytes in the original text, including markers. In a numbered edition, join section bodies with two LF characters before counting. Use ordered, nonempty, disjoint ranges with valid character boundaries.

The optional `markers` list identifies transcription characters to omit throughout this edition. It accepts up to 16 individual characters and excludes letters, numbers, whitespace and controls. Only list a character if every occurrence serves as markup. If quotation marks carry meaning, leave them out of `markers` and specify the bold ranges directly.

The [importer](../tools/structure_dooge.py) handles the transcription conventions of *Latin for Beginners*, including nested and incomplete marks. The [style loader](../src/styles.rs) applies the resulting ranges and maps visible text back to its original source positions. A change to styling alone requires a new package version and preserves source addresses.

### Tables

Any book with this index supports dragging a whole table or diagram into a [Notebook](guide.md#write-in-a-notebook) or onto the [Desk](guide.md#keep-a-sticky-note). The Reader and linked study tools use the same source ranges. The package needs no extra settings for either destination.

In style schema 3, **tables** is an array. Leave it empty for prose. A table spans one or more complete consecutive paragraphs. Topics that include a table must list all its paragraphs in order. A row may join several fragments from the same printed column. Use absolute UTF-8 byte ranges, with the start included and the end excluded. This example lays out the single source paragraph `Case | Latin | Nom. | domina` in two columns.

```json
{
  "schema": 3,
  "bold": [[22, 28]],
  "tables": [{
    "span": [0, 28],
    "weights": [1, 2],
    "rows": [
      {"header": [[1, [[0, 4]]], [1, [[7, 12]]]]},
      {"cells": [[1, [[15, 19]]], [1, [[22, 28]]]]}
    ]
  }]
}
```

* Supply one positive integer weight per column, up to 12 columns. The renderer measures words first and divides extra space according to the weights.
* **header** and **cells** contain pairs of the form `[column_count, fragments]`. The counts must add up to the number of columns. Use `[1, []]` for a blank cell and `[2, [[0, 4]]]` for a heading that spans two columns. Each row needs text. List fragments in source order inside a cell. Each fragment stays within a single paragraph of the table and may appear only once.
* A **band** row supplies group headings. For example, `{"band":["Singular"]}` spans the full table. In a four-column table, `{"band":["English cases","Latin cases"]}` assigns two columns to each heading.
* List tables in source order without overlap. The [D’Ooge importer](../tools/dooge_tables.py) shows how to turn the printed borders and stacked labels of a transcription into these rows. The Reader and Grammar use the same [layout code](../src/ui/tables.rs).

### Diagrams

A one-column table can include a **drawing**. Supply one row per label in reading order. All words come from source fragments, so selections, notes and quotes keep their source addresses. Here is the table object for the source `hic iste`.

```json
{
  "span": [0, 8],
  "weights": [1],
  "rows": [
    {"cells": [[1, [[0, 3]]]]},
    {"cells": [[1, [[4, 8]]]]}
  ],
  "drawing": {
    "labels": [[200, 500, 300], [800, 500, 300]],
    "lines": [],
    "arrows": [[375, 500, 625, 500]]
  }
}
```

Positions use thousandths of the available width and height from the top left. Each label gives its horizontal center, vertical center and available width. Keep its full width inside the drawing and its center away from the top and bottom edges. Lines and arrows give start and end coordinates as `[x1, y1, x2, y2]`. Use nonzero horizontal or vertical segments and leave room around the labels. The Desk wraps labels and adjusts the height to fit the measured text. See the [course importer](../tools/dooge_layout.py) for examples.

## Add a text

1. Create a folder named `my-text.losbook`. Save the following as `manifest.json` inside it.
2. Save the complete text as `text.txt` beside the manifest. Plain books use paragraph references automatically.
3. Open **Local → Add package…** and select the folder. Keep the folder in place. The Desk remembers its path. Alternatively, drop the folder into a library directory and press **Cmd/Ctrl+R** in the Library.

```json
{
  "id": "personal.latin.exercises.1",
  "work": "personal.latin.exercises",
  "scheme": "personal.latin.exercises.1",
  "schema": 2,
  "version": "1.0.0",
  "dependencies": [],
  "kind": "book",
  "distribution": "private",
  "title": "Latin exercises",
  "author": "Anonymous",
  "study_language": "la",
  "format": "plain"
}
```

All shown fields are required. The work ID groups related editions. The scheme names the reference system. Use a unique scheme for local paragraphs unless an explicit map ties another edition to those paragraphs. Give each edition a unique, stable ID using ASCII letters, digits, periods, underscores or hyphens. Optional string fields include `edition`, `editor`, `publisher`, `description`, `date` (composition date), `credit`, `license`, `source_license`, `rights_holder` and `source`. Use `aliases` for an array of search terms. Shared resources require the additional [rights information](publishing.md). Unknown fields are rejected. Texts need no analysis, vocabulary tags or generated descriptions.

## Versions and dependencies

Choose canonical IDs from the [language registry](../data/languages.json). It includes historic languages and selected script variants. Each record contains an English name, German name, native name when available and additional IANA descriptions. The [generator](../tools/languages.mjs) uses the [IANA language subtag registry](https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry) dated 2026-12-19 and Node’s [CLDR](https://cldr.unicode.org/) 48 data. Names are display labels. Signed packages and Library filters use identifiers. The website and desktop show languages represented in the current collection. Installed system fonts determine script coverage.

Every resource requires `schema: 2`, a semantic version string such as `1.0.0` without build metadata, and a `dependencies` array. Old manifests are rejected. A catalog lists one release per edition ID. Increase the version for any archive change, including metadata, a README or an alignment correction. Keep the work, resource kind and edition identity stable.

Use an empty array for independent resources. A translation can share its original's work and reference scheme without requiring an installation of that original. Declare actual requirements by edition ID and a version range accepted by Rust's semver crate. For example, a supplement that needs a particular lexicon could declare

```json
{
  "dependencies": [
    { "id": "example.lexicon", "requirement": ">=1.2.0, <2.0.0" }
  ]
}
```

The Library shows required releases and the combined download size. The installer reuses compatible installed releases and resolves missing requirements from the signed catalog. It checks dependent editions too. Unavailable versions, cycles and conflicting requirements prevent activation. Automatic dependency installation applies to catalog releases. Manually registered folders are for local work.

## Numbered editions

The [De bello Gallico package](../data/library/gallic-war.losbook/) is a working example. Its [manifest](../data/library/gallic-war.losbook/manifest.json) uses `"format": "sections"`. Provide a file named `sections.tsv` with one numbered section per line, a single tab separating the address and text, and no header.

```tsv
1.1.1	Gallia est omnis divisa in partes tres, quarum unam incolunt Belgae, aliam Aquitani, tertiam qui ipsorum lingua Celtae, nostra Galli appellantur.
1.1.2	Hi omnes lingua, institutis, legibus inter se differunt. Gallos ab Aquitanis Garumna flumen, a Belgis Matrona et Sequana dividit.
```

Use one consistent address depth throughout an edition. Addresses use unsigned decimal integers in `book.chapter.section` or `book.chapter` order. The [English Gallic War](../data/library/gallic-war.mcdevitte.losbook/README.md) pairs chapter addresses with explicit Latin section anchors. Use increasing numeric order without leading zeroes. Gaps are allowed. Chapter zero can represent a preface. The reader derives chapters from the addresses and separates sections with blank lines.

Use `citation` for a short citation prefix. It defaults to the title. Optional `parts` is an array of objects with a unique book `number` from the text and a display `label`. Each part can override `author` and `citation` and supply a `zero_label` for chapter zero. For example, the eighth book displays as VIII and credits A. Hirtius while retaining numeric addresses in citations.

## Translations and passage maps

Set `kind` to `translation`. Keep the original `study_language` and set `translation_language` to the language of this edition. Omit `explanation_language`. Give the translation its own edition ID, language, version, contributors and rights. Use the original work ID, the shared scheme and `translator` with the translator’s name. Set `translated_from` when the exact source edition is known. Omit it for a historical translation of uncertain textual origin. A translation installs independently of its source. The source license and the translation license have separate fields.

Use `sections` when both editions already have the same numbered passages. The editor accepts a partial numbered translation as a TSV and checks each address against the source. Use `passages` for explicit maps. This is also the export format for authored texts and grammars. Store the rows in `passages.json`.

```json
[
  {
    "address": "1.1.1",
    "anchors": ["1.1.1", "1.1.2"],
    "text": "Example spanning two source sections.",
    "stage": "reviewed"
  }
]
```

All rows in a package must use the same address style. Numbered addresses use the rules above. For unnumbered paragraphs use JSON `null` for the address and source anchors such as `["p3"]`. Each row carries one line of text, at least one anchor, and a stage of `draft`, `reviewed` or `finished`. The local editor derives anchors from the original. More complex maps can be authored in JSON. One row can span several anchors and multiple rows can share one. Keep the current position when it already covers the same passage. Otherwise the first matching row in reading order is the scroll target. Missing matches leave the other reader in place. Selection offsets and notes stay with their edition.

### Optional section alignment

A numbered `passages` package can include [alignment.tsv](../data/library/gallic-war.mcdevitte.losbook/alignment.tsv) to mark where each source section begins inside a translated passage. This lets linked readers show source numbers in the translation margin. The translation keeps its own addresses, text and annotation offsets.

Write one UTF-8 line per row of `passages.json` in the same order, without a header. Separate the address, checksum and offsets with tabs. The first line for McDevitte reads

```tsv
1.1	6a34d33d	0	169	345	574	919	1223	1366
```

- For the checksum, append a zero byte to each UTF-8 anchor in order, concatenate these with the exact UTF-8 passage text and compute CRC32. Use eight lowercase hexadecimal digits. The loader rejects stale maps.
- Give one decimal byte offset per anchor, starting at zero within each passage. Each offset must point to the first non-whitespace character of a word. Offsets increase or stay equal. Repeat an offset to group consecutive anchors under one range. Each anchor must be unique across the map.
- With two linked readers for a work, the Desk aligns the tops of corresponding sections if the map covers the original's numbered sections exactly in order. Each pair occupies as much space as its longer side needs. Other combinations use anchor-based navigation with independent layouts.

Readers can drag a translated section number to correct the alignment. The first offset in each row stays fixed and grouped anchors move together. The Desk records moves in the private session for that edition and text checksum. On reload it replays each move only if the starting offset and group of source anchors still match and the new boundary is valid. A package update that changes the map can invalidate individual corrections. Reader edits never write to `alignment.tsv`.

## Reference tools

Each reference is an independent resource. Set `study_language` to the subject tag and `explanation_language` to the definition or explanation tag, for example `la` and `en`. The first language identifies the subject for book recommendations. The second language supplies the definitions or explanations filter. A course can use the same pair to declare its teaching language. A translation declares its own language and is grouped under its source for the study filter. Without a declared target, a resource is visible under Any and is never assigned an inferred English target.

A `script` with book text opens in the reader. A `script` with topics opens as a guide. Set **follow_lesson** to false to keep a chart at hand while a course advances. A `grammar` opens in the Grammar window. Its Guide can use book passages or a dedicated `"format": "topics"` file. For the latter, save `topics.json` as a nonempty array in reading order. Each section needs a unique label, a title and a body, all nonblank.

```json
[{"label":"§ 1","title":"The alphabet","body":"A section of the grammar goes here."}]
```

The [Bennett package](../data/library/bennett.losbook/README.md) uses the [HTML importer](../tools/import_bennett.py) to retain the printed section numbers, prefaces, indexes and notes. The search field accepts labels and words from the text. The Guide works without a dictionary.

[Whitaker’s WORDS](../data/library/whitaker.losbook/README.md) is a `dictionary` with `"format": "words"`. Its data files are `DICTLINE.GEN`, `EXTRA.GEN`, `INFLECTS.LAT` and `UNIQUES.LAT`. Keep the license, source notes and checksums with them. The Desk builds its Latin index from these files at runtime. This package also supplies the data for **Forms** in the Grammar window.

For a simple `dictionary`, use `"format": "entries"` with a UTF-8 `entries.tsv`. Use one headword and definition per line, separated by a tab, without a header.

```tsv
aqua	water
via	road, way
```

Select **Dictionary** before importing the file. Select a study language and a definition language separately. Opening the resource creates a dictionary window that follows the reader and supports search, history and sticky notes. Repeated headwords return multiple entries. Matching lowercases the query and headword. It applies no Latin inflection rules to third-party dictionaries. To revise the entry list, import a replacement TSV through the draft’s editor.

An entries package can also include `forms.tsv`. Each row has three tab-separated fields in order, with no header. Supply the written form, the one-based line number in `entries.tsv` and a human-readable analysis. Several forms can point to one definition. For example, if line 1 contains **ἀρχή**, add the following row.

```tsv
ἀρχῇ	1	noun dative singular feminine
```

[Ancient Greek](ancient-greek.md) shows how the four Greek packages use this index, script guides and the `bible.book-chapter-verse` scheme. A sections edition supplies the canonical addresses. An aligned passages edition can give a different display address and name the corresponding source addresses in its anchors. Ordered anchors let two linked readers share vertical space for matching groups.

## Building a catalog

The [offline publisher](../examples/catalog.rs) reads immediate `.losbook` children of a source directory. Each must be marked `community` and pass the rights and content checks. Private drafts and commercial resources stay outside the public catalog. Inspect your inputs before signing. Each release includes a public text preview and all files in the folder, including an optional README.

The checked-in [sample](../data/catalog/catalog.json) is ready to use. To publish a separate development catalog, run these commands in the repository root. The keys are created once. Keep the private file outside the served directory and source control.

```sh
mkdir -p .local
cargo run --locked --example catalog -- keygen .local/dev.key .local/dev.pub
cargo run --locked --example catalog -- build data/library .local/public 1 .local/dev.key
LANGUAGEOS_HOME="$PWD/.local/desk" LANGUAGEOS_CATALOG="$PWD/.local/public" LANGUAGEOS_CATALOG_KEY="$PWD/.local/dev.pub" cargo run --locked
```

For a new snapshot, increment the revision argument and bump the version of every changed package. Refresh in the Library to see the new releases. Reusing a revision with different contents or publishing an older snapshot fails. A signing key identifies a catalog. Use a separate home for independent catalogs.

To try actual downloads, run `python3 -m http.server 8080 --bind 127.0.0.1 --directory data/catalog` and start the application in another terminal with `LANGUAGEOS_CATALOG=http://127.0.0.1:8080 cargo run --locked`. The sample uses the public key built into the application. This serves only the public catalog and archives.

### Static delivery contract

- `catalog.json` contains a `catalog` object and an Ed25519 `signature` byte array. The publisher signs the compact JSON serialization of the typed catalog in [field order](../src/repository.rs). Use the publisher for reproducible output. The catalog has a schema, increasing snapshot revision and release records containing the manifest, preview, compressed byte count and SHA-256 digest.
- Archives live at `packages/<sha256>.losbook.zip`. The loader verifies length, digest and manifest agreement. ZIP names are limited to the documented root files. Archive paths are never extracted to disk. Limits are 8 MiB for the catalog, 64 MiB per archive and 128 MiB total expanded data per package.
- Publish immutable archives before replacing the signed root. The app accepts a directory or an HTTPS base URL. Plain HTTP is limited to loopback testing. Serve files directly without redirects. The packaged default key is [data/catalog.pub](../data/catalog.pub). Only use `LANGUAGEOS_CATALOG_KEY` with a trusted public key.

## Installation and updates

A fresh installation starts with **Library**. Select a listing to preview its edition, license, source, dependencies and size. **Install** stages verified archives and atomically replaces the active release list. **Local** opens local copies. **Updates** offers manual upgrades. A failed transfer leaves the active release list unchanged.

| Setting | Default and purpose |
| --- | --- |
| `LANGUAGEOS_HOME` | Desktop application data directory. On macOS this is `~/Library/Application Support/org.LanguageOS.LanguageOS/`. Use an isolated directory for experiments |
| `LANGUAGEOS_CATALOG` | Defaults to the [online Library](../data/library-origin.txt). Override with a local directory such as `data/catalog` or a trusted base URL |
| `LANGUAGEOS_BOOKS` | Optional platform path list replacing the local `books/` directory under the Desk home. Each immediate `.losbook` child is a registered resource |
| `LANGUAGEOS_CATALOG_KEY` | Optional path to a raw 32-byte Ed25519 verification key |

The home contains `desks.json` for personal work and `editions/` for the last verified catalog, immutable archives and `installed.json`. The receipt lists only active releases. After a successful update the installer removes superseded local archives. An interrupted transfer can leave unreferenced files. A catalog outage leaves local reading and cached search available. An uncached download needs access to its source.

**Add package…** registers a source directory in place. Refresh after editing it. The repository's `data/library/` holds publisher inputs and is never auto-installed. Avoid registering an edition that is already managed by the catalog.

The Desk associates annotations with the edition ID and SHA-256 of the exact reading text. Metadata and alignment updates with identical text retain notes. If the reading text changes, existing notes stay attached to the original text identity. The new text opens without those notes.
